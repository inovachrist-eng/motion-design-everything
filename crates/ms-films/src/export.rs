//! Out of a finished film: a GIF, a light MP4, or the whole project in one file. One at a time, never during a render.

use crate::queue::RenderQueue;
use crate::types::{Export, ExportKind, LiveMessage, RenderStatus, StartExport};
use ms_core::langue::l;
use ms_core::{dis, now_utc_iso, CoreError};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::sync::{watch, Semaphore};

static ONE: Semaphore = Semaphore::const_new(1);
const STOPPED: &str = "stopped";
/// The last ones are remembered: a file stays, its line goes.
const KEPT: usize = 20;
/// Never in the project that is sent: what is drawn again, and what may hold a secret.
const LEFT: [&str; 5] = ["tmp", "sorties", "partage", "node_modules", ".git"];

struct Going {
    export: Export,
    stop: watch::Sender<bool>,
}
#[derive(Clone, Default)]
pub(crate) struct Exports(Arc<Mutex<Vec<Going>>>);

struct Seen {
    seconds: f64,
    size: (u32, u32),
}

fn even(v: f64) -> u32 {
    ((v / 2.0).round() as u32 * 2).max(2)
}

impl RenderQueue {
    pub fn exports(&self) -> Vec<Export> {
        let all = self.exports.0.lock().unwrap();
        all.iter().rev().map(|g| g.export.clone()).collect()
    }
    pub fn export_state(&self, id: &str) -> Result<Export, CoreError> {
        let all = self.exports.0.lock().unwrap();
        let known = all.iter().find(|g| g.export.id == id);
        known
            .map(|g| g.export.clone())
            .ok_or_else(|| CoreError::NotFound(format!("export {id}")))
    }
    fn step_export(&self, id: &str, change: impl FnOnce(&mut Export)) {
        let mut all = self.exports.0.lock().unwrap();
        if let Some(g) = all.iter_mut().find(|g| g.export.id == id) {
            change(&mut g.export);
            self.tell_all(LiveMessage::Export(g.export.clone()));
        }
    }

    /// Starts, and answers at once: its progress is told as it goes.
    pub async fn export(&self, film: &str, ask: StartExport) -> Result<Export, CoreError> {
        let entry = self.library().entry(film).await?;
        let video = match &ask.video {
            Some(n) => entry
                .videos
                .iter()
                .find(|v| v.file_name().is_some_and(|f| f.to_string_lossy() == *n))
                .cloned()
                .ok_or_else(|| CoreError::NotFound(format!("video {n}")))?,
            None => entry.videos.first().cloned().unwrap_or_default(),
        };
        if ask.kind != ExportKind::Projet && video.as_os_str().is_empty() {
            return Err(CoreError::Validation(
                l(
                    "Ce film n’a pas encore de vidéo. Fais-la d’abord, puis exporte.",
                    "This film has no video yet. Make it first, then export.",
                )
                .into(),
            ));
        }
        for (what, v, min, max) in [
            ("width", ask.width.map(f64::from), 120.0, 3840.0),
            ("fps", ask.fps.map(f64::from), 1.0, 60.0),
            ("megabytes", ask.megabytes, 1.0, 2000.0),
        ] {
            if v.is_some_and(|v| !(min..=max).contains(&v)) {
                return Err(CoreError::Validation(format!("{what}: {min} to {max}")));
            }
        }
        let (stop, stopped) = watch::channel(false);
        let export = Export {
            id: ms_core::new_id(),
            film_id: entry.film.id.clone(),
            kind: ask.kind,
            status: RenderStatus::Queued,
            progress: 0,
            output: String::new(),
            size_bytes: 0,
            error: None,
            created_at: now_utc_iso(),
        };
        {
            let mut all = self.exports.0.lock().unwrap();
            let twice = all.iter().any(|g| {
                let e = &g.export;
                e.film_id == export.film_id
                    && e.kind == export.kind
                    && matches!(e.status, RenderStatus::Queued | RenderStatus::Running)
            });
            if twice {
                return Err(CoreError::Validation(
                    l(
                        "Cet export est déjà en cours.",
                        "This export is already going on.",
                    )
                    .into(),
                ));
            }
            all.push(Going {
                export: export.clone(),
                stop,
            });
            while all.len() > KEPT {
                let Some(old) = all.iter().position(|g| g.export.finished()) else {
                    break;
                };
                all.remove(old);
            }
        }
        self.tell_all(LiveMessage::Export(export.clone()));
        let (queue, id, dir) = (self.clone(), export.id.clone(), entry.dir.clone());
        tokio::spawn(async move {
            let done = queue.make(&id, &dir, &video, &ask, stopped).await;
            queue.step_export(&id, |e| match done {
                Ok(out) => {
                    (e.status, e.progress) = (RenderStatus::Done, 100);
                    e.size_bytes = out.metadata().map_or(0, |m| m.len());
                    e.output = out.to_string_lossy().into_owned();
                }
                Err(m) if m == STOPPED => e.status = RenderStatus::Cancelled,
                Err(m) => (e.status, e.error) = (RenderStatus::Failed, Some(m)),
            });
        });
        Ok(export)
    }
    pub fn stop_export(&self, id: &str) -> Result<Export, CoreError> {
        {
            let all = self.exports.0.lock().unwrap();
            if let Some(g) = all.iter().find(|g| g.export.id == id) {
                let _ = g.stop.send(true);
            }
        }
        self.export_state(id)
    }

    async fn make(
        &self,
        id: &str,
        dir: &Path,
        video: &Path,
        ask: &StartExport,
        mut stop: watch::Receiver<bool>,
    ) -> Result<PathBuf, String> {
        let _turn = tokio::select! {
            t = ONE.acquire() => t.map_err(|e| e.to_string())?,
            _ = stop.changed() => return Err(STOPPED.into()),
        };
        // A small computer does one heavy thing at a time.
        while self.is_drawing() {
            tokio::select! {
                () = tokio::time::sleep(Duration::from_millis(700)) => {}
                _ = stop.changed() => return Err(STOPPED.into()),
            }
        }
        self.step_export(id, |e| e.status = RenderStatus::Running);
        let folder = dir.join("partage");
        std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        let name = video.file_stem().unwrap_or_default().to_string_lossy();
        let (name, ext) = match ask.kind {
            ExportKind::Gif => (format!("{name}-{}", ask.width.unwrap_or(800)), "gif"),
            ExportKind::Mp4 => match ask.megabytes {
                Some(m) => (format!("{name}-{m:.0}mo"), "mp4"),
                None => (name.into_owned(), "mp4"),
            },
            ExportKind::Projet => {
                let name = dir.file_name().unwrap_or_default().to_string_lossy();
                (name.into_owned(), "zip")
            }
        };
        // Under another name until it is whole: a file cut by a stop is never taken for a good one.
        let part = folder.join(format!("{name}.part.{ext}"));
        let done = match ask.kind {
            ExportKind::Gif => self.gif(id, video, ask, &part, &mut stop).await,
            ExportKind::Mp4 => self.mp4(id, video, ask, &part, &mut stop).await,
            ExportKind::Projet => self.project(id, dir, video, &part, &mut stop).await,
        };
        let out = folder.join(format!("{name}.{ext}"));
        let done = done.and_then(|()| {
            let _ = std::fs::remove_file(&out);
            std::fs::rename(&part, &out).map_err(|e| {
                dis!(
                    "Le fichier ne se range pas, il est peut-être ouvert ailleurs : {e}",
                    "The file cannot be put away, it may be open elsewhere: {e}"
                )
            })
        });
        if done.is_err() {
            let _ = std::fs::remove_file(&part);
        }
        done.map(|()| out)
    }

    async fn look_at(&self, video: &Path) -> Result<Seen, String> {
        let said = self
            .library()
            .places()
            .command("ffprobe")
            .args(["-v", "error", "-select_streams", "v:0", "-show_entries"])
            .args(["stream=width,height:format=duration", "-of", "json"])
            .arg(video)
            .output()
            .await
            .map_err(|e| e.to_string())?;
        let v: serde_json::Value = serde_json::from_slice(&said.stdout).unwrap_or_default();
        let seconds = v["format"]["duration"]
            .as_str()
            .and_then(|d| d.parse().ok());
        let side = |n: &str| v["streams"][0][n].as_u64().unwrap_or(0) as u32;
        match seconds {
            Some(seconds) if side("width") > 0 => Ok(Seen {
                seconds,
                size: (side("width"), side("height")),
            }),
            _ => Err(l(
                "Cette vidéo ne se lit pas. Refais-la, puis exporte.",
                "This video cannot be read. Make it again, then export.",
            )
            .into()),
        }
    }

    /// Runs FFmpeg and tells how far it is, between two marks of the whole.
    async fn ffmpeg(
        &self,
        id: &str,
        args: &[&std::ffi::OsStr],
        seconds: f64,
        (from, to): (f64, f64),
        stop: &mut watch::Receiver<bool>,
    ) -> Result<(), String> {
        let mut c = self.library().places().command("ffmpeg");
        c.args(["-v", "error", "-nostdin", "-y", "-progress", "pipe:1"])
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        let mut child = c.spawn().map_err(|e| format!("FFmpeg : {e}"))?;
        let mut lines = BufReader::new(child.stdout.take().ok_or("FFmpeg")?).lines();
        let mut said = child.stderr.take().ok_or("FFmpeg")?;
        let words = tokio::spawn(async move {
            let mut t = Vec::new();
            let _ = said.read_to_end(&mut t).await;
            String::from_utf8_lossy(&t).into_owned()
        });
        let mut before = 0;
        loop {
            let line = tokio::select! {
                l = lines.next_line() => l,
                _ = stop.changed() => {
                    let _ = child.kill().await;
                    return Err(STOPPED.into());
                }
            };
            let Ok(Some(line)) = line else { break };
            let at = line
                .strip_prefix("out_time_us=")
                .and_then(|t| t.parse::<f64>().ok());
            if let Some(at) = at {
                let part = (at / 1e6 / seconds.max(0.1)).clamp(0.0, 1.0);
                let now = ((from + (to - from) * part) * 100.0) as u8;
                if now > before {
                    before = now;
                    self.step_export(id, |e| e.progress = e.progress.max(now));
                }
            }
        }
        let ok = child.wait().await.map_err(|e| e.to_string())?.success();
        if ok {
            return Ok(());
        }
        let words = words.await.unwrap_or_default();
        let last = words.trim().lines().last().unwrap_or("FFmpeg").to_owned();
        Err(last.chars().take(400).collect())
    }

    /// Its 256 colours are chosen from the whole film first: a GIF with ready-made colours turns grey and grainy.
    async fn gif(
        &self,
        id: &str,
        video: &Path,
        ask: &StartExport,
        out: &Path,
        stop: &mut watch::Receiver<bool>,
    ) -> Result<(), String> {
        let seen = self.look_at(video).await?;
        let wide = ask.width.unwrap_or(800).min(seen.size.0);
        let high = even(f64::from(wide) * f64::from(seen.size.1) / f64::from(seen.size.0));
        let (wide, fps) = (even(wide.into()), ask.fps.unwrap_or(15));
        let scale = format!("fps={fps},scale={wide}:{high}:flags=lanczos");
        let colours = out.with_extension("png");
        let first = format!("{scale},palettegen=max_colors=256:stats_mode=full");
        let second =
            format!("[0:v]{scale}[v];[v][1:v]paletteuse=dither=sierra2_4a:diff_mode=rectangle");
        let done = async {
            let args = ["-i".as_ref(), video.as_os_str(), "-vf".as_ref()];
            let args = [&args[..], &[first.as_ref(), colours.as_os_str()]].concat();
            self.ffmpeg(id, &args, seen.seconds, (0.0, 0.4), stop)
                .await?;
            let args = ["-i".as_ref(), video.as_os_str(), "-i".as_ref()];
            let more = [
                colours.as_os_str(),
                "-filter_complex".as_ref(),
                second.as_ref(),
                "-loop".as_ref(),
                "0".as_ref(),
                out.as_os_str(),
            ];
            let args = [&args[..], &more].concat();
            self.ffmpeg(id, &args, seen.seconds, (0.4, 0.99), stop)
                .await
        }
        .await;
        let _ = std::fs::remove_file(colours);
        done
    }

    /// Without a size: the same pictures, ready to be read while they arrive. With one: drawn again to fit in it.
    async fn mp4(
        &self,
        id: &str,
        video: &Path,
        ask: &StartExport,
        out: &Path,
        stop: &mut watch::Receiver<bool>,
    ) -> Result<(), String> {
        let seen = self.look_at(video).await?;
        let heavy = video.metadata().map_or(0, |m| m.len()) as f64 / 1e6;
        let Some(limit) = ask.megabytes.filter(|m| heavy > *m) else {
            let args = ["-i".as_ref(), video.as_os_str(), "-c".as_ref()];
            let more = [
                "copy".as_ref(),
                "-movflags".as_ref(),
                "+faststart".as_ref(),
                out.as_os_str(),
            ];
            return self
                .ffmpeg(
                    id,
                    &[&args[..], &more].concat(),
                    seen.seconds,
                    (0.0, 0.99),
                    stop,
                )
                .await;
        };
        let rate = (limit * 8000.0 * 0.95 / seen.seconds) - 128.0;
        if rate < 250.0 {
            let least = ((250.0 + 128.0) * seen.seconds / 7600.0).ceil();
            return Err(dis!(
                "{limit} Mo, c’est trop peu pour cette durée : demande au moins {least} Mo.",
                "{limit} MB is too little for this length: ask for {least} MB at least."
            ));
        }
        // Few bits for many pixels make blocks: a smaller clean picture is better.
        let lines = if rate < 2500.0 && seen.size.1 >= 1080 {
            720
        } else {
            seen.size.1
        };
        let log = out.with_extension("passe");
        let (rate_, most) = (format!("{rate:.0}k"), format!("{:.0}k", rate * 1.6));
        let (room, scale) = (
            format!("{:.0}k", rate * 2.0),
            format!("scale=-2:{lines}:flags=lanczos"),
        );
        let common = [
            "-i".as_ref(),
            video.as_os_str(),
            "-vf".as_ref(),
            scale.as_ref(),
            "-c:v".as_ref(),
            "libx264".as_ref(),
            "-preset".as_ref(),
            "medium".as_ref(),
            "-b:v".as_ref(),
            rate_.as_ref(),
            "-maxrate".as_ref(),
            most.as_ref(),
            "-bufsize".as_ref(),
            room.as_ref(),
            "-pix_fmt".as_ref(),
            "yuv420p".as_ref(),
            "-passlogfile".as_ref(),
            log.as_os_str(),
        ];
        let first = ["-pass", "1", "-an", "-f", "null", "-"].map(std::ffi::OsStr::new);
        let second = ["-pass", "2", "-c:a", "aac", "-b:a", "128k"].map(std::ffi::OsStr::new);
        let last = ["-movflags".as_ref(), "+faststart".as_ref(), out.as_os_str()];
        let done = async {
            let args = [&common[..], &first].concat();
            self.ffmpeg(id, &args, seen.seconds, (0.0, 0.45), stop)
                .await?;
            let args = [&common[..], &second, &last].concat();
            self.ffmpeg(id, &args, seen.seconds, (0.45, 0.99), stop)
                .await
        }
        .await;
        let folder = out.parent().unwrap_or(Path::new("."));
        let mine = log
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        for f in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            if f.file_name().to_string_lossy().starts_with(&mine) {
                let _ = std::fs::remove_file(f.path());
            }
        }
        done
    }

    async fn project(
        &self,
        id: &str,
        dir: &Path,
        video: &Path,
        out: &Path,
        stop: &mut watch::Receiver<bool>,
    ) -> Result<(), String> {
        let (queue, id, stop) = (self.clone(), id.to_owned(), stop.clone());
        let (dir, video, out) = (dir.to_owned(), video.to_owned(), out.to_owned());
        tokio::task::spawn_blocking(move || {
            pack(&dir, &video, &out, |part| {
                queue.step_export(&id, |e| e.progress = (part * 99.0) as u8);
                !*stop.borrow()
            })
        })
        .await
        .map_err(|e| e.to_string())?
    }
}

fn files_of(dir: &Path, top: bool, all: &mut Vec<PathBuf>) {
    for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = f.file_name().to_string_lossy().into_owned();
        // A link could lead out of the project.
        let Ok(kind) = f.file_type() else { continue };
        if kind.is_symlink() || name.starts_with(".env") || (top && LEFT.contains(&name.as_str())) {
            continue;
        }
        if kind.is_dir() {
            files_of(&f.path(), false, all);
        } else {
            all.push(f.path());
        }
    }
}

/// The project, and its last video. Opened elsewhere, it renders the same film.
fn pack(
    dir: &Path,
    video: &Path,
    out: &Path,
    mut goes_on: impl FnMut(f64) -> bool,
) -> Result<(), String> {
    let mut all = Vec::new();
    files_of(dir, true, &mut all);
    all.sort();
    if video.is_file() {
        all.push(video.to_owned());
    }
    let size = |f: &PathBuf| f.metadata().map_or(0, |m| m.len());
    let whole = all.iter().map(size).sum::<u64>().max(1) as f64;
    let mut zip = zip::ZipWriter::new(std::fs::File::create(out).map_err(|e| e.to_string())?);
    let root = dir.file_name().unwrap_or_default().to_string_lossy();
    let (mut done, mut said) = (0u64, 0);
    let mut piece = vec![0; 1 << 20];
    for f in &all {
        let Ok(inside) = f.strip_prefix(dir) else {
            continue;
        };
        let name = format!("{root}/{}", inside.to_string_lossy().replace('\\', "/"));
        // Pictures, sounds and videos are already as small as they get.
        let ext = f
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();
        let packed = [
            "mp4", "webm", "mov", "jpg", "jpeg", "png", "webp", "mp3", "m4a", "gif",
        ]
        .contains(&ext.as_str());
        let how = if packed {
            zip::CompressionMethod::Stored
        } else {
            zip::CompressionMethod::Deflated
        };
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(how)
            .large_file(size(f) > u64::from(u32::MAX) / 2);
        zip.start_file(name, options).map_err(|e| e.to_string())?;
        let mut from = std::fs::File::open(f).map_err(|e| format!("{} : {e}", f.display()))?;
        loop {
            let n = from.read(&mut piece).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            zip.write_all(&piece[..n]).map_err(|e| e.to_string())?;
            done += n as u64;
            let part = done as f64 / whole;
            if (part * 100.0) as u32 > said {
                said = (part * 100.0) as u32;
                if !goes_on(part) {
                    return Err(STOPPED.into());
                }
            }
        }
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_packed_project_leaves_drafts_and_secrets_and_keeps_its_last_video() {
        let d = std::env::temp_dir().join(format!("ms-films-paquet-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let film = d.join("mon-film");
        for (f, t) in [
            ("film.json", "{}"),
            ("medias/rue.jpg", "image"),
            ("tmp/a.png", "x"),
            (".env.local", "CLE=1"),
            ("sorties/v01.mp4", "vieille"),
            ("sorties/v02.mp4", "neuve"),
        ] {
            let p = film.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, t).unwrap();
        }
        let out = d.join("a.zip");
        pack(&film, &film.join("sorties/v02.mp4"), &out, |_| true).unwrap();
        let mut z = zip::ZipArchive::new(std::fs::File::open(&out).unwrap()).unwrap();
        let mut names: Vec<_> = z.file_names().map(str::to_owned).collect();
        names.sort();
        assert_eq!(
            names,
            [
                "mon-film/film.json",
                "mon-film/medias/rue.jpg",
                "mon-film/sorties/v02.mp4"
            ]
        );
        let mut t = String::new();
        z.by_name("mon-film/sorties/v02.mp4")
            .unwrap()
            .read_to_string(&mut t)
            .unwrap();
        assert_eq!(t, "neuve");
        assert_eq!(
            pack(&film, Path::new(""), &out, |_| false),
            Err(STOPPED.into())
        );
        std::fs::remove_dir_all(d).unwrap();
    }
}

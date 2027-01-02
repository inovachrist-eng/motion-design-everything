//! Real pictures of a film: a large one, and a strip of moments to scrub with the mouse.

use crate::library::{picture_key, Library};
use ms_core::CoreError;
use std::path::{Path, PathBuf};
use tokio::sync::Semaphore;

/// Pictures in the strip. The window reads this number from the shape of the picture.
pub const STRIP: usize = 12;
/// One at a time: a slow computer must stay usable while the page fills.
static ONE: Semaphore = Semaphore::const_new(1);

/// Small pictures of a whole video, kept in memory as light files: the hand moves on the film and each one shows at once.
#[derive(Clone)]
pub struct Reel {
    /// Seconds between two pictures.
    pub step: f64,
    pub pictures: std::sync::Arc<Vec<Vec<u8>>>,
}
const REEL: f64 = 240.0;
/// Videos whose small pictures stay on the disk.
const REELS: usize = 12;

fn fail(what: &str, e: impl std::fmt::Display) -> CoreError {
    CoreError::Internal(format!("{what}: {e}"))
}

/// The pictures already drawn of each scene, in the order of the film: the number of the scene, from 0, and the file.
pub fn drawn(film: &Path) -> Vec<(usize, PathBuf)> {
    let number = |p: &Path| -> Option<usize> {
        let name = p.file_name()?.to_str()?.strip_prefix("scene-")?;
        let name = name.strip_suffix(".png")?;
        name.split('-')
            .next()?
            .parse::<usize>()
            .ok()?
            .checked_sub(1)
    };
    let mut all: Vec<_> = std::fs::read_dir(film.join("tmp/apercu"))
        .into_iter()
        .flatten()
        .filter_map(|e| Some(e.ok()?.path()))
        .filter_map(|p| Some((number(&p)?, p)))
        .collect();
    all.sort();
    all
}

impl Library {
    fn pictures_dir(&self) -> PathBuf {
        self.places().data.join("cache/films")
    }

    pub(crate) fn known_length(&self, key: &str) -> Option<f64> {
        if let Some(sec) = self.lengths.lock().unwrap().get(key) {
            return Some(*sec);
        }
        let sec = std::fs::read_to_string(self.pictures_dir().join(format!("{key}.sec")))
            .ok()?
            .parse()
            .ok()?;
        self.lengths.lock().unwrap().insert(key.into(), sec);
        Some(sec)
    }

    async fn measure(&self, video: &Path, key: &str) -> Result<f64, CoreError> {
        if let Some(sec) = self.known_length(key) {
            return Ok(sec);
        }
        // The first thing written there, on a new computer.
        std::fs::create_dir_all(self.pictures_dir())
            .map_err(|e| fail("create picture folder", e))?;
        let said = self
            .places()
            .command("ffprobe")
            .args([
                "-v",
                "error",
                "-show_entries",
                "format=duration",
                "-of",
                "csv=p=0",
            ])
            .arg(video)
            .output()
            .await
            .map_err(|e| fail("ffprobe", e))?;
        let sec: f64 = String::from_utf8_lossy(&said.stdout)
            .trim()
            .parse()
            .map_err(|_| CoreError::Validation(format!("unreadable video: {}", video.display())))?;
        std::fs::write(
            self.pictures_dir().join(format!("{key}.sec")),
            sec.to_string(),
        )
        .map_err(|e| fail("write length", e))?;
        self.lengths.lock().unwrap().insert(key.into(), sec);
        Ok(sec)
    }

    /// Draws the picture once, then gives the kept file. `strip` asks for the moments side by side.
    pub async fn picture(&self, id: &str, strip: bool) -> Result<PathBuf, CoreError> {
        let entry = self.entry(id).await?;
        let video = entry
            .videos
            .first()
            .ok_or_else(|| CoreError::NotFound(format!("video of film {id}")))?;
        let key = picture_key(video);
        let dir = self.pictures_dir();
        let out = dir.join(format!(
            "{key}-{}.jpg",
            if strip { "bande" } else { "grande" }
        ));
        if out.is_file() {
            return Ok(out);
        }
        let _turn = ONE.acquire().await.map_err(|e| fail("pictures", e))?;
        if out.is_file() {
            return Ok(out);
        }
        let sec = self.measure(video, &key).await?;
        let moments: Vec<f64> = if strip {
            (0..STRIP)
                .map(|i| sec * (i as f64 + 0.5) / STRIP as f64)
                .collect()
        } else {
            vec![sec * 0.38]
        };
        let (size, end) = if strip {
            ((384, 216), format!("hstack=inputs={STRIP}"))
        } else {
            ((1600, 900), "null".into())
        };
        self.draw(video, &moments, size, &end, &out).await?;
        Ok(out)
    }

    /// Made once for each video, with one thread: the window and a render keep the rest of the computer.
    pub async fn reel(&self, video: &Path) -> Result<Reel, CoreError> {
        let key = picture_key(video);
        let dir = self.pictures_dir().join(format!("{key}-bobine"));
        let _turn = ONE.acquire().await.map_err(|e| fail("pictures", e))?;
        let sec = self.measure(video, &key).await?;
        let step = (sec / REEL).max(0.25);
        if !dir.is_dir() {
            let start = std::time::Instant::now();
            let part = self.pictures_dir().join(format!("{key}-bobine.part"));
            let _ = std::fs::remove_dir_all(&part);
            std::fs::create_dir_all(&part).map_err(|e| fail("create picture folder", e))?;
            let mut cmd = self.places().command("ffmpeg");
            cmd.args(["-v", "error", "-y", "-threads", "1"]);
            if sec > 600.0 {
                // Long: only the pictures that read by themselves, or it would take minutes.
                cmd.args(["-skip_frame", "nokey"]);
            }
            let done = cmd
                .arg("-i")
                .arg(video)
                .args(["-an", "-vf"])
                .arg(format!("fps=1/{step}:round=up,scale=480:480:force_original_aspect_ratio=decrease:force_divisible_by=2"))
                .args(["-q:v", "5"])
                .arg(part.join("%04d.jpg"))
                .kill_on_drop(true)
                .output()
                .await
                .map_err(|e| fail("ffmpeg", e))?;
            if !done.status.success() {
                let _ = std::fs::remove_dir_all(&part);
                return Err(fail("draw reel", String::from_utf8_lossy(&done.stderr)));
            }
            std::fs::rename(&part, &dir).map_err(|e| fail("keep reel", e))?;
            let made_ms = start.elapsed().as_millis() as u64;
            let count = std::fs::read_dir(&dir)
                .into_iter()
                .flatten()
                .filter_map(Result::ok)
                .count() as u64;
            let avg_ms_per_thumb = made_ms / count.max(1);
            tracing::info!(
                target: "mesure",
                duration_ms = made_ms,
                made_ms,
                seconds = sec as u64,
                count,
                avg_ms_per_thumb,
                cache_hit = 0u64,
                cache_miss = count,
                "petites images"
            );
            self.leave_old_reels();
        }
        let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
            .map_err(|e| fail("read reel", e))?
            .filter_map(|e| Some(e.ok()?.path()))
            .collect();
        files.sort();
        let pictures = files.iter().filter_map(|f| std::fs::read(f).ok()).collect();
        Ok(Reel {
            step,
            pictures: std::sync::Arc::new(pictures),
        })
    }
    fn leave_old_reels(&self) {
        let all = std::fs::read_dir(self.pictures_dir()).into_iter().flatten();
        let mut reels: Vec<_> = all
            .filter_map(|e| Some(e.ok()?.path()))
            .filter(|p| p.to_string_lossy().ends_with("-bobine"))
            .filter_map(|p| Some((p.metadata().ok()?.modified().ok()?, p)))
            .collect();
        reels.sort();
        for (_, old) in reels.iter().rev().skip(REELS) {
            let _ = std::fs::remove_dir_all(old);
        }
    }

    /// Twelve moments of a finished video on one sheet, its first and its last picture included: what an AI looks at.
    pub async fn sheet(&self, video: &Path) -> Result<PathBuf, CoreError> {
        let written = |v: &Path| v.metadata()?.modified();
        let when = written(video).map_err(|e| fail("read video", e))?;
        let when = when
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let name = video.file_stem().unwrap_or_default().to_string_lossy();
        let key = format!("{name}-{when}");
        let out = self.pictures_dir().join(format!("{key}-planche.jpg"));
        let _turn = ONE.acquire().await.map_err(|e| fail("pictures", e))?;
        let sec = self.measure(video, &key).await?;
        let last = (sec - 0.12).max(0.0);
        let moments: Vec<f64> = (0..STRIP)
            .map(|i| last * i as f64 / (STRIP - 1) as f64)
            .collect();
        let end = format!("concat=n={STRIP}:v=1,tile=4x3:padding=6");
        self.draw(video, &moments, (480, 270), &end, &out).await?;
        Ok(out)
    }

    /// The key moments of each scene of a film, drawn by the engine before any render: start, middle and end, and more
    /// sides of a scene in volume. A long film gives one moment for each scene, so that the sheet stays readable.
    pub async fn look(&self, film: &Path, scenes: usize) -> Result<PathBuf, CoreError> {
        let folder = film.parent().unwrap_or(film).join("tmp/apercu");
        let made = crate::source::make(film)?;
        let _turn = ONE.acquire().await.map_err(|e| fail("pictures", e))?;
        let mut cmd = self.places().command("node");
        cmd.args(["--experimental-strip-types", "--no-warnings"])
            .arg(self.places().engine.join("scripts/render-artistique.mjs"))
            .arg("--spec")
            .arg(made)
            .args(["--preview-only", "--preview-dir"])
            .arg(&folder)
            .arg("--cache-dir")
            .arg(self.places().data.join("cache/scenes-web"));
        if scenes <= 8 {
            cmd.arg("--preview-multi");
        }
        let done = tokio::time::timeout(std::time::Duration::from_secs(240), cmd.output())
            .await
            .map_err(|_| fail("preview", "over four minutes"))?
            .map_err(|e| fail("preview", e))?;
        let said = String::from_utf8_lossy(&done.stdout);
        let made = said.trim().lines().last().and_then(|l| {
            let v: serde_json::Value = serde_json::from_str(l).ok()?;
            Some(PathBuf::from(v["sheet"].as_str()?))
        });
        made.ok_or_else(|| {
            let words = String::from_utf8_lossy(&done.stderr);
            let end: Vec<&str> = words.trim().lines().rev().take(8).collect();
            let end: Vec<&str> = end.into_iter().rev().collect();
            fail("preview", end.join("\n"))
        })
    }

    async fn draw(
        &self,
        video: &Path,
        moments: &[f64],
        (w, h): (u32, u32),
        end: &str,
        out: &Path,
    ) -> Result<(), CoreError> {
        let mut cmd = self.places().command("ffmpeg");
        cmd.args(["-v", "error", "-y", "-threads", "1"]);
        for at in moments {
            cmd.args(["-ss", &format!("{at:.3}"), "-t", "0.2", "-i"])
                .arg(video);
        }
        // Vertical films keep their shape on a black ground.
        let fit = format!("scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2,setsar=1");
        let mut graph: Vec<String> = (0..moments.len())
            .map(|i| format!("[{i}:v]{fit},trim=end_frame=1[p{i}]"))
            .collect();
        let all: String = (0..moments.len()).map(|i| format!("[p{i}]")).collect();
        graph.push(format!("{all}{end}[o]"));
        let part = out.with_extension("part.jpg");
        let done = cmd
            .args([
                "-filter_complex",
                &graph.join(";"),
                "-map",
                "[o]",
                "-frames:v",
                "1",
                "-q:v",
                "3",
            ])
            .arg(&part)
            .output()
            .await
            .map_err(|e| fail("ffmpeg", e))?;
        if !done.status.success() {
            return Err(fail("draw picture", String::from_utf8_lossy(&done.stderr)));
        }
        std::fs::rename(&part, out).map_err(|e| fail("keep picture", e))
    }
}

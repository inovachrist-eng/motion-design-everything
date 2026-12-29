//! Real pictures of a film: a large one, and a strip of moments to scrub with the mouse.

use crate::library::{picture_key, Library};
use ms_core::CoreError;
use std::path::{Path, PathBuf};
use tokio::sync::Semaphore;

/// Pictures in the strip. The portal reads this number from the shape of the picture.
pub const STRIP: usize = 12;
/// One at a time: a slow computer must stay usable while the page fills.
static ONE: Semaphore = Semaphore::const_new(1);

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
        std::fs::create_dir_all(&dir).map_err(|e| fail("create picture folder", e))?;
        let sec = self.measure(video, &key).await?;
        let moments: Vec<f64> = if strip {
            (0..STRIP)
                .map(|i| sec * (i as f64 + 0.5) / STRIP as f64)
                .collect()
        } else {
            vec![sec * 0.38]
        };
        let (w, h) = if strip { (384, 216) } else { (1600, 900) };
        let mut cmd = self.places().command("ffmpeg");
        cmd.args(["-v", "error", "-y", "-threads", "1"]);
        for at in &moments {
            cmd.args(["-ss", &format!("{at:.3}"), "-t", "0.2", "-i"])
                .arg(video);
        }
        // Vertical films keep their shape on a black ground.
        let fit = format!("scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2,setsar=1");
        let mut graph: Vec<String> = (0..moments.len())
            .map(|i| format!("[{i}:v]{fit},trim=end_frame=1[p{i}]"))
            .collect();
        let all: String = (0..moments.len()).map(|i| format!("[p{i}]")).collect();
        graph.push(if strip {
            format!("{all}hstack=inputs={STRIP}[o]")
        } else {
            format!("{all}null[o]")
        });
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
        std::fs::rename(&part, &out).map_err(|e| fail("keep picture", e))?;
        Ok(out)
    }
}

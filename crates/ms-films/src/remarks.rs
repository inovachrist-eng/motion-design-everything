//! What a person says of a video: a moment, a place in the picture, a few words.
//! Kept in the project folder (`retours.json`), so that the AI reads it with the rest and it travels with the project.

use crate::library::Entry;
use crate::queue::RenderQueue;
use crate::types::*;
use ms_core::{new_id, now_utc_iso, CoreError};
use std::path::Path;

pub const FILE: &str = "retours.json";
/// One change at a time: two pages must not erase each other's words.
static ONE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

pub fn read(dir: &Path) -> Vec<Remark> {
    std::fs::read_to_string(dir.join(FILE))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn write(dir: &Path, all: &[Remark]) -> Result<(), CoreError> {
    let fail = |e: std::io::Error| CoreError::Internal(format!("keep remarks: {e}"));
    let text = serde_json::to_string_pretty(all)
        .map_err(|e| CoreError::Internal(format!("write remarks: {e}")))?;
    let part = dir.join(format!("{FILE}.part"));
    std::fs::write(&part, text).map_err(fail)?;
    std::fs::rename(&part, dir.join(FILE)).map_err(fail)
}

fn words(text: &str) -> Result<String, CoreError> {
    let text: String = text.trim().chars().take(2000).collect();
    if text.is_empty() {
        return Err(CoreError::Validation("a remark needs words".into()));
    }
    Ok(text)
}

/// A place in the picture goes from 0 to 1, whatever its size.
fn part(x: Option<f64>) -> Option<f64> {
    x.filter(|x| x.is_finite()).map(|x| x.clamp(0.0, 1.0))
}

impl RenderQueue {
    pub async fn add_remark(&self, film_id: &str, ask: AddRemark) -> Result<Remark, CoreError> {
        let Entry { film, dir, .. } = self.library().entry(film_id).await?;
        let _turn = ONE.lock().await;
        let mut all = read(&dir);
        let made = Remark {
            id: new_id(),
            at_sec: ask.at_sec.filter(|s| s.is_finite() && *s >= 0.0),
            x: part(ask.x),
            y: part(ask.y),
            scene: ask.scene.filter(|s| !s.is_empty()),
            video: ask.video.filter(|v| !v.is_empty()),
            text: words(&ask.text)?,
            answer: None,
            done: false,
            created_at: now_utc_iso(),
        };
        all.push(made.clone());
        write(&dir, &all)?;
        self.journal().remarks_changed(&film.id);
        Ok(made)
    }

    pub async fn change_remark(
        &self,
        film_id: &str,
        id: &str,
        ask: ChangeRemark,
    ) -> Result<Remark, CoreError> {
        let Entry { film, dir, .. } = self.library().entry(film_id).await?;
        let _turn = ONE.lock().await;
        let mut all = read(&dir);
        let one = all
            .iter_mut()
            .find(|r| r.id == id)
            .ok_or_else(|| CoreError::NotFound(format!("remark {id}")))?;
        if let Some(done) = ask.done {
            one.done = done;
        }
        if let Some(answer) = ask.answer {
            one.answer = Some(words(&answer)?);
        }
        let now = one.clone();
        write(&dir, &all)?;
        self.journal().remarks_changed(&film.id);
        Ok(now)
    }

    pub async fn remove_remark(&self, film_id: &str, id: &str) -> Result<(), CoreError> {
        let Entry { film, dir, .. } = self.library().entry(film_id).await?;
        let _turn = ONE.lock().await;
        let mut all = read(&dir);
        let before = all.len();
        all.retain(|r| r.id != id);
        if all.len() == before {
            return Err(CoreError::NotFound(format!("remark {id}")));
        }
        write(&dir, &all)?;
        self.journal().remarks_changed(&film.id);
        Ok(())
    }
}

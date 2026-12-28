//! What a person decides once: language, share of the computer, room on the disk, words spent by the AI.

use crate::queue::RenderQueue;
use crate::types::*;
use ms_core::CoreError;
use std::path::{Path, PathBuf};

const KEY: &str = "preferences";
pub const LANGUAGES: [&str; 2] = ["fr", "en"];
const CACHE_GB: std::ops::RangeInclusive<u32> = 1..=50;

impl Default for Preferences {
    fn default() -> Self {
        Self {
            language: "fr".into(),
            power: Power::Normal,
            profile: "preview".into(),
            cache_gb: 4,
            open_portal: false,
            ai_saving: false,
        }
    }
}

fn weigh(dir: &Path) -> u64 {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| match e.metadata() {
            Ok(m) if m.is_dir() => weigh(&e.path()),
            Ok(m) => m.len(),
            Err(_) => 0,
        })
        .sum()
}

impl RenderQueue {
    pub async fn preferences(&self) -> Result<Preferences, CoreError> {
        // One unreadable value must not take the others away.
        let kept = self.setting(KEY).await?.unwrap_or_default();
        Ok(
            serde_json::from_str::<ChangePreferences>(&kept).map_or_else(
                |_| Preferences::default(),
                |c| Preferences::default().with(c),
            ),
        )
    }

    pub async fn change_preferences(
        &self,
        ask: ChangePreferences,
    ) -> Result<Preferences, CoreError> {
        let wrong = |what: &str| Err(CoreError::Validation(what.into()));
        if ask
            .language
            .as_deref()
            .is_some_and(|l| !LANGUAGES.contains(&l))
        {
            return wrong("language must be fr or en");
        }
        if ask
            .profile
            .as_deref()
            .is_some_and(|p| !crate::queue::PROFILES.contains(&p))
        {
            return wrong("profile must be draft, preview or production");
        }
        if ask.cache_gb.is_some_and(|n| !CACHE_GB.contains(&n)) {
            return wrong("cache_gb must be 1 to 50");
        }
        let now = self.preferences().await?.with(ask);
        let text = serde_json::to_string(&now)
            .map_err(|e| CoreError::Internal(format!("keep preferences: {e}")))?;
        self.keep_setting(KEY, &text).await?;
        self.tell_all(LiveMessage::Preferences(now.clone()));
        Ok(now)
    }

    /// Scenes and pictures already drawn. They only save time: a film never needs them to exist.
    fn kept_folders(&self) -> Vec<PathBuf> {
        let cache = self.library().places().data.join("cache");
        ["scenes-web", "moteur", "films"]
            .map(|d| cache.join(d))
            .to_vec()
    }

    pub async fn cache(&self) -> CacheState {
        let dirs = self.kept_folders();
        let bytes = tokio::task::spawn_blocking(move || dirs.iter().map(|d| weigh(d)).sum())
            .await
            .unwrap_or(0);
        CacheState { bytes }
    }

    pub async fn clear_cache(&self) -> Result<CacheState, CoreError> {
        if self.is_drawing() {
            return Err(CoreError::Conflict(
                "a render is using these files, try again when it ends".into(),
            ));
        }
        for dir in self.kept_folders().into_iter().filter(|d| d.is_dir()) {
            tokio::fs::remove_dir_all(&dir)
                .await
                .map_err(|e| CoreError::Internal(format!("empty {}: {e}", dir.display())))?;
        }
        Ok(self.cache().await)
    }
}

impl Preferences {
    fn with(self, ask: ChangePreferences) -> Self {
        Self {
            language: ask.language.unwrap_or(self.language),
            power: ask.power.unwrap_or(self.power),
            profile: ask.profile.unwrap_or(self.profile),
            cache_gb: ask.cache_gb.unwrap_or(self.cache_gb),
            open_portal: ask.open_portal.unwrap_or(self.open_portal),
            ai_saving: ask.ai_saving.unwrap_or(self.ai_saving),
        }
    }
}

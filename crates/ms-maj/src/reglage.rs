//! What the person chose about updates, kept in the data folder of the program (`mise-a-jour.json`).

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// GitHub answers 60 questions an hour to a computer without an account: once every 10 minutes (6/h) is safe and fast.
pub const ENTRE_DEUX: u64 = 10 * 60;
const FICHIER: &str = "mise-a-jour.json";

/// Release channel chosen by the user.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Canal {
    #[default]
    Stable,
    Beta,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(default)]
pub struct Reglage {
    /// Look for a new version by itself, every `ENTRE_DEUX` seconds while the window is open.
    pub auto: bool,
    /// When it was last asked, in seconds since 1970.
    pub vu: u64,
    /// A version the person said "not now" to: it is not offered again by itself.
    pub ignoree: String,
    /// Release channel (`stable` or `beta`).
    pub canal: Canal,
    /// Optional non-GitHub HTTPS base URL serving signed manifest, `.sig`, and `.pack`.
    pub source_url: Option<String>,
}
impl Default for Reglage {
    fn default() -> Self {
        Self {
            auto: true,
            vu: 0,
            ignoree: String::new(),
            canal: Canal::Stable,
            source_url: None,
        }
    }
}

pub fn maintenant() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn chemin(donnees: &Path) -> PathBuf {
    donnees.join(FICHIER)
}

impl Reglage {
    pub fn lis(donnees: &Path) -> Self {
        std::fs::read(chemin(donnees))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }
    pub fn ecris(&self, donnees: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(donnees)?;
        let texte = serde_json::to_string_pretty(self).unwrap_or_default();
        std::fs::write(chemin(donnees), texte)
    }
    /// Time to ask GitHub again, without the person asking. `MDE_SANS_MISE_A_JOUR` turns it off everywhere.
    pub fn a_demander(&self, maintenant: u64) -> bool {
        self.auto
            && std::env::var_os("MDE_SANS_MISE_A_JOUR").is_none()
            && maintenant.saturating_sub(self.vu) >= ENTRE_DEUX
    }
    /// Effective custom mirror URL: `MDE_UPDATE_URL` env var takes precedence over `source_url`.
    pub fn miroir(&self) -> Option<String> {
        std::env::var("MDE_UPDATE_URL")
            .ok()
            .or_else(|| self.source_url.clone())
            .map(|s| s.trim().trim_end_matches('/').to_owned())
            .filter(|s| !s.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn github_is_asked_at_most_every_ten_minutes_and_never_when_turned_off() {
        assert_eq!(ENTRE_DEUX, 600);
        let mut r = Reglage::default();
        assert!(r.a_demander(1_000_000));
        r.vu = 1_000_000;
        assert!(!r.a_demander(1_000_000 + ENTRE_DEUX - 1));
        assert!(r.a_demander(1_000_000 + ENTRE_DEUX));
        r.auto = false;
        assert!(!r.a_demander(u64::MAX));
    }

    #[test]
    fn the_choice_is_kept_and_a_damaged_file_gives_the_usual_one() {
        let d = std::env::temp_dir().join(format!("ms-maj-reglage-{}", std::process::id()));
        let r = Reglage {
            auto: false,
            vu: 7,
            ignoree: "0.8.0".into(),
            canal: Canal::Beta,
            source_url: Some("https://updates.example.com/motion-studio".into()),
        };
        r.ecris(&d).unwrap();
        assert_eq!(Reglage::lis(&d), r);
        // Backwards compatibility with legacy 0.7.5/0.7.6 settings files without canal/source_url.
        std::fs::write(d.join(FICHIER), r#"{"auto":true,"vu":42,"ignoree":""}"#).unwrap();
        let legacy = Reglage::lis(&d);
        assert_eq!(legacy.canal, Canal::Stable);
        assert!(legacy.source_url.is_none());
        assert_eq!(legacy.vu, 42);
        std::fs::write(d.join(FICHIER), "{pas du json").unwrap();
        assert_eq!(Reglage::lis(&d), Reglage::default());
        let _ = std::fs::remove_dir_all(&d);
    }
}

//! What each AI used, as it said it itself. One line for each answer, in the data folder.

use crate::Conso;
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug, PartialEq)]
pub struct Usage {
    pub ms: u64,
    pub ia: String,
    pub modele: String,
    pub conso: Conso,
    /// From the question to the end of the answer, in thousandths of a second. 0 when it was not kept.
    pub duree: u64,
    /// The film it worked on, by its id.
    pub film: String,
}
pub fn maintenant() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}
fn fichier(donnees: &Path) -> PathBuf {
    donnees.join("ia-usage.jsonl")
}
pub fn note(donnees: &Path, u: &Usage) -> std::io::Result<()> {
    std::fs::create_dir_all(donnees)?;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(fichier(donnees))?;
    let c = &u.conso;
    writeln!(
        f,
        "{}",
        json!({"ms": u.ms, "ia": u.ia, "modele": u.modele, "entree": c.entree, "sortie": c.sortie, "cache": c.cache, "cout": c.cout, "duree": u.duree, "film": u.film})
    )
}
pub fn lis(donnees: &Path) -> Vec<Usage> {
    let un = |l: &str| {
        let v: Value = serde_json::from_str(l).ok()?;
        let n = |k: &str| v[k].as_u64().unwrap_or(0);
        Some(Usage {
            ms: v["ms"].as_u64()?,
            ia: v["ia"].as_str()?.into(),
            modele: v["modele"].as_str().unwrap_or_default().into(),
            duree: n("duree"),
            film: v["film"].as_str().unwrap_or_default().into(),
            conso: Conso {
                entree: n("entree"),
                sortie: n("sortie"),
                cache: n("cache"),
                cout: v["cout"].as_f64(),
            },
        })
    };
    std::fs::read_to_string(fichier(donnees))
        .unwrap_or_default()
        .lines()
        .filter_map(un)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_noted_is_read_again() {
        let d = std::env::temp_dir().join(format!("ms-agents-conso-{}", std::process::id()));
        let u = Usage {
            ms: 7,
            ia: "Claude".into(),
            modele: "m".into(),
            duree: 1500,
            film: "f".into(),
            conso: Conso {
                entree: 3,
                sortie: 2,
                cache: 1,
                cout: Some(0.5),
            },
        };
        note(&d, &u).unwrap();
        note(&d, &u).unwrap();
        assert_eq!(lis(&d), [u.clone(), u]);
        std::fs::remove_dir_all(d).unwrap();
    }
}

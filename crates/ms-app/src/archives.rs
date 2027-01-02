//! The conversations on the disk: one file for each, in a folder for each film. What was said is never lost with the window.

use crate::discussion::Tour;
use ms_agents::Modele;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Kept for one film; the oldest leave first.
const GARDEES: usize = 60;

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Archive {
    pub ia: String,
    pub modele: Option<Modele>,
    pub effort: Option<String>,
    /// The AI that opened its own session, and the name it gave to it.
    pub session: Option<(String, String)>,
    pub tours: Vec<Tour>,
}
/// One line of the list: when it started, and its first question.
#[derive(Clone, Debug, PartialEq)]
pub struct Titre {
    pub ms: u64,
    pub mots: String,
    pub fichier: PathBuf,
}

pub fn dossier(donnees: &Path, film: &str) -> PathBuf {
    donnees.join("discussions").join(film)
}
pub fn neuve(donnees: &Path, film: &str) -> PathBuf {
    let ms = ms_agents::conso::maintenant();
    dossier(donnees, film).join(format!("{ms}.json"))
}
fn ms(f: &Path) -> Option<u64> {
    (f.extension()? == "json").then(|| f.file_stem()?.to_str()?.parse().ok())?
}

/// Written beside, then put in place: a computer that stops in the middle leaves the former one whole.
pub fn garde(fichier: &Path, a: &Archive) -> std::io::Result<()> {
    let chez = fichier.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(chez)?;
    let aside = fichier.with_extension("tmp");
    std::fs::write(&aside, serde_json::to_vec(a)?)?;
    std::fs::rename(aside, fichier)
}
pub fn lis(fichier: &Path) -> Option<Archive> {
    let mut a: Archive = serde_json::from_slice(&std::fs::read(fichier).ok()?).ok()?;
    for t in &mut a.tours {
        t.reprend();
    }
    Some(a)
}

/// Those of a film, the newest first. A damaged one is left alone and not shown.
pub fn liste(donnees: &Path, film: &str) -> Vec<Titre> {
    let mut l: Vec<(u64, PathBuf)> = std::fs::read_dir(dossier(donnees, film))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| Some((ms(&e.path())?, e.path())))
        .collect();
    l.sort_by_key(|x| std::cmp::Reverse(x.0));
    for (_, vieille) in l.iter().skip(GARDEES) {
        let _ = std::fs::remove_file(vieille);
    }
    l.truncate(GARDEES);
    l.into_iter()
        .filter_map(|(ms, fichier)| {
            let mots = lis(&fichier)?.tours.first()?.demande.clone();
            Some(Titre { ms, mots, fichier })
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::discussion::Bloc;
    use ms_agents::{Etat, Genre};

    #[test]
    fn a_conversation_comes_back_whole_and_a_damaged_one_hides_nothing() {
        let d = std::env::temp_dir().join(format!("ms-app-archives-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let mut t = Tour::neuf("Fais-moi un film", 3.0);
        t.blocs = vec![
            Bloc::Pas {
                id: "1".into(),
                nom: "Lit".into(),
                genre: Genre::Lire,
                etat: Etat::EnCours,
                sujet: String::new(),
                rendu: String::new(),
                avec: String::new(),
                de: 0.0,
                a: None,
                par: None,
            },
            Bloc::Permission {
                id: 1.into(),
                quoi: "q".into(),
                choix: vec![],
                dit: None,
            },
            Bloc::Texte("Voilà".into()),
        ];
        let a = Archive {
            ia: "X".into(),
            session: Some(("X".into(), "s".into())),
            tours: vec![t],
            ..Default::default()
        };
        let f = dossier(&d, "f").join("20.json");
        garde(&f, &a).unwrap();
        std::fs::write(dossier(&d, "f").join("30.json"), "{\"tours\": [").unwrap();
        std::fs::write(dossier(&d, "f").join("10.json"), "{}").unwrap();
        let l = liste(&d, "f");
        assert_eq!(l.len(), 1);
        assert_eq!((l[0].ms, l[0].mots.as_str()), (20, "Fais-moi un film"));
        assert_eq!(l[0].fichier, f);
        let a = lis(&f).unwrap();
        assert_eq!(a.session, Some(("X".into(), "s".into())));
        // The program was closed in the middle of the work: nothing keeps turning, nothing waits for an answer.
        let t = &a.tours[0];
        assert!(t.a.is_some());
        assert!(matches!(
            t.blocs[0],
            Bloc::Pas {
                etat: Etat::Rate,
                ..
            }
        ));
        assert!(matches!(&t.blocs[1], Bloc::Permission { dit: Some(_), .. }));
        std::fs::remove_dir_all(d).unwrap();
    }
}

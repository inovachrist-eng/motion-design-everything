//! What is done, from the first copied file to the last shortcut. The page and the silent mode both call it.

use crate::colis::{self, faute, Colis};
use crate::systeme::{self, Traces};
use crate::{mots, place};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Etape {
    Copie,
    Fermeture,
    Echange,
    Retrait,
}

/// The Motion Studio of this account, wherever it is: put by this installer, or unzipped by hand.
pub fn deja_la(traces: &Traces) -> Option<PathBuf> {
    // The program writes at each start where its engine is.
    let dernier = donnees(traces)
        .and_then(|d| std::fs::read_to_string(d.join("dernier-dossier.txt")).ok())
        .and_then(|m| Some(Path::new(m.trim()).parent()?.to_path_buf()));
    traces
        .dossier()
        .into_iter()
        .chain(dernier)
        .find(|d| place::version_de(d).is_some())
}
pub fn dossier_usuel(traces: &Traces) -> PathBuf {
    if let Some(d) = &traces.essai {
        return d.join("MotionStudio");
    }
    dirs::data_local_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join(r"Programs\MotionStudio")
}
/// The settings of the program. A trial has its own: it never sees the ones of the account.
pub fn donnees(traces: &Traces) -> Option<PathBuf> {
    if let Some(d) = &traces.essai {
        return Some(d.join("donnees"));
    }
    dirs::data_local_dir().map(|d| d.join("MotionStudio"))
}

/// The words for the person, when the ones of Windows would not help.
pub fn en_clair(e: &io::Error) -> String {
    match (e.kind(), e.raw_os_error()) {
        (_, Some(32)) => mots::OCCUPE.dit().into(),
        (io::ErrorKind::PermissionDenied, _) => mots::REFUSE.dit().into(),
        _ => e.to_string(),
    }
}

pub struct Demande<'a> {
    pub installeur: &'a Path,
    pub colis: &'a Colis,
    pub dossier: &'a Path,
    pub bureau: bool,
    pub traces: &'a Traces,
}
/// Installs, updates or repairs: the same path, for a folder that is empty or not.
/// Gives how many files of the person were set aside.
pub fn pose(d: &Demande, stop: &AtomicBool, dit: &dyn Fn(Etape, f32)) -> io::Result<usize> {
    let faut = d.colis.poids + d.colis.poids / 10;
    if systeme::place_libre(d.dossier).is_some_and(|l| l < faut) {
        return Err(faute(mots::PLEIN.avec(mots::poids(faut))));
    }
    let copie = place::prepare(d.dossier).and_then(|neuf| {
        d.colis
            .deballe(d.installeur, &neuf, stop, &|p| dit(Etape::Copie, p))?;
        d.colis.outil_seul(d.installeur, &neuf.join(place::OUTIL))?;
        place::complete(&neuf, &d.colis.version)
    });
    let mis = copie.and_then(|()| {
        // From here it takes seconds, and stopping in the middle would help nobody.
        if stop.load(Ordering::Relaxed) {
            return Err(faute(colis::ARRETE));
        }
        if !systeme::en_marche(d.dossier).is_empty() {
            dit(Etape::Fermeture, 0.0);
            systeme::ferme(d.dossier)?;
        }
        dit(Etape::Echange, 0.0);
        place::echange(d.dossier)
    });
    let gardes = mis.inspect_err(|_| place::abandonne(d.dossier))?;
    d.traces
        .inscris(d.dossier, &d.colis.version, d.colis.poids)?;
    d.traces.relie(d.dossier, d.bureau)?;
    dit(Etape::Echange, 1.0);
    Ok(gardes)
}

/// Puts in place the version that Motion Studio made ready in `.nouveau` (`ms_maj`), once it has left.
/// Run by the `Desinstaller.exe` of that new version, copied out of the folder, with `--appliquer`.
pub fn applique(d: &Path, traces: &Traces) -> io::Result<usize> {
    if ms_maj::offre::prete(d).is_none() {
        return Err(faute(mots::RIEN_A_APPLIQUER.dit()));
    }
    if !systeme::en_marche(d).is_empty() {
        systeme::ferme(d)?;
    }
    let gardes = place::echange_avec_secours(d).inspect_err(|_| place::abandonne(d))?;
    let version = place::version_de(d).unwrap_or_default();
    let poids = colis::fichiers_de(d)?
        .iter()
        .filter_map(|f| std::fs::metadata(d.join(f)).ok())
        .map(|m| m.len())
        .sum();
    traces.inscris(d, &version, poids)?;
    Ok(gardes)
}

/// Starts the program of `d` again, for the person: after an update they asked for.
pub fn relance(d: &Path) {
    // With its window: the person clicked in it a moment ago.
    let _ = std::process::Command::new(d.join(place::PROGRAMME))
        .arg("--open")
        .current_dir(d)
        .spawn();
}

/// Takes the program away. `tout`: the folder of its settings, when the person wants them gone too.
pub fn retire(
    dossier: &Path,
    traces: &Traces,
    tout: Option<&Path>,
    dit: &dyn Fn(Etape, f32),
) -> io::Result<usize> {
    if !place::installe_par_nous(dossier) {
        return place::retire(dossier, None, &|_| ());
    }
    if !systeme::en_marche(dossier).is_empty() {
        dit(Etape::Fermeture, 0.0);
        systeme::ferme(dossier)?;
    }
    // Windows lets no program erase its own file while it runs: it goes last, by another way.
    let moi = std::env::current_exe()?;
    let dedans = moi.starts_with(dossier);
    if dedans {
        std::env::set_current_dir(std::env::temp_dir())?;
    }
    let sauf = dedans.then_some(moi.as_path());
    let reste = place::retire(dossier, sauf, &|p| dit(Etape::Retrait, p))?;
    traces.oublie(dossier);
    if let Some(d) = tout {
        place::efface_donnees(d)?;
        if traces.essai.is_none() {
            systeme::efface_cles();
        }
    }
    if dedans {
        self_replace::self_delete_outside_path(dossier)?;
        let _ = std::fs::remove_dir(dossier);
    }
    Ok(reste)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trial_never_reaches_the_program_of_the_account() {
        let d = std::env::temp_dir().join("ms-colis-essai-a-part");
        let t = Traces::essai(&d);
        assert!(deja_la(&t).is_none());
        assert!(dossier_usuel(&t).starts_with(&d));
        assert!(donnees(&t).is_some_and(|p| p.starts_with(&d)));
    }

    /// A folder with version 0.7.5 put there, and a file of the person beside it.
    fn installe(nom: &str) -> std::path::PathBuf {
        let d =
            std::env::temp_dir().join(format!("ms-colis applique é {nom} {}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        version(
            &d,
            "0.7.5",
            &[(place::PROGRAMME, "ancien"), ("moteur/a.js", "a")],
        );
        place::echange(&d).unwrap();
        std::fs::write(d.join("note à moi.txt"), "précieux").unwrap();
        d
    }
    /// Makes `v` ready in `.nouveau`, as `ms_maj::prepare` does.
    fn version(d: &Path, v: &str, fichiers: &[(&str, &str)]) {
        let neuf = place::prepare(d).unwrap();
        for (n, m) in fichiers {
            let p = neuf.join(n);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, m).unwrap();
        }
        place::complete(&neuf, v).unwrap();
    }

    #[test]
    fn a_ready_version_is_put_in_place_and_written_in_the_list_of_windows() {
        let d = installe("prete");
        let t = Traces::essai(&d.join("traces"));
        version(
            &d,
            "0.7.6",
            &[(place::PROGRAMME, "neuf"), ("moteur/b.js", "b")],
        );
        assert_eq!(applique(&d, &t).unwrap(), 0);
        assert_eq!(place::version_de(&d).as_deref(), Some("0.7.6"));
        assert_eq!(
            std::fs::read_to_string(d.join(place::PROGRAMME)).unwrap(),
            "neuf"
        );
        assert!(!d.join("moteur/a.js").exists() && d.join("moteur/b.js").exists());
        assert_eq!(
            std::fs::read_to_string(d.join("note à moi.txt")).unwrap(),
            "précieux"
        );
        assert!(!d.join(place::NEUF).exists());
        assert!(d.join(place::VIEUX).is_dir() && d.join(place::ESSAI).is_file());
        assert_eq!(place::valide_demarrage(&d).unwrap(), 0);
        assert!(!d.join(place::VIEUX).exists() && !d.join(place::ESSAI).exists());
        assert!(t.dossier().is_some_and(|i| i == d));
        t.oublie(&d);
        assert!(t.dossier().is_none());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_missing_or_unfinished_new_version_leaves_the_one_that_runs() {
        let d = installe("abime");
        let t = Traces::essai(&d.join("traces"));
        assert!(applique(&d, &t).is_err());
        // Unfinished: files in `.nouveau`, but no list, as when a download stops in the middle.
        std::fs::create_dir_all(d.join(place::NEUF).join("moteur")).unwrap();
        std::fs::write(d.join(place::NEUF).join(place::PROGRAMME), "moitié").unwrap();
        assert!(applique(&d, &t).is_err());
        assert_eq!(place::version_de(&d).as_deref(), Some("0.7.5"));
        assert_eq!(
            std::fs::read_to_string(d.join(place::PROGRAMME)).unwrap(),
            "ancien"
        );
        assert_eq!(std::fs::read_to_string(d.join("moteur/a.js")).unwrap(), "a");
        assert!(!d.join(place::VIEUX).exists());
        assert!(
            t.dossier().is_none(),
            "nothing is written in the list of Windows"
        );
        let _ = std::fs::remove_dir_all(&d);
    }
}

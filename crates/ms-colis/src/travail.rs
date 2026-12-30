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
    let gardes = place::echange(d).inspect_err(|_| place::abandonne(d))?;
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
}

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! `MotionStudio-Installer.exe`, and the same program without its parcel: `Desinstaller.exe`.

#[cfg(not(windows))]
fn main() {
    eprintln!("Sous Linux, dézippe le paquet : il n'y a rien à installer.");
}

#[cfg(windows)]
fn main() {
    use ms_colis::{colis::Colis, mots, page, systeme, travail};
    use std::path::{Path, PathBuf};

    let a: Vec<String> = std::env::args().skip(1).collect();
    let dit = |m: &str| a.iter().any(|x| x == m);
    let apres = |m: &str| {
        let i = a.iter().position(|x| x == m)?;
        std::path::absolute(a.get(i + 1)?).ok()
    };
    mots::en_anglais(!systeme::francais());
    let installeur = std::env::current_exe().unwrap_or_default();
    let colis = Colis::dans(&installeur).ok().flatten();
    // Where nothing of the account is written: how a package is tried.
    let traces =
        apres("--traces").map_or_else(systeme::Traces::default, |d| systeme::Traces::essai(&d));
    // The removal tool stands in the folder it has to empty.
    let chez_moi = || {
        if colis.is_some() {
            return None;
        }
        installeur.parent().map(Path::to_path_buf)
    };
    let dossier = apres("--dossier").or_else(chez_moi);
    let retirer = dit("--desinstaller");

    // The program made the new version ready and asked for the exchange: it is closed, exchanged, started again.
    if dit("--appliquer") {
        let Some(d) = dossier else {
            std::process::exit(2);
        };
        let fait = travail::applique(&d, &traces);
        if dit("--relancer") {
            travail::relance(&d);
        }
        if let Err(e) = fait {
            systeme::previens(&travail::en_clair(&e));
            std::process::exit(1);
        }
        // This copy was made in the temporary folder for this one exchange.
        if colis.is_none() && !installeur.starts_with(&d) {
            let _ = self_replace::self_delete();
        }
        return;
    }

    if !dit("--silencieux") {
        let o = page::Ouverture {
            installeur,
            colis,
            traces,
            dossier,
            retirer,
            essai: None,
            clair: None,
            anime: false,
        };
        if page::ouvre(o).is_err() {
            systeme::previens(mots::SANS_FENETRE.dit());
            std::process::exit(1);
        }
        return;
    }
    let dossier: PathBuf = dossier
        .or_else(|| travail::deja_la(&traces))
        .unwrap_or_else(|| travail::dossier_usuel(&traces));
    let fait = match (&colis, retirer) {
        (_, true) => travail::retire(&dossier, &traces, None, &|_, _| ()),
        (Some(colis), false) => travail::pose(
            &travail::Demande {
                installeur: &installeur,
                colis,
                dossier: &dossier,
                bureau: dit("--bureau"),
                traces: &traces,
            },
            &Default::default(),
            &|_, _| (),
        ),
        (None, false) => Err(std::io::Error::other(mots::SANS_COLIS.dit())),
    };
    if let Err(e) = fait {
        eprintln!("{}", travail::en_clair(&e));
        std::process::exit(1);
    }
}

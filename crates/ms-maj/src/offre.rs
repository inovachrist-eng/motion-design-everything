//! From "is there a newer version?" to "it is ready": what the window calls, on a thread of its own.

use crate::cle::{self, Refus};
use crate::github::{self, Paquet, Release};
use crate::manifeste::{plateforme, Manifeste};
use crate::place;
use crate::plan;
use crate::version::plus_recente;
use ed25519_dalek::VerifyingKey;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

/// The program that knows how to exchange the folders while Motion Studio is closed (Windows).
pub const AIDE: &str = "Desinstaller.exe";

#[derive(Debug, Clone)]
pub enum Offre {
    AJour,
    Nouvelle(Nouvelle),
}

#[derive(Debug, Clone)]
pub struct Nouvelle {
    pub version: String,
    pub notes: String,
    pub page: String,
    pub maniere: Maniere,
    /// When fetched from an independent HTTPS mirror, restricts pack downloads to that host.
    pub source_miroir: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Maniere {
    /// Installed from here: only the files that changed.
    Fichiers {
        manifeste: Box<Manifeste>,
        lien_paquet: String,
        /// Bytes to download.
        octets: u64,
        /// Files to fetch, among all.
        changes: usize,
    },
    /// Only its page can be shown, and why.
    Page(Pourquoi),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pourquoi {
    /// A program built at home, or a trial: it is not replaced.
    Developpement,
    /// The release has no list for this system (a release older than this program, or not signed).
    SansListe,
    /// The program carries no key yet.
    SansCle,
    /// Signed by another key, or changed after signing: never installed. To be said loudly.
    SignatureFausse,
    /// The list does not fit: other system, other version, or a line refused.
    ListeRefusee,
    /// The folder of the program cannot be written by this account.
    DossierFerme,
    /// The program said nothing about where it is installed.
    SansDossier,
}

/// What is decided once the list is in hand. Apart from the network, for the tests.
pub fn examine(
    r: &Release,
    ici: &str,
    dossier: Option<&Path>,
    cle: Option<&VerifyingKey>,
    liste: Option<(&[u8], Option<&str>)>,
) -> Maniere {
    let Some(dossier) = dossier else {
        return Maniere::Page(Pourquoi::SansDossier);
    };
    if crate::version::lis(ici).is_none() {
        return Maniere::Page(Pourquoi::Developpement);
    }
    let Some((octets, signature)) = liste else {
        return Maniere::Page(Pourquoi::SansListe);
    };
    match cle::verifie(cle, octets, signature) {
        Ok(()) => {}
        Err(Refus::SansCle) => return Maniere::Page(Pourquoi::SansCle),
        Err(Refus::SansSignature) => return Maniere::Page(Pourquoi::SansListe),
        Err(Refus::Illisible | Refus::Fausse) => return Maniere::Page(Pourquoi::SignatureFausse),
    }
    let Ok(m) = Manifeste::lis(octets) else {
        return Maniere::Page(Pourquoi::ListeRefusee);
    };
    // A list signed for an older version, or for the other system, is refused: nobody goes back by this way.
    let aide = !cfg!(windows) || m.fichier(AIDE).is_some();
    let lien = r.joint(&m.paquet).map(|j| j.lien.clone());
    let (true, true, Some(lien)) = (
        m.version == r.version && m.plateforme == plateforme(),
        aide,
        lien,
    ) else {
        return Maniere::Page(Pourquoi::ListeRefusee);
    };
    if plus_recente(&m.version, ici) != Some(true) {
        return Maniere::Page(Pourquoi::ListeRefusee);
    }
    if !ecrivable(dossier) {
        return Maniere::Page(Pourquoi::DossierFerme);
    }
    let p = plan::plan(&m, dossier);
    Maniere::Fichiers {
        octets: p.octets(&m),
        changes: p.prendre.len(),
        lien_paquet: lien,
        manifeste: Box::new(m),
    }
}

fn ecrivable(d: &Path) -> bool {
    let essai = d.join(".essai-ecriture");
    let ok = std::fs::write(&essai, b"").is_ok();
    let _ = std::fs::remove_file(essai);
    ok
}

/// Asks an independent HTTPS mirror (if configured) or GitHub for the selected channel.
pub fn cherche_avec_source(
    ici: &str,
    dossier: Option<&Path>,
    canal: crate::reglage::Canal,
    source_url: Option<&str>,
) -> Result<Offre, String> {
    let agent = github::agent();
    let miroir = source_url
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.trim_end_matches('/').to_owned());
    let (r, liste) = if let Some(base) = miroir.as_deref() {
        let (r, octets, signature) = github::derniere_de_miroir(&agent, base, plateforme())?;
        if plus_recente(&r.version, ici) == Some(false) {
            return Ok(Offre::AJour);
        }
        (r, Some((octets, signature)))
    } else {
        let r = github::derniere_pour_canal(&agent, canal)?;
        if plus_recente(&r.version, ici) == Some(false) {
            return Ok(Offre::AJour);
        }
        let nom = format!("MotionStudio-{}.json", plateforme());
        let liste = match (r.joint(&nom), r.joint(&format!("{nom}.sig"))) {
            (Some(l), s) => {
                let octets = github::petit(&agent, &l.lien)?;
                let signature = match s {
                    Some(s) => {
                        Some(String::from_utf8_lossy(&github::petit(&agent, &s.lien)?).into_owned())
                    }
                    None => None,
                };
                Some((octets, signature))
            }
            (None, _) => None,
        };
        (r, liste)
    };
    let cle = cle::publique();
    let liste = liste.as_ref().map(|(o, s)| (o.as_slice(), s.as_deref()));
    let maniere = examine(&r, ici, dossier, cle.as_ref(), liste);
    Ok(Offre::Nouvelle(Nouvelle {
        version: r.version,
        notes: r.notes,
        page: r.page,
        maniere,
        source_miroir: miroir,
    }))
}

/// Asks GitHub for the selected channel (`Stable` or `Beta`).
pub fn cherche_pour_canal(
    ici: &str,
    dossier: Option<&Path>,
    canal: crate::reglage::Canal,
) -> Result<Offre, String> {
    cherche_avec_source(ici, dossier, canal, None)
}

/// Asks GitHub on the stable channel. `ici`: the version that runs; `dossier`: the folder of the program.
pub fn cherche(ici: &str, dossier: Option<&Path>) -> Result<Offre, String> {
    cherche_pour_canal(ici, dossier, crate::reglage::Canal::Stable)
}

/// Fetches what changed and makes the new version ready in `.nouveau`. Nothing that runs is touched.
pub fn telecharge(
    n: &Nouvelle,
    dossier: &Path,
    stop: &AtomicBool,
    dit: &dyn Fn(u64, u64),
) -> Result<PathBuf, String> {
    let Maniere::Fichiers {
        manifeste,
        lien_paquet,
        ..
    } = &n.maniere
    else {
        return Err("cette version ne s'installe pas d'ici".into());
    };
    // The folder may have changed since the list was read.
    let p = plan::plan(manifeste, dossier);
    let mut source = Paquet {
        agent: github::agent(),
        lien: lien_paquet.clone(),
        base_autorisee: n.source_miroir.clone(),
    };
    crate::prepare::prepare(manifeste, &p, dossier, &mut source, stop, dit)
        .map_err(|e| e.to_string())
}

/// True when a version waits in `.nouveau`, made whole by this program.
pub fn prete(dossier: &Path) -> Option<String> {
    let neuf = dossier.join(place::NEUF);
    neuf.join(place::LISTE).is_file().then(|| {
        std::fs::read_to_string(neuf.join("version.txt"))
            .unwrap_or_default()
            .trim()
            .to_owned()
    })
}

/// Verifies every staged file in `.nouveau` against the signed manifest (SHA-256 + marker)
/// before any folder swap on restart.
pub fn verifie_prete(dossier: &Path, manifeste: &Manifeste) -> Result<(), String> {
    crate::resilient::verify_staged_integrity(&dossier.join(place::NEUF), manifeste)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTE: &[u8] = include_bytes!("../tests/essai/MotionStudio-linux-x64.json");
    const SIGNE: &str = include_str!("../tests/essai/MotionStudio-linux-x64.json.sig");

    fn release() -> Release {
        github::lis_release(include_str!("../tests/essai/release.json")).unwrap()
    }
    fn cle() -> VerifyingKey {
        cle::depuis(include_str!("../tests/essai/cle-publique.txt")).unwrap()
    }
    fn pourquoi(m: Maniere) -> Option<Pourquoi> {
        match m {
            Maniere::Page(p) => Some(p),
            Maniere::Fichiers { .. } => None,
        }
    }

    #[cfg(not(windows))]
    #[test]
    fn a_signed_list_of_a_newer_version_is_installed_from_here() {
        let d = std::env::temp_dir().join(format!("ms-maj-offre-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let m = examine(
            &release(),
            "0.7.4",
            Some(&d),
            Some(&cle()),
            Some((LISTE, Some(SIGNE))),
        );
        let Maniere::Fichiers {
            changes,
            lien_paquet,
            ..
        } = m
        else {
            panic!("{m:?}")
        };
        assert!(changes > 0);
        assert!(lien_paquet.ends_with("/v0.8.0/MotionStudio-linux-x64.pack"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn anything_unsure_shows_the_page_and_installs_nothing() {
        let d = std::env::temp_dir();
        let (r, c) = (release(), cle());
        let p = |ici: &str, dossier: Option<&Path>, cle: Option<&VerifyingKey>, liste| {
            pourquoi(examine(&r, ici, dossier, cle, liste))
        };
        let bonne = Some((LISTE, Some(SIGNE)));
        assert_eq!(
            p("0.7.4", None, Some(&c), bonne),
            Some(Pourquoi::SansDossier)
        );
        assert_eq!(
            p("essai-12", Some(&d), Some(&c), bonne),
            Some(Pourquoi::Developpement)
        );
        assert_eq!(
            p("0.7.4", Some(&d), Some(&c), None),
            Some(Pourquoi::SansListe)
        );
        assert_eq!(
            p("0.7.4", Some(&d), Some(&c), Some((LISTE, None))),
            Some(Pourquoi::SansListe)
        );
        assert_eq!(p("0.7.4", Some(&d), None, bonne), Some(Pourquoi::SansCle));
        let mut change = LISTE.to_vec();
        let i = change.iter().position(|b| *b == b'7').unwrap();
        change[i] = b'8';
        assert_eq!(
            p("0.7.4", Some(&d), Some(&c), Some((&change, Some(SIGNE)))),
            Some(Pourquoi::SignatureFausse)
        );
        // The same signed list, offered again once the program is newer: never installed backwards.
        assert_eq!(
            p("0.9.0", Some(&d), Some(&c), bonne),
            Some(Pourquoi::ListeRefusee)
        );
        // The release announces another version than the one signed.
        let mut autre = r.clone();
        autre.version = "0.8.1".into();
        assert_eq!(
            pourquoi(examine(&autre, "0.7.4", Some(&d), Some(&c), bonne)),
            Some(Pourquoi::ListeRefusee)
        );
    }
}

//! Fetches the program of a brand where the brand itself publishes it, for the person who has it not.
//!
//! The package is the one its main package names, its fingerprint is checked before anything is unpacked, and
//! nothing outside the folder of Motion Studio is touched.

use base64::Engine;
use ms_core::{dis, langue::l};
use serde_json::Value;
use sha2::{Digest, Sha512};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

const REGISTRE: &str = "https://registry.npmjs.org";
static DOSSIER: OnceLock<PathBuf> = OnceLock::new();

/// Where the programs go. Said once, when the window opens.
pub fn range_dans(dossier: PathBuf) {
    let _ = DOSSIER.set(dossier);
}

#[derive(Debug, PartialEq)]
pub struct Paquet {
    /// The package that says which version is the good one.
    pub principal: &'static str,
    /// The one that holds the program of Windows.
    pub windows: &'static str,
}

fn plus_gros(dossier: &Path, profond: u8) -> Option<(u64, PathBuf)> {
    fs::read_dir(dossier)
        .ok()?
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if p.is_dir() {
                return profond.checked_sub(1).and_then(|n| plus_gros(&p, n));
            }
            (p.extension()? == "exe").then_some((e.metadata().ok()?.len(), p))
        })
        .max()
}
/// The program, when it was fetched before.
pub fn deja(nom: &str) -> Option<PathBuf> {
    Some(plus_gros(&DOSSIER.get()?.join(nom), 3)?.1)
}

fn fiche(base: &str, paquet: &str, version: &str) -> Result<Value, String> {
    let adresse = format!("{base}/{}/{version}", paquet.replace('/', "%2f"));
    let dit = ureq::get(&adresse)
        .call()
        .and_then(|mut r| r.body_mut().read_to_string())
        .map_err(|e| {
            dis!(
                "Je n'arrive pas à joindre le site de la marque : {e}",
                "The site of the brand cannot be reached: {e}"
            )
        })?;
    serde_json::from_str(&dit).map_err(|_| {
        l(
            "Le site de la marque a mal répondu.",
            "The site of the brand gave a bad answer.",
        )
        .into()
    })
}

pub fn pose(
    nom: &str,
    paquet: &Paquet,
    stop: &AtomicBool,
    avance: &dyn Fn(u64, u64),
) -> Result<PathBuf, String> {
    let dossier = DOSSIER.get().ok_or(l(
        "Le dossier des programmes n'est pas choisi.",
        "The folder of the programs is not chosen.",
    ))?;
    pose_de(REGISTRE, nom, paquet, dossier, stop, avance)
}

fn pose_de(
    base: &str,
    nom: &str,
    paquet: &Paquet,
    dossier: &Path,
    stop: &AtomicBool,
    avance: &dyn Fn(u64, u64),
) -> Result<PathBuf, String> {
    let garde = |e: std::io::Error| {
        dis!(
            "Je n'arrive pas à ranger le programme : {e}",
            "The program cannot be put in its place: {e}"
        )
    };
    let principal = fiche(base, paquet.principal, "latest")?;
    // The newest package of Windows can be older than the one the brand stands behind.
    let version = principal["optionalDependencies"][paquet.windows]
        .as_str()
        .ok_or(l(
            "La marque ne publie plus ce programme pour Windows.",
            "The brand no longer publishes this program for Windows.",
        ))?;
    let f = fiche(base, paquet.windows, version)?;
    let (Some(lien), Some(empreinte)) = (
        f["dist"]["tarball"].as_str(),
        f["dist"]["integrity"]
            .as_str()
            .and_then(|i| i.strip_prefix("sha512-")),
    ) else {
        return Err(l(
            "La marque ne donne pas d'empreinte pour ce programme : je ne l'installe pas.",
            "The brand gives no fingerprint for this program: it is not installed.",
        )
        .into());
    };
    if !lien.starts_with(base) {
        return Err(l(
            "Le programme vient d'une autre adresse que prévu : je ne l'installe pas.",
            "The program comes from another address than expected: it is not installed.",
        )
        .into());
    }

    let travail = dossier.join(format!(".{nom}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&travail);
    fs::create_dir_all(&travail).map_err(garde)?;
    let fini = (|| {
        let archive = travail.join("paquet.tgz");
        let r = ureq::get(lien).call().map_err(|e| {
            dis!(
                "Le téléchargement n'a pas commencé : {e}",
                "The download did not start: {e}"
            )
        })?;
        let total = r.body().content_length().unwrap_or(0);
        let (mut de, mut vers) = (
            r.into_body().into_reader(),
            fs::File::create(&archive).map_err(garde)?,
        );
        let (mut somme, mut lu, mut b) = (Sha512::new(), 0u64, vec![0u8; 1 << 16]);
        loop {
            if stop.load(Ordering::Relaxed) {
                return Err(String::new());
            }
            let n = de.read(&mut b).map_err(|e| {
                dis!(
                    "Le téléchargement s'est coupé : {e}",
                    "The download was cut off: {e}"
                )
            })?;
            if n == 0 {
                break;
            }
            somme.update(&b[..n]);
            vers.write_all(&b[..n]).map_err(garde)?;
            lu += n as u64;
            avance(lu, total);
        }
        drop(vers);
        if base64::engine::general_purpose::STANDARD.encode(somme.finalize()) != empreinte {
            return Err(l(
                "Le programme reçu n'est pas celui que la marque a publié : je l'ai effacé.",
                "The program received is not the one the brand published: it was erased.",
            )
            .into());
        }
        let contenu = travail.join("contenu");
        tar::Archive::new(flate2::read::GzDecoder::new(
            fs::File::open(&archive).map_err(garde)?,
        ))
        .unpack(&contenu)
        .map_err(garde)?;
        if plus_gros(&contenu, 3).is_none() {
            return Err(l(
                "Il n'y a pas de programme dans ce paquet.",
                "There is no program in this package.",
            )
            .into());
        }
        let place = dossier.join(nom);
        if place.exists() {
            fs::remove_dir_all(&place).map_err(garde)?;
        }
        fs::rename(&contenu, &place).map_err(garde)?;
        plus_gros(&place, 3)
            .map(|p| p.1)
            .ok_or_else(|| l("Le programme a disparu.", "The program has disappeared.").to_owned())
    })();
    let _ = fs::remove_dir_all(&travail);
    fini
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::io::{BufRead, BufReader};

    /// A registry that holds one package; `faux` announces the fingerprint of something else.
    fn registre(faux: bool) -> String {
        let mut t = tar::Builder::new(flate2::write::GzEncoder::new(vec![], Default::default()));
        for (nom, mots) in [
            ("package/bin/essai.exe", &b"programme"[..]),
            ("package/petit.exe", b"x"),
        ] {
            let mut h = tar::Header::new_gnu();
            h.set_size(mots.len() as u64);
            h.set_mode(0o644);
            h.set_cksum();
            t.append_data(&mut h, nom, mots).unwrap();
        }
        let paquet = t.into_inner().unwrap().finish().unwrap();
        let somme = base64::engine::general_purpose::STANDARD.encode(Sha512::digest(if faux {
            &b"autre"[..]
        } else {
            &paquet
        }));
        let porte = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", porte.local_addr().unwrap());
        let chez = base.clone();
        std::thread::spawn(move || {
            for s in porte.incoming() {
                let mut s = s.unwrap();
                let mut l = BufReader::new(s.try_clone().unwrap())
                    .lines()
                    .map_while(Result::ok);
                let demande = l.next().unwrap_or_default();
                l.find(String::is_empty);
                let corps = if demande.contains("/principal/latest") {
                    json!({"optionalDependencies": {"@a/win": "2.0.0"}})
                        .to_string()
                        .into_bytes()
                } else if demande.contains("/@a%2fwin/2.0.0") {
                    json!({"dist": {"tarball": format!("{chez}/p.tgz"), "integrity": format!("sha512-{somme}")}}).to_string().into_bytes()
                } else {
                    paquet.clone()
                };
                let tete = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    corps.len()
                );
                let _ = s
                    .write_all(tete.as_bytes())
                    .and_then(|_| s.write_all(&corps));
            }
        });
        base
    }

    #[test]
    fn a_program_is_kept_only_with_its_own_fingerprint() {
        let d = std::env::temp_dir().join(format!("ms-pose-{}", std::process::id()));
        let paquet = Paquet {
            principal: "principal",
            windows: "@a/win",
        };
        let stop = AtomicBool::new(false);
        let vu = std::cell::Cell::new((0, 0));
        let va = |faux, stop: &AtomicBool| {
            pose_de(&registre(faux), "essai", &paquet, &d, stop, &|a, b| {
                vu.set((a, b))
            })
        };

        assert!(va(true, &stop).unwrap_err().contains("n'est pas celui"));
        assert_eq!(fs::read_dir(&d).unwrap().count(), 0);

        let p = va(false, &stop).unwrap();
        assert!(p.ends_with("bin/essai.exe"));
        assert_eq!(fs::read(&p).unwrap(), b"programme");
        assert!(vu.get().0 > 0 && vu.get().0 == vu.get().1);

        // Stopped on the way: the one that was there stays.
        stop.store(true, Ordering::Relaxed);
        assert_eq!(va(false, &stop), Err(String::new()));
        assert!(p.is_file());
        assert_eq!(fs::read_dir(&d).unwrap().count(), 1);
        fs::remove_dir_all(d).unwrap();
    }
}

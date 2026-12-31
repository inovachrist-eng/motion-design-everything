//! The list of the files of one version for one system, and the pack that carries them.
//!
//! The pack is the files one after the other, each compressed apart (zstd): a file is read from its place in
//! the pack, alone. The list says, for each file, its path, its size, its SHA-256, and where it is in the pack.

use crate::place::{self, fichiers_de};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub const FORMAT: u32 = 1;
/// Written by the program when it is installed, never fetched.
pub const ECRITS_ICI: [&str; 2] = ["version.txt", place::LISTE];

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Manifeste {
    pub format: u32,
    /// Empty until the release writes it, just before it signs.
    pub version: String,
    /// `windows-x64` or `linux-x64`.
    pub plateforme: String,
    /// The name of the pack among the files of the release.
    pub paquet: String,
    pub taille_paquet: u64,
    pub fichiers: Vec<Fichier>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Fichier {
    /// From the folder of the program, with `/`.
    pub chemin: String,
    pub taille: u64,
    pub sha256: String,
    /// A program to start: Linux must know it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lance: bool,
    /// Where it starts in the pack, and how many bytes it takes there.
    pub debut: u64,
    pub serre: u64,
}

/// The system this program was built for, as the releases name it.
pub fn plateforme() -> &'static str {
    if cfg!(windows) {
        "windows-x64"
    } else {
        "linux-x64"
    }
}

/// A path that stays inside the folder of the program, whatever system reads it.
pub fn chemin_sur(c: &str) -> bool {
    !c.is_empty()
        && !c.contains(['\\', ':', '\0'])
        && c.split('/').all(|p| {
            !p.is_empty() && p != "." && p != ".." && !p.ends_with([' ', '.']) && !reserve(p)
        })
}

/// A name Windows keeps for a device, with or without an extension, in any case: `CON`, `nul.txt`, `COM1`…
/// Such a file can be neither written nor moved there, and the exchange of folders would stop in the middle.
pub fn reserve(nom: &str) -> bool {
    let base = nom.split('.').next().unwrap_or_default().trim_end();
    let base = base.to_ascii_uppercase();
    matches!(
        base.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || (base.len() == 4
        && (base.starts_with("COM") || base.starts_with("LPT"))
        && matches!(base.as_bytes()[3], b'1'..=b'9'))
        || ["COM", "LPT"].iter().any(|d| {
            base.strip_prefix(d)
                .is_some_and(|n| matches!(n, "\u{b9}" | "\u{b2}" | "\u{b3}"))
        })
}

impl Manifeste {
    /// Reads a list and refuses it when one line could lead out of the folder or out of the pack.
    pub fn lis(octets: &[u8]) -> Result<Self, String> {
        let m: Self =
            serde_json::from_slice(octets).map_err(|e| format!("liste illisible : {e}"))?;
        m.valide()?;
        Ok(m)
    }

    fn valide(&self) -> Result<(), String> {
        if self.format != FORMAT {
            return Err(format!("liste au format {}, inconnu ici", self.format));
        }
        if crate::version::lis(&self.version).is_none() {
            return Err(format!("version « {} » illisible", self.version));
        }
        if !chemin_sur(&self.paquet) || self.paquet.contains('/') {
            return Err(format!("nom de paquet refusé : {}", self.paquet));
        }
        let mut vus = HashSet::new();
        for f in &self.fichiers {
            let haut = f.chemin.split('/').next().unwrap_or_default();
            let a_part = [place::NEUF, place::VIEUX, place::GARDES].contains(&haut)
                || ECRITS_ICI.contains(&f.chemin.as_str());
            if !chemin_sur(&f.chemin) || a_part {
                return Err(format!("chemin refusé : {}", f.chemin));
            }
            // Windows does not tell `A.txt` from `a.txt`.
            if !vus.insert(f.chemin.to_lowercase()) {
                return Err(format!("chemin en double : {}", f.chemin));
            }
            let hex = f.sha256.len() == 64 && f.sha256.bytes().all(|b| b.is_ascii_hexdigit());
            let dedans = f
                .debut
                .checked_add(f.serre)
                .is_some_and(|fin| fin <= self.taille_paquet);
            if !hex || !dedans || f.serre == 0 {
                return Err(format!("ligne refusée : {}", f.chemin));
            }
        }
        // One part of the pack belongs to one file.
        let mut parts: Vec<(u64, u64)> = self.fichiers.iter().map(|f| (f.debut, f.serre)).collect();
        parts.sort_unstable();
        if parts.windows(2).any(|p| p[0].0 + p[0].1 > p[1].0) {
            return Err("deux fichiers se partagent le paquet".into());
        }
        Ok(())
    }

    pub fn fichier(&self, chemin: &str) -> Option<&Fichier> {
        self.fichiers.iter().find(|f| f.chemin == chemin)
    }
}

/// Writes what goes through, and sums it.
pub(crate) struct Somme<W> {
    pub dessous: W,
    pub n: u64,
    pub somme: Sha256,
}
impl<W> Somme<W> {
    pub fn new(dessous: W) -> Self {
        Self {
            dessous,
            n: 0,
            somme: Sha256::new(),
        }
    }
    pub fn hex(self) -> String {
        hex::encode(self.somme.finalize())
    }
}
impl<W: Write> Write for Somme<W> {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        let n = self.dessous.write(b)?;
        self.somme.update(&b[..n]);
        self.n += n as u64;
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.dessous.flush()
    }
}

#[cfg(unix)]
fn lance(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p).is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
}
#[cfg(not(unix))]
fn lance(_: &Path) -> bool {
    false
}

/// Makes the list and the pack of the folder `dossier`, for the release. `en_plus`: files put in the folder at
/// install that the package folder does not hold, by their path in the folder (`Desinstaller.exe`).
pub fn fabrique(
    dossier: &Path,
    plateforme: &str,
    en_plus: &[(String, PathBuf)],
    niveau: i32,
    paquet: &Path,
) -> io::Result<Manifeste> {
    let nom = paquet
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| place::faute("nom de paquet illisible"))?
        .to_owned();
    let mut tous: Vec<(String, PathBuf)> = fichiers_de(dossier)?
        .into_iter()
        .filter(|c| !ECRITS_ICI.contains(&c.as_str()))
        .map(|c| (c.clone(), dossier.join(c)))
        .collect();
    tous.extend(en_plus.iter().cloned());
    tous.sort();
    let mut sortie = Somme::new(io::BufWriter::new(File::create(paquet)?));
    let mut fichiers = Vec::with_capacity(tous.len());
    let fils = std::thread::available_parallelism().map_or(1, |n| n.get() as u32);
    for (chemin, source) in tous {
        let debut = sortie.n;
        let mut lu = Somme::new(io::sink());
        let mut z = zstd::Encoder::new(&mut sortie, niveau)?;
        z.multithread(fils)?;
        // What reads it must not need more than this memory: 64 MB, as for the installer.
        z.window_log(26)?;
        z.long_distance_matching(true)?;
        let mut entree = File::open(&source)?;
        io::copy(&mut entree, &mut TeeWrite(&mut z, &mut lu))?;
        z.finish()?;
        fichiers.push(Fichier {
            chemin,
            taille: lu.n,
            lance: lance(&source),
            sha256: lu.hex(),
            debut,
            serre: sortie.n - debut,
        });
    }
    sortie.flush()?;
    let m = Manifeste {
        format: FORMAT,
        version: String::new(),
        plateforme: plateforme.to_owned(),
        paquet: nom,
        taille_paquet: sortie.n,
        fichiers,
    };
    Ok(m)
}

/// Writes in both.
struct TeeWrite<'a, A, B>(&'a mut A, &'a mut B);
impl<A: Write, B: Write> Write for TeeWrite<'_, A, B> {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        let n = self.0.write(b)?;
        self.1.write_all(&b[..n])?;
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()?;
        self.1.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ligne(chemin: &str) -> Fichier {
        Fichier {
            chemin: chemin.into(),
            taille: 1,
            sha256: "a".repeat(64),
            lance: false,
            debut: 0,
            serre: 1,
        }
    }
    fn liste(fichiers: Vec<Fichier>) -> Manifeste {
        Manifeste {
            format: FORMAT,
            version: "0.8.0".into(),
            plateforme: "linux-x64".into(),
            paquet: "MotionStudio-linux-x64.pack".into(),
            taille_paquet: 10,
            fichiers,
        }
    }
    fn lis(m: &Manifeste) -> Result<Manifeste, String> {
        Manifeste::lis(&serde_json::to_vec(m).unwrap())
    }

    #[test]
    fn no_line_leads_out_of_the_folder() {
        let (a, mut b) = (ligne("moteur/a.js"), ligne("MotionStudio"));
        b.debut = 1;
        assert!(lis(&liste(vec![a, b])).is_ok());
        for mal in [
            "../dehors",
            "/etc/passwd",
            "C:/Windows/x",
            "moteur\\..\\..\\x",
            "moteur//a",
            "moteur/./a",
            "",
            "version.txt",
            "installation.txt",
            ".nouveau/MotionStudio",
            "fichiers-gardes/film.json",
            "moteur/a.js. ",
            "CON",
            "moteur/nul",
            "moteur/NUL.txt",
            "aux.tar.gz",
            "Com1",
            "lpt9.log",
            "moteur/prn /a",
            "COM\u{b9}",
        ] {
            assert!(lis(&liste(vec![ligne(mal)])).is_err(), "{mal:?}");
        }
        let (a, mut b) = (ligne("A.txt"), ligne("a.txt"));
        b.debut = 1;
        assert!(lis(&liste(vec![a, b])).is_err());
    }

    #[test]
    fn names_close_to_a_reserved_one_stay_allowed() {
        for bon in [
            "console",
            "nullable.js",
            "com10",
            "lpt0",
            "auxiliaire/a",
            "COM",
            "con-fig.json",
        ] {
            assert!(chemin_sur(bon), "{bon:?}");
        }
        for mal in ["con", "CON.json", "Nul", "com3.dll", "LPT1", "conout$"] {
            assert!(reserve(mal), "{mal:?}");
        }
    }

    #[test]
    fn no_line_leads_out_of_the_pack() {
        let mut f = ligne("a");
        f.debut = 9;
        f.serre = 2;
        assert!(lis(&liste(vec![f.clone()])).is_err());
        f.debut = u64::MAX;
        assert!(lis(&liste(vec![f])).is_err());
        let (mut a, mut b) = (ligne("a"), ligne("b"));
        (a.serre, b.debut) = (3, 2);
        assert!(
            lis(&liste(vec![a, b])).is_err(),
            "two files in the same bytes"
        );
        let mut m = liste(vec![]);
        m.version = String::new();
        assert!(
            lis(&m).is_err(),
            "a list without its version is not one to install"
        );
        m.version = "0.8.0".into();
        m.format = 2;
        assert!(lis(&m).is_err());
    }
}

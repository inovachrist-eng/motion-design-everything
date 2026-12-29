//! The parcel: the whole program, packed at the end of the installer itself.
//!
//! `installer.exe | tar in zstd | version (32) | unpacked size (8) | files (8) | packed size (8) | SHA-256 (32) | mark (8)`
//! The version stands outside what is summed: a release writes it on a parcel that has already been tried.

use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

const MARQUE: &[u8; 8] = b"MDEcolis";
const PIED: usize = 96;
const VERSION: usize = 32;

#[derive(Clone, Debug, PartialEq)]
pub struct Colis {
    pub version: String,
    /// Bytes once unpacked.
    pub poids: u64,
    pub fichiers: u64,
    debut: u64,
    serre: u64,
    somme: [u8; 32],
}

pub(crate) fn faute(m: impl Into<String>) -> io::Error {
    io::Error::other(m.into())
}

/// Counts and sums what goes through.
struct Compte<F> {
    dessous: F,
    n: u64,
    somme: Sha256,
}
impl<F> Compte<F> {
    fn new(dessous: F) -> Self {
        Self {
            dessous,
            n: 0,
            somme: Sha256::new(),
        }
    }
}
impl<W: Write> Write for Compte<W> {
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
struct Suivi<'a, R> {
    c: Compte<R>,
    total: u64,
    dit: &'a dyn Fn(f32),
    stop: &'a AtomicBool,
}
impl<R: Read> Read for Suivi<'_, R> {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        if self.stop.load(Ordering::Relaxed) {
            return Err(faute(ARRETE));
        }
        let n = self.c.dessous.read(b)?;
        self.c.somme.update(&b[..n]);
        self.c.n += n as u64;
        (self.dit)(self.c.n as f32 / self.total.max(1) as f32);
        Ok(n)
    }
}
/// The person changed their mind.
pub const ARRETE: &str = "arrêté";

impl Colis {
    /// The parcel this file carries, if it carries one.
    pub fn dans(exe: &Path) -> io::Result<Option<Self>> {
        let mut f = File::open(exe)?;
        let long = f.metadata()?.len();
        // A signature may have been added after the parcel: the mark is looked for in the last bytes.
        let fin = long.min(65_536);
        f.seek(SeekFrom::Start(long - fin))?;
        let mut b = Vec::with_capacity(fin as usize);
        f.read_to_end(&mut b)?;
        let Some(m) = b.windows(8).rposition(|w| w == MARQUE) else {
            return Ok(None);
        };
        let Some(pied) = (m + 8).checked_sub(PIED).map(|d| &b[d..m + 8]) else {
            return Ok(None);
        };
        let nombre = |a: usize| u64::from_le_bytes(pied[a..a + 8].try_into().unwrap_or_default());
        let serre = nombre(48);
        let ici = long - fin + (m + 8 - PIED) as u64;
        let Some(debut) = ici.checked_sub(serre).filter(|_| serre > 0) else {
            return Ok(None);
        };
        let version = String::from_utf8_lossy(&pied[..VERSION]);
        Ok(Some(Self {
            version: version.trim_end_matches('\0').trim().to_owned(),
            poids: nombre(32),
            fichiers: nombre(40),
            debut,
            serre,
            somme: pied[56..88].try_into().unwrap_or_default(),
        }))
    }

    /// The installer without its parcel: enough to repair nothing, and to take the program away.
    pub fn outil_seul(&self, exe: &Path, vers: &Path) -> io::Result<()> {
        let mut f = File::open(exe)?.take(self.debut);
        io::copy(&mut f, &mut File::create(vers)?)?;
        Ok(())
    }

    /// Unpacks in `vers`, and refuses the whole when one byte is not the one that was packed.
    pub fn deballe(
        &self,
        exe: &Path,
        vers: &Path,
        stop: &AtomicBool,
        dit: &dyn Fn(f32),
    ) -> io::Result<()> {
        let mut f = File::open(exe)?;
        f.seek(SeekFrom::Start(self.debut))?;
        let mut suivi = Suivi {
            c: Compte::new(f.take(self.serre)),
            total: self.serre,
            dit,
            stop,
        };
        let sorti = (|| {
            let mut a = tar::Archive::new(zstd::Decoder::new(&mut suivi)?);
            a.set_preserve_mtime(false);
            for e in a.entries()? {
                let mut e = e?;
                if !matches!(
                    e.header().entry_type(),
                    tar::EntryType::Regular | tar::EntryType::Directory
                ) {
                    return Err(faute("le colis contient autre chose que des fichiers"));
                }
                if !e.unpack_in(vers)? {
                    return Err(faute("le colis contient un chemin interdit"));
                }
            }
            Ok(())
        })();
        if stop.load(Ordering::Relaxed) {
            return Err(faute(ARRETE));
        }
        // A damaged parcel also breaks the reading: the sum tells which of the two it is.
        io::copy(&mut suivi, &mut io::sink())?;
        if suivi.c.somme.finalize()[..] != self.somme {
            return Err(faute(crate::mots::ABIME.dit()));
        }
        sorti
    }
}

/// Every file under `d`, by its path from it, with `/`.
pub fn fichiers_de(d: &Path) -> io::Result<Vec<String>> {
    fn va(d: &Path, avant: &str, tous: &mut Vec<String>) -> io::Result<()> {
        for e in std::fs::read_dir(d)? {
            let e = e?;
            let nom = e
                .file_name()
                .into_string()
                .map_err(|_| faute("nom de fichier illisible"))?;
            let nom = format!("{avant}{nom}");
            if e.file_type()?.is_dir() {
                va(&e.path(), &format!("{nom}/"), tous)?;
            } else {
                tous.push(nom);
            }
        }
        Ok(())
    }
    let mut tous = Vec::new();
    va(d, "", &mut tous)?;
    tous.sort();
    Ok(tous)
}

/// Packs `dossier` behind `outil`, in `vers`.
pub fn emballe(
    outil: &Path,
    dossier: &Path,
    version: &str,
    niveau: i32,
    vers: &Path,
) -> io::Result<Colis> {
    if version.len() > VERSION {
        return Err(faute("version trop longue"));
    }
    let mut f = File::create(vers)?;
    let debut = io::copy(&mut File::open(outil)?, &mut f)?;
    let mut z = zstd::Encoder::new(Compte::new(f), niveau)?;
    z.long_distance_matching(true)?;
    // What unpacks it must not need more than this memory: 64 MB.
    z.window_log(26)?;
    let mut t = tar::Builder::new(z);
    let (mut poids, mut n) = (0, 0);
    for nom in fichiers_de(dossier)? {
        let mut h = tar::Header::new_gnu();
        let source = File::open(dossier.join(&nom))?;
        let long = source.metadata()?.len();
        h.set_size(long);
        h.set_mode(0o644);
        t.append_data(&mut h, &nom, source)?;
        poids += long;
        n += 1;
    }
    let c = t.into_inner()?.finish()?;
    let (serre, somme, mut f) = (c.n, c.somme.finalize(), c.dessous);
    let mut v = [0; VERSION];
    v[..version.len()].copy_from_slice(version.as_bytes());
    f.write_all(&v)?;
    for x in [poids, n, serre] {
        f.write_all(&x.to_le_bytes())?;
    }
    f.write_all(&somme)?;
    f.write_all(MARQUE)?;
    f.flush()?;
    Ok(Colis {
        version: version.into(),
        poids,
        fichiers: n,
        debut,
        serre,
        somme: somme[..].try_into().unwrap_or_default(),
    })
}

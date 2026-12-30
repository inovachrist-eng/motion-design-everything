//! Makes the new version ready in `.nouveau`, beside the one that runs, without touching it.
//!
//! The files that did not change come from the folder itself (a second name for the same file when the disk
//! allows it, else a copy). The others come from the pack, and each one is refused when its SHA-256 is not the
//! one of the signed list. On any failure, `.nouveau` goes, and the program that worked stays as it was.

use crate::manifeste::{Fichier, Manifeste, Somme};
use crate::place::{self, faute};
use crate::plan::{plages, Plan, ECART};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

/// The person changed their mind.
pub const ARRETE: &str = "arrêté";

/// Where the pack is read: the release, or a file for the tests.
pub trait Source {
    /// The bytes `[debut, fin)` of the pack, in order.
    fn ouvre(&mut self, debut: u64, fin: u64) -> io::Result<Box<dyn Read + '_>>;
}

/// A pack already on the disk or in memory.
pub struct Locale<R>(pub R);
impl<R: Read + io::Seek> Source for Locale<R> {
    fn ouvre(&mut self, debut: u64, fin: u64) -> io::Result<Box<dyn Read + '_>> {
        self.0.seek(io::SeekFrom::Start(debut))?;
        Ok(Box::new((&mut self.0).take(fin - debut)))
    }
}

fn pose_pareil(de: &Path, vers: &Path) -> io::Result<()> {
    if let Some(p) = vers.parent() {
        fs::create_dir_all(p)?;
    }
    // A second name costs nothing on the disk. It survives the exchange: the old name goes, the file stays.
    if fs::hard_link(de, vers).is_ok() {
        return Ok(());
    }
    fs::copy(de, vers).map(|_| ())
}

#[cfg(unix)]
fn rends_lancable(p: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(p, fs::Permissions::from_mode(0o755))
}

/// Unpacks one file from where `lu` stands, and checks it.
fn deballe(f: &Fichier, lu: &mut dyn Read, vers: &Path) -> io::Result<()> {
    if let Some(p) = vers.parent() {
        fs::create_dir_all(p)?;
    }
    let mut part = lu.take(f.serre);
    let mut sortie = Somme::new(io::BufWriter::new(File::create(vers)?));
    {
        let mut z = zstd::Decoder::new(&mut part)?;
        z.window_log_max(26)?;
        // One byte more than announced is enough to know it is not the file of the list.
        io::copy(&mut (&mut z).take(f.taille + 1), &mut sortie)?;
    }
    io::copy(&mut part, &mut io::sink())?;
    io::Write::flush(&mut sortie)?;
    let n = sortie.n;
    if n != f.taille || !sortie.hex().eq_ignore_ascii_case(&f.sha256) {
        return Err(faute(format!(
            "le fichier {} reçu n'est pas celui de la liste signée",
            f.chemin
        )));
    }
    #[cfg(unix)]
    if f.lance {
        rends_lancable(vers)?;
    }
    Ok(())
}

/// Makes `dossier/.nouveau` hold the whole version of `m`. `dit(fait, total)`: bytes of the pack read.
pub fn prepare(
    m: &Manifeste,
    plan: &Plan,
    dossier: &Path,
    source: &mut dyn Source,
    stop: &AtomicBool,
    dit: &dyn Fn(u64, u64),
) -> io::Result<PathBuf> {
    let neuf = place::prepare(dossier)?;
    let fait = (|| {
        let arrete = || {
            if stop.load(Ordering::Relaxed) {
                Err(faute(ARRETE))
            } else {
                Ok(())
            }
        };
        for f in &plan.garder {
            arrete()?;
            pose_pareil(&dossier.join(&f.chemin), &neuf.join(&f.chemin))?;
        }
        let parts = if plan.tout {
            vec![(0, m.taille_paquet)]
        } else {
            plages(&plan.prendre, ECART)
        };
        let total: u64 = parts.iter().map(|(a, b)| b - a).sum();
        let mut a_prendre: Vec<&Fichier> = plan.prendre.clone();
        a_prendre.sort_by_key(|f| f.debut);
        let (mut fait, mut suivants) = (0, a_prendre.into_iter().peekable());
        for (a, b) in parts {
            arrete()?;
            let mut lu = source.ouvre(a, b)?;
            let mut ici = a;
            while let Some(f) = suivants.next_if(|f| f.debut + f.serre <= b) {
                arrete()?;
                io::copy(&mut (&mut lu).take(f.debut - ici), &mut io::sink())?;
                deballe(f, &mut lu, &neuf.join(&f.chemin))?;
                fait += f.debut + f.serre - ici;
                ici = f.debut + f.serre;
                dit(fait, total);
            }
        }
        if suivants.next().is_some() {
            return Err(faute("une partie du paquet manque"));
        }
        place::complete(&neuf, &m.version)
    })();
    if let Err(e) = fait {
        place::abandonne(dossier);
        return Err(e);
    }
    Ok(neuf)
}

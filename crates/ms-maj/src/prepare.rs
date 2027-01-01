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

/// How many times a part of the pack is asked again after the network cut it.
pub const ESSAIS: u32 = 3;

/// A file refused by its SHA-256 is not asked again: the pack is not the one of the list.
fn refus_definitif(e: &io::Error) -> bool {
    let m = e.to_string();
    m == ARRETE || m.contains("liste signée")
}

/// Before `.nouveau` is emptied: what an unfinished try left there goes to `.reprise`.
fn met_de_cote(dossier: &Path) {
    let (neuf, reprise) = (dossier.join(place::NEUF), dossier.join(place::REPRISE));
    if neuf.is_dir() && !neuf.join(place::LISTE).is_file() {
        let _ = fs::remove_dir_all(&reprise);
        let _ = fs::rename(&neuf, &reprise);
    }
}

/// Takes back from `.reprise` the files of `a_prendre` that are already whole; gives those still to fetch.
fn reprend<'a>(a_prendre: Vec<&'a Fichier>, reprise: &Path, neuf: &Path) -> Vec<&'a Fichier> {
    if !reprise.is_dir() {
        return a_prendre;
    }
    a_prendre
        .into_iter()
        .filter(|f| {
            let de = reprise.join(&f.chemin);
            let repris = crate::plan::pareil(f, &de) && {
                let vers = neuf.join(&f.chemin);
                vers.parent().is_some_and(|p| fs::create_dir_all(p).is_ok())
                    && fs::rename(&de, &vers).is_ok()
            };
            !repris
        })
        .collect()
}

/// Makes `dossier/.nouveau` hold the whole version of `m`. `dit(fait, total)`: bytes of the pack read.
/// A try that fails or is stopped keeps what it checked in `.reprise`, for the next one.
pub fn prepare(
    m: &Manifeste,
    plan: &Plan,
    dossier: &Path,
    source: &mut dyn Source,
    stop: &AtomicBool,
    dit: &dyn Fn(u64, u64),
) -> io::Result<PathBuf> {
    met_de_cote(dossier);
    let neuf = place::prepare(dossier)?;
    let reprise = dossier.join(place::REPRISE);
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
        let mut a_prendre = reprend(plan.prendre.clone(), &reprise, &neuf);
        a_prendre.sort_by_key(|f| f.debut);
        // Taken back whole, the pack is no longer worth fetching whole.
        let tout = plan.tout && a_prendre.len() == plan.prendre.len();
        let parts = if tout {
            vec![(0, m.taille_paquet)]
        } else {
            plages(&a_prendre, ECART)
        };
        let total: u64 = parts.iter().map(|(a, b)| b - a).sum();
        let (mut fait, mut suivants) = (0, a_prendre.into_iter().peekable());
        for (a, b) in parts {
            let mut depuis = a;
            let mut essai = 0;
            // A part cut by the network is asked again from the first file it has not given whole.
            loop {
                arrete()?;
                let fin = (|| -> io::Result<()> {
                    let mut lu = source.ouvre(depuis, b)?;
                    let mut ici = depuis;
                    while let Some(f) = suivants.peek().copied().filter(|f| f.debut + f.serre <= b)
                    {
                        arrete()?;
                        io::copy(&mut (&mut lu).take(f.debut - ici), &mut io::sink())?;
                        deballe(f, &mut lu, &neuf.join(&f.chemin))?;
                        suivants.next();
                        fait += f.debut + f.serre - ici;
                        ici = f.debut + f.serre;
                        depuis = ici;
                        dit(fait, total);
                    }
                    Ok(())
                })();
                match fin {
                    Ok(()) => break,
                    Err(e) if refus_definitif(&e) || essai + 1 >= ESSAIS => return Err(e),
                    Err(_) => {
                        essai += 1;
                        if let Some(f) = suivants.peek() {
                            depuis = depuis.max(f.debut.min(b));
                        }
                        std::thread::sleep(std::time::Duration::from_millis(500 << essai));
                    }
                }
            }
        }
        if suivants.next().is_some() {
            return Err(faute("une partie du paquet manque"));
        }
        place::complete(&neuf, &m.version)
    })();
    if let Err(e) = fait {
        // What was fetched and checked waits in `.reprise`; the program that runs stays as it was.
        met_de_cote(dossier);
        place::abandonne(dossier);
        return Err(e);
    }
    let _ = fs::remove_dir_all(&reprise);
    Ok(neuf)
}

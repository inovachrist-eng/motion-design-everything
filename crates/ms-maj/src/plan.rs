//! What the folder already has, and what has to be fetched.

use crate::manifeste::{Fichier, Manifeste, Somme};
use std::fs::File;
use std::io;
use std::path::Path;

/// Two files closer than this in the pack are fetched in one go: fewer requests, a few bytes more.
pub const ECART: u64 = 256 * 1024;

#[derive(Debug)]
pub struct Plan<'a> {
    /// Already in the folder, byte for byte.
    pub garder: Vec<&'a Fichier>,
    /// New or changed: fetched from the pack.
    pub prendre: Vec<&'a Fichier>,
    /// When more than half of the pack changes, it is fetched whole, in one request.
    pub tout: bool,
}
impl Plan<'_> {
    /// Bytes to download.
    pub fn octets(&self, m: &Manifeste) -> u64 {
        if self.tout {
            return m.taille_paquet;
        }
        plages(&self.prendre, ECART)
            .iter()
            .map(|(a, b)| b - a)
            .sum()
    }
}

pub fn sha256_de(p: &Path) -> io::Result<String> {
    let mut s = Somme::new(io::sink());
    io::copy(&mut File::open(p)?, &mut s)?;
    Ok(s.hex())
}

/// The file at `p` is the one of the list. Its size is looked at first: reading it is slower.
pub fn pareil(f: &Fichier, p: &Path) -> bool {
    std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.len() == f.taille)
        && sha256_de(p).is_ok_and(|s| s.eq_ignore_ascii_case(&f.sha256))
}

pub fn plan<'a>(m: &'a Manifeste, dossier: &Path) -> Plan<'a> {
    let (garder, prendre): (Vec<&Fichier>, Vec<&Fichier>) = m
        .fichiers
        .iter()
        .partition(|f| pareil(f, &dossier.join(&f.chemin)));
    let serre: u64 = prendre.iter().map(|f| f.serre).sum();
    Plan {
        garder,
        tout: serre.saturating_mul(2) > m.taille_paquet,
        prendre,
    }
}

/// The parts of the pack to fetch, `[début, fin)`, in order. Neighbours closer than `ecart` are joined.
pub fn plages(fichiers: &[&Fichier], ecart: u64) -> Vec<(u64, u64)> {
    let mut l: Vec<(u64, u64)> = fichiers
        .iter()
        .map(|f| (f.debut, f.debut + f.serre))
        .collect();
    l.sort_unstable();
    let mut faites: Vec<(u64, u64)> = Vec::new();
    for (a, b) in l {
        match faites.last_mut() {
            Some(d) if a <= d.1.saturating_add(ecart) => d.1 = d.1.max(b),
            _ => faites.push((a, b)),
        }
    }
    faites
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(debut: u64, serre: u64) -> Fichier {
        Fichier {
            chemin: format!("f{debut}"),
            taille: 0,
            sha256: String::new(),
            lance: false,
            debut,
            serre,
        }
    }

    #[test]
    fn close_parts_are_fetched_together() {
        let (a, b, c, d) = (f(0, 10), f(12, 5), f(1000, 10), f(1015, 1));
        assert_eq!(
            plages(&[&c, &a, &b, &d], 4),
            [(0, 17), (1000, 1010), (1015, 1016)]
        );
        assert_eq!(plages(&[&c, &a, &b, &d], 10), [(0, 17), (1000, 1016)]);
        assert_eq!(plages(&[], 10), []);
    }
}

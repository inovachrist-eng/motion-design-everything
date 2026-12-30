//! The folder of the program, tried with real parcels: `ms_maj::place` does the work.

use crate::colis::{emballe, Colis, ARRETE};
use crate::place::*;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

struct Lieu(PathBuf);
impl Lieu {
    fn new(nom: &str) -> Self {
        let d = std::env::temp_dir().join(format!("ms-colis é {nom} {}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        Self(d)
    }
    fn ecris(&self, nom: &str, mots: &str) {
        let p = self.0.join(nom);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, mots).unwrap();
    }
    fn lis(&self, nom: &str) -> String {
        fs::read_to_string(self.0.join(nom)).unwrap_or_default()
    }
    /// An installer that carries `fichiers`.
    fn colis(&self, version: &str, fichiers: &[(&str, &str)]) -> PathBuf {
        let source = format!("source {version}");
        self.ecris("outil.exe", "le programme d'installation");
        for (n, m) in fichiers {
            self.ecris(&format!("{source}/{n}"), m);
        }
        let vers = self.0.join(format!("installeur {version}.exe"));
        let (outil, source) = (self.0.join("outil.exe"), self.0.join(source));
        emballe(&outil, &source, version, 3, &vers).unwrap();
        vers
    }
}
impl Drop for Lieu {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn pose(exe: &Path, d: &Path) -> io::Result<usize> {
    let c = Colis::dans(exe)?.unwrap();
    let neuf = prepare(d)?;
    c.deballe(exe, &neuf, &AtomicBool::new(false), &|_| ())?;
    complete(&neuf, &c.version)?;
    echange(d)
}
const LONG: &str = "moteur/node_modules/un-nom-de-paquet-assez-long/dist/encore/un/dossier/profond/avec/un/fichier-dont-le-nom-est-long.js";

#[test]
fn a_program_is_put_updated_then_taken_away_and_the_files_of_the_person_stay() {
    let l = Lieu::new("vie");
    let un = l.colis(
        "0.4.0",
        &[
            (PROGRAMME, "un"),
            ("moteur/a.js", "a"),
            (LONG, "x"),
            ("vieux/seul.txt", "v"),
        ],
    );
    let deux = l.colis(
        "0.5.0",
        &[(PROGRAMME, "deux"), ("moteur/b.js", "b"), (LONG, "y")],
    );
    let d = l.0.join("Mes programmes/Motion");
    assert_eq!(pose(&un, &d).unwrap(), 0);
    assert_eq!(version_de(&d).unwrap(), "0.4.0");
    assert_eq!(fs::read_to_string(d.join(LONG)).unwrap(), "x");

    fs::write(d.join("moteur/à moi.txt"), "précieux").unwrap();
    fs::write(d.join("note.txt"), "aussi").unwrap();
    assert_eq!(pose(&deux, &d).unwrap(), 1);
    assert_eq!(version_de(&d).unwrap(), "0.5.0");
    assert_eq!(fs::read_to_string(d.join(PROGRAMME)).unwrap(), "deux");
    assert!(!d.join("moteur/a.js").exists() && !d.join("vieux").exists());
    assert!(!d.join(NEUF).exists() && !d.join(VIEUX).exists());
    let garde = d.join(GARDES).join("moteur/à moi.txt");
    assert_eq!(fs::read_to_string(&garde).unwrap(), "précieux");

    assert_eq!(retire(&d, None, &|_| ()).unwrap(), 2);
    let mut reste = fichiers_de(&d).unwrap();
    reste.sort();
    assert_eq!(reste, ["fichiers-gardes/moteur/à moi.txt", "note.txt"]);
    assert!(
        retire(&d, None, &|_| ()).is_err(),
        "nothing is erased without its list"
    );
}

#[test]
fn a_folder_with_nothing_else_goes_entirely() {
    let l = Lieu::new("net");
    let un = l.colis("1.0.0", &[(PROGRAMME, "un"), ("moteur/x/y.js", "a")]);
    let d = l.0.join("ici");
    pose(&un, &d).unwrap();
    assert_eq!(retire(&d, None, &|_| ()).unwrap(), 0);
    assert!(!d.exists());
}

#[test]
fn a_version_unzipped_by_hand_is_updated_in_its_place() {
    let l = Lieu::new("zip");
    for (n, m) in [
        (PROGRAMME, "zip"),
        ("version.txt", "0.3.0\n"),
        ("outils/node/node.exe", "n"),
        ("moteur/a.js", "a"),
        ("moteur/mon film.json", "f"),
    ] {
        l.ecris(&format!("Bureau/{n}"), m);
    }
    let d = l.0.join("Bureau");
    assert_eq!(
        (version_de(&d).as_deref(), installe_par_nous(&d)),
        (Some("0.3.0"), false)
    );
    assert_eq!(cible(&d), d);
    let neuf = l.colis("0.5.0", &[(PROGRAMME, "neuf"), ("moteur/a.js", "a2")]);
    assert_eq!(pose(&neuf, &d).unwrap(), 1);
    assert!(installe_par_nous(&d));
    assert_eq!(l.lis("Bureau/moteur/a.js"), "a2");
    assert_eq!(l.lis("Bureau/fichiers-gardes/moteur/mon film.json"), "f");
}

#[test]
fn a_damaged_parcel_or_a_change_of_mind_leaves_the_program_that_worked() {
    let l = Lieu::new("abime");
    let gros = "mots différents ".repeat(4000);
    let un = l.colis("1.0.0", &[(PROGRAMME, "un")]);
    let deux = l.colis("2.0.0", &[(PROGRAMME, "deux"), ("moteur/gros.txt", &gros)]);
    let d = l.0.join("ici");
    pose(&un, &d).unwrap();
    let mut b = fs::read(&deux).unwrap();
    let milieu = b.len() - 150;
    b[milieu] ^= 0xff;
    fs::write(l.0.join("abimé.exe"), &b).unwrap();
    let e = pose(&l.0.join("abimé.exe"), &d).unwrap_err().to_string();
    assert!(e.contains("abîmé"), "{e}");
    abandonne(&d);
    assert_eq!(
        (version_de(&d).as_deref(), d.join(NEUF).exists()),
        (Some("1.0.0"), false)
    );
    let c = Colis::dans(&deux).unwrap().unwrap();
    let e = c.deballe(
        &deux,
        &prepare(&d).unwrap(),
        &AtomicBool::new(true),
        &|_| (),
    );
    assert_eq!(e.unwrap_err().to_string(), ARRETE);
}

#[test]
fn an_exchange_cut_in_the_middle_heals_at_the_next_try() {
    let l = Lieu::new("coupe");
    let un = l.colis("1.0.0", &[(PROGRAMME, "un"), ("moteur/a.js", "a")]);
    let d = l.0.join("ici");
    pose(&un, &d).unwrap();
    fs::write(d.join("moteur/moi.txt"), "moi").unwrap();
    fs::create_dir_all(d.join(VIEUX)).unwrap();
    fs::rename(d.join("moteur"), d.join(VIEUX).join("moteur")).unwrap();
    prepare(&d).unwrap();
    assert_eq!(l.lis("ici/moteur/moi.txt"), "moi");
    assert_eq!(l.lis("ici/moteur/a.js"), "a");
}

#[test]
fn the_release_writes_the_version_on_a_parcel_already_made() {
    let l = Lieu::new("version");
    let exe = l.colis("essai-12", &[(PROGRAMME, "un")]);
    let mut b = fs::read(&exe).unwrap();
    let ici = b.len() - 96;
    b[ici..ici + 32].fill(0);
    b[ici..ici + 5].copy_from_slice(b"0.6.0");
    // A signature can follow.
    b.extend([7; 900]);
    fs::write(&exe, b).unwrap();
    assert_eq!(Colis::dans(&exe).unwrap().unwrap().version, "0.6.0");
    pose(&exe, &l.0.join("ici")).unwrap();
    assert_eq!(l.lis("ici/version.txt"), "0.6.0\n");
    assert_eq!(Colis::dans(&l.0.join("outil.exe")).unwrap(), None);
}

#[test]
fn the_program_never_lands_among_other_files() {
    let l = Lieu::new("cible");
    l.ecris("Documents/lettre.txt", "x");
    assert_eq!(
        cible(&l.0.join("Documents")),
        l.0.join("Documents/MotionStudio")
    );
    assert_eq!(cible(&l.0.join("nouveau")), l.0.join("nouveau"));
    assert_eq!(cible(Path::new("C:\\")), Path::new("C:\\MotionStudio"));
}

#[test]
fn versions_are_compared_as_numbers() {
    assert_eq!(plus_recente("0.10.0", "0.9.2"), Some(true));
    assert_eq!(plus_recente("0.4.0", "0.4.0"), Some(false));
    assert_eq!(plus_recente("essai-3", "0.4.0"), None);
}

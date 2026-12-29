//! The folder of the program: found, filled, replaced by a newer one, or taken away.
//!
//! Rule of this file: what the person put there is never erased, and a failure leaves the program that worked.

use crate::colis::{faute, fichiers_de};
use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const PROGRAMME: &str = "MotionStudio.exe";
pub const OUTIL: &str = "Desinstaller.exe";
/// Its first line is the version, the others are the files that were put there.
const LISTE: &str = "installation.txt";
const NEUF: &str = ".nouveau";
const VIEUX: &str = ".ancien";
/// Files that were in the way and are not ours.
pub const GARDES: &str = "fichiers-gardes";

/// The version found in a folder, when Motion Studio is there.
pub fn version_de(d: &Path) -> Option<String> {
    if !d.join(PROGRAMME).is_file() {
        return None;
    }
    let v = fs::read_to_string(d.join("version.txt")).unwrap_or_default();
    Some(v.trim().to_owned())
}
/// Put there by this installer, and not unzipped by hand.
pub fn installe_par_nous(d: &Path) -> bool {
    d.join(LISTE).is_file()
}

/// Where the program goes when the person points at `choix`: never in the middle of other files.
pub fn cible(choix: &Path) -> PathBuf {
    let vide = fs::read_dir(choix).map_or(true, |mut e| e.next().is_none());
    let commence = choix.join(NEUF).is_dir() || choix.join(VIEUX).is_dir();
    if choix.parent().is_some() && (vide || commence || version_de(choix).is_some()) {
        choix.to_path_buf()
    } else {
        choix.join("MotionStudio")
    }
}

/// `Some(true)`: `a` comes after `b`. Nothing when one of them is not a number.
pub fn plus_recente(a: &str, b: &str) -> Option<bool> {
    let lis = |v: &str| -> Option<Vec<u32>> {
        let v = v.trim().trim_start_matches('v');
        v.split('.').map(|n| n.parse().ok()).collect()
    };
    Some(lis(a)? > lis(b)?)
}

/// An antivirus reads what was just written: Windows then refuses for a moment.
fn patiente<T>(f: impl Fn() -> io::Result<T>) -> io::Result<T> {
    for _ in 0..14 {
        match f() {
            // 5: refused. 32: used by another program.
            Err(e) if matches!(e.raw_os_error(), Some(5 | 32)) => {
                std::thread::sleep(Duration::from_millis(250));
            }
            fini => return fini,
        }
    }
    f()
}
fn deplace(de: &Path, vers: &Path) -> io::Result<()> {
    if let Some(p) = vers.parent() {
        fs::create_dir_all(p)?;
    }
    patiente(|| fs::rename(de, vers))
}
fn liste(d: &Path) -> Option<HashSet<String>> {
    let t = fs::read_to_string(d.join(LISTE)).ok()?;
    Some(t.lines().skip(1).map(str::to_owned).collect())
}
fn haut(d: &Path) -> io::Result<Vec<String>> {
    let mut n: Vec<String> = fs::read_dir(d)?
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    // The list goes last: as long as it has not moved, the exchange is not over.
    n.sort_by_key(|n| (n == LISTE, n.clone()));
    Ok(n)
}
/// What the tools write for themselves beside our files.
fn sans_valeur(nom: &str) -> bool {
    nom.contains("__pycache__/") || nom.contains("node_modules/")
}

/// A folder ready to receive a new version. Heals an exchange that was cut.
pub fn prepare(d: &Path) -> io::Result<PathBuf> {
    fs::create_dir_all(d)?;
    let (neuf, vieux) = (d.join(NEUF), d.join(VIEUX));
    if vieux.is_dir() {
        for n in haut(&vieux)? {
            if !d.join(&n).exists() {
                deplace(&vieux.join(&n), &d.join(&n))?;
            }
        }
        let l = liste(&vieux).or_else(|| liste(d));
        garde_les_autres(d, l.as_ref())?;
    }
    if neuf.exists() {
        patiente(|| fs::remove_dir_all(&neuf))?;
    }
    fs::create_dir_all(&neuf)?;
    Ok(neuf)
}
pub fn abandonne(d: &Path) {
    let _ = patiente(|| fs::remove_dir_all(d.join(NEUF)));
    // A folder made for nothing goes too; one that holds something stays.
    let _ = fs::remove_dir(d);
}

/// Writes what the unpacked version does not know about itself.
pub fn complete(neuf: &Path, version: &str) -> io::Result<()> {
    fs::write(neuf.join("version.txt"), format!("{version}\n"))?;
    let _ = fs::remove_file(neuf.join(LISTE));
    let tous = fichiers_de(neuf)?;
    fs::write(
        neuf.join(LISTE),
        format!("{version}\n{}\n", tous.join("\n")),
    )
}

/// Puts the new version in the place of the other. On a failure all goes back.
/// Gives how many files of the person were set aside.
pub fn echange(d: &Path) -> io::Result<usize> {
    let (neuf, vieux) = (d.join(NEUF), d.join(VIEUX));
    let avant = liste(d);
    let mut noms = haut(&neuf)?;
    // What the new version no longer has.
    for n in avant.iter().flatten() {
        let n = n.split('/').next().unwrap_or_default();
        if !noms.iter().any(|m| m == n) {
            noms.insert(0, n.to_owned());
        }
    }
    fs::create_dir_all(&vieux)?;
    let mut faits: Vec<(PathBuf, PathBuf)> = Vec::new();
    let mut bouge = |de: PathBuf, vers: PathBuf| -> io::Result<()> {
        if de.exists() {
            deplace(&de, &vers)?;
            faits.push((de, vers));
        }
        Ok(())
    };
    let fait = noms.iter().try_for_each(|n| {
        bouge(d.join(n), vieux.join(n))?;
        bouge(neuf.join(n), d.join(n))
    });
    if let Err(e) = fait {
        for (de, vers) in faits.iter().rev() {
            let _ = deplace(vers, de);
        }
        let _ = fs::remove_dir(&vieux);
        return Err(e);
    }
    let _ = fs::remove_dir_all(&neuf);
    garde_les_autres(d, avant.as_ref())
}

/// Before the former version goes, takes out of it what the installer did not put there.
fn garde_les_autres(d: &Path, avant: Option<&HashSet<String>>) -> io::Result<usize> {
    let vieux = d.join(VIEUX);
    let neufs = liste(d).unwrap_or_default();
    let mut n = 0;
    for f in fichiers_de(&vieux)? {
        // Unzipped by hand, a version has no list: what the new one has too was ours.
        let a_nous = f == LISTE
            || match avant {
                Some(l) => l.contains(&f),
                None => neufs.contains(&f) || f.starts_with("outils/"),
            };
        if !a_nous && !sans_valeur(&f) {
            deplace(&vieux.join(&f), &d.join(GARDES).join(&f))?;
            n += 1;
        }
    }
    // Emptying it can wait: the program is in its place.
    let _ = patiente(|| fs::remove_dir_all(&vieux));
    Ok(n)
}

/// Takes the program away, file by file. What is not ours stays; gives how many files that is.
pub fn retire(d: &Path, sauf: Option<&Path>, dit: &dyn Fn(f32)) -> io::Result<usize> {
    let ours = liste(d).ok_or_else(|| {
        faute("ce dossier n'a pas été rempli par l'installeur : rien n'a été effacé")
    })?;
    let tous = fichiers_de(d)?;
    let (mut reste, mut dossiers) = (0, HashSet::new());
    for (i, f) in tous.iter().enumerate() {
        let p = d.join(f);
        let mut haut = Path::new(f).parent();
        while let Some(h) = haut.filter(|h| !h.as_os_str().is_empty()) {
            dossiers.insert(h.to_path_buf());
            haut = h.parent();
        }
        if f == LISTE || sauf.is_some_and(|s| s == p) {
            continue;
        }
        if ours.contains(f) || sans_valeur(f) {
            patiente(|| fs::remove_file(&p))?;
        } else {
            reste += 1;
        }
        dit(i as f32 / tous.len() as f32);
    }
    let mut dossiers: Vec<PathBuf> = dossiers.into_iter().collect();
    dossiers.sort_by_key(|p| std::cmp::Reverse(p.components().count()));
    for p in dossiers {
        // Only an empty one goes.
        let _ = fs::remove_dir(d.join(p));
    }
    // Last: a removal that was cut can start again.
    fs::remove_file(d.join(LISTE))?;
    let _ = fs::remove_dir(d);
    Ok(reste)
}

/// What the program keeps for itself, by name: nothing else in that folder is touched.
const DONNEES: &[&str] = &[
    "motion-studio.db",
    "motion-studio.db-shm",
    "motion-studio.db-wal",
    "navigateur",
    "cache",
    "tmp",
    "audio",
    "ia",
    "journaux",
    "dernier-dossier.txt",
    "dossier-quitte.txt",
    "fenetre.json",
];
pub fn efface_donnees(d: &Path) -> io::Result<()> {
    for n in DONNEES {
        let p = d.join(n);
        if p.is_dir() {
            patiente(|| fs::remove_dir_all(&p))?;
        } else if p.exists() {
            patiente(|| fs::remove_file(&p))?;
        }
    }
    let _ = fs::remove_dir(d);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colis::{emballe, Colis, ARRETE};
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
}

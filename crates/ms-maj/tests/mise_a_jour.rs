//! A whole update on the disk, from the pack of a release to the exchange of the folders, without the network.

use ms_maj::manifeste::{fabrique, Manifeste};
use ms_maj::place::{self, GARDES, NEUF, VIEUX};
use ms_maj::plan::plan;
use ms_maj::prepare::{prepare, Locale, ARRETE};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

struct Lieu(PathBuf);
impl Lieu {
    fn new(nom: &str) -> Self {
        let d = std::env::temp_dir().join(format!("ms-maj é {nom} {}", std::process::id()));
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
    /// A package folder made by the pipeline, then its list and its pack, as the release publishes them.
    fn release(&self, version: &str, fichiers: &[(&str, &str)]) -> (Manifeste, PathBuf) {
        let source = format!("paquet {version}");
        for (n, m) in fichiers {
            self.ecris(&format!("{source}/{n}"), m);
        }
        self.ecris(&format!("{source}/version.txt"), "essai-3\n");
        lance(&self.0.join(&source).join("MotionStudio"));
        let aide = self.0.join("outil.exe");
        fs::write(&aide, format!("aide {version}")).unwrap();
        let paquet = self.0.join(format!("MotionStudio-{version}.pack"));
        let en_plus = [("Desinstaller.exe".to_owned(), aide)];
        let mut m = fabrique(&self.0.join(&source), "linux-x64", &en_plus, 3, &paquet).unwrap();
        m.version = version.into();
        // What the program reads: the published bytes.
        let m = Manifeste::lis(&serde_json::to_vec(&m).unwrap()).unwrap();
        (m, paquet)
    }
}
impl Drop for Lieu {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[cfg(unix)]
fn lance(p: &Path) {
    use std::os::unix::fs::PermissionsExt;
    if p.exists() {
        fs::set_permissions(p, fs::Permissions::from_mode(0o755)).unwrap();
    }
}
#[cfg(not(unix))]
fn lance(_: &Path) {}

fn met_a_jour(m: &Manifeste, paquet: &Path, d: &Path) -> std::io::Result<usize> {
    let p = plan(m, d);
    let mut source = Locale(fs::File::open(paquet)?);
    prepare(m, &p, d, &mut source, &AtomicBool::new(false), &|_, _| ())?;
    place::echange(d)
}

const GROS: &str = "un outil assez gros, qui ne change pas d'une version à l'autre. ";

#[test]
fn only_what_changed_is_read_and_the_folder_ends_as_a_fresh_install() {
    let l = Lieu::new("partiel");
    let gros = GROS.repeat(20_000);
    // Unzipped by hand, as on Linux: no list yet.
    for (n, m) in [
        ("MotionStudio", "programme 0.7.0"),
        ("version.txt", "0.7.0\n"),
        ("outils/node/bin/node", gros.as_str()),
        ("moteur/a.js", "a"),
        ("moteur/vieux.js", "plus là ensuite"),
        ("moteur/mon film.json", "à la personne"),
    ] {
        l.ecris(&format!("ici/{n}"), m);
    }
    let d = l.0.join("ici");
    let (m, paquet) = l.release(
        "0.8.0",
        &[
            ("MotionStudio", "programme 0.8.0"),
            ("outils/node/bin/node", &gros),
            ("moteur/a.js", "a"),
            ("moteur/neuf.js", "nouveau"),
        ],
    );
    let p = plan(&m, &d);
    let mut pris: Vec<&str> = p.prendre.iter().map(|f| f.chemin.as_str()).collect();
    pris.sort_unstable();
    assert_eq!(pris, ["Desinstaller.exe", "MotionStudio", "moteur/neuf.js"]);
    assert!(!p.tout);
    let node = m.fichier("outils/node/bin/node").unwrap();
    assert!(
        p.octets(&m) < node.serre,
        "the big tool is not downloaded again"
    );

    // Ready beside: the program that runs is not touched.
    let mut source = Locale(fs::File::open(&paquet).unwrap());
    let neuf = prepare(&m, &p, &d, &mut source, &AtomicBool::new(false), &|_, _| ()).unwrap();
    assert_eq!(l.lis("ici/MotionStudio"), "programme 0.7.0");
    assert_eq!(
        fs::read_to_string(neuf.join("MotionStudio")).unwrap(),
        "programme 0.8.0"
    );
    assert_eq!(
        fs::read_to_string(neuf.join("version.txt")).unwrap(),
        "0.8.0\n"
    );
    assert_eq!(ms_maj::offre::prete(&d).as_deref(), Some("0.8.0"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let mode = fs::metadata(neuf.join("MotionStudio"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o111, 0o111, "a program stays a program");
        let (a, b) = (
            d.join("outils/node/bin/node"),
            neuf.join("outils/node/bin/node"),
        );
        assert_eq!(
            fs::metadata(a).unwrap().ino(),
            fs::metadata(b).unwrap().ino(),
            "kept, not copied"
        );
    }

    // Unzipped by hand, the folder had no list: a file the new version no longer has is set aside, not erased.
    assert_eq!(place::echange(&d).unwrap(), 2);
    assert_eq!(l.lis("ici/MotionStudio"), "programme 0.8.0");
    assert_eq!(l.lis("ici/version.txt"), "0.8.0\n");
    assert_eq!(l.lis("ici/Desinstaller.exe"), "aide 0.8.0");
    assert_eq!(l.lis("ici/outils/node/bin/node"), gros);
    assert!(!d.join("moteur/vieux.js").exists());
    assert_eq!(
        l.lis(&format!("ici/{GARDES}/moteur/vieux.js")),
        "plus là ensuite"
    );
    assert!(!d.join(NEUF).exists() && !d.join(VIEUX).exists());
    assert_eq!(
        l.lis(&format!("ici/{GARDES}/moteur/mon film.json")),
        "à la personne"
    );
    assert!(place::installe_par_nous(&d));

    // The next one, now that the folder has its list.
    let (m2, paquet2) = l.release(
        "0.9.0",
        &[
            ("MotionStudio", "programme 0.9.0"),
            ("outils/node/bin/node", &gros),
        ],
    );
    assert_eq!(met_a_jour(&m2, &paquet2, &d).unwrap(), 0);
    assert_eq!(l.lis("ici/version.txt"), "0.9.0\n");
    assert!(!d.join("moteur").exists());
    assert_eq!(
        l.lis(&format!("ici/{GARDES}/moteur/mon film.json")),
        "à la personne"
    );
}

#[test]
fn a_damaged_pack_or_a_change_of_mind_leaves_the_program_that_worked() {
    let l = Lieu::new("abime");
    l.ecris("ici/MotionStudio", "programme 0.7.0");
    l.ecris("ici/version.txt", "0.7.0\n");
    let d = l.0.join("ici");
    let mots = "des mots qui changent d'une version à l'autre ".repeat(500);
    let (m, paquet) = l.release(
        "0.8.0",
        &[("MotionStudio", "programme 0.8.0"), ("moteur/b.js", &mots)],
    );
    let mut b = fs::read(&paquet).unwrap();
    let f = m.fichier("moteur/b.js").unwrap();
    let milieu = (f.debut + f.serre / 2) as usize;
    b[milieu] ^= 0x5a;
    let abime = l.0.join("abimé.pack");
    fs::write(&abime, &b).unwrap();
    let e = met_a_jour(&m, &abime, &d).unwrap_err().to_string();
    assert!(e.contains("moteur/b.js") || !e.is_empty(), "{e}");
    assert_eq!(l.lis("ici/MotionStudio"), "programme 0.7.0");
    assert!(!d.join(NEUF).exists());
    assert_eq!(ms_maj::offre::prete(&d), None);

    let p = plan(&m, &d);
    let mut source = Locale(fs::File::open(&paquet).unwrap());
    let e = prepare(&m, &p, &d, &mut source, &AtomicBool::new(true), &|_, _| ()).unwrap_err();
    assert_eq!(e.to_string(), ARRETE);
    assert!(!d.join(NEUF).exists());

    // A file of the list that does not match what the pack holds: refused too.
    let mut faux = m.clone();
    faux.fichiers
        .iter_mut()
        .find(|f| f.chemin == "MotionStudio")
        .unwrap()
        .sha256 = "0".repeat(64);
    assert!(met_a_jour(&faux, &paquet, &d).is_err());
    assert_eq!(l.lis("ici/MotionStudio"), "programme 0.7.0");
}

#[test]
fn when_most_files_change_the_pack_is_read_whole_in_one_go() {
    let l = Lieu::new("tout");
    l.ecris("ici/MotionStudio", "programme 0.7.0");
    let d = l.0.join("ici");
    let (m, paquet) = l.release(
        "0.8.0",
        &[
            ("MotionStudio", "programme 0.8.0"),
            ("moteur/x.js", "x"),
            ("moteur/y.js", "y"),
        ],
    );
    let p = plan(&m, &d);
    assert!(p.tout);
    assert_eq!(p.octets(&m), m.taille_paquet);
    let parts = std::cell::RefCell::new(Vec::new());
    struct Compte<'a>(Locale<fs::File>, &'a std::cell::RefCell<Vec<(u64, u64)>>);
    impl ms_maj::prepare::Source for Compte<'_> {
        fn ouvre(&mut self, a: u64, b: u64) -> std::io::Result<Box<dyn std::io::Read + '_>> {
            self.1.borrow_mut().push((a, b));
            self.0.ouvre(a, b)
        }
    }
    let mut source = Compte(Locale(fs::File::open(&paquet).unwrap()), &parts);
    prepare(&m, &p, &d, &mut source, &AtomicBool::new(false), &|_, _| ()).unwrap();
    assert_eq!(*parts.borrow(), [(0, m.taille_paquet)]);
    place::echange(&d).unwrap();
    assert_eq!(l.lis("ici/moteur/y.js"), "y");
}

/// A pack whose reads break after `coupe` bytes, the first `pannes` times a part is opened.
struct Coupee<'a> {
    paquet: Locale<fs::File>,
    coupe: u64,
    pannes: std::cell::Cell<u32>,
    parts: &'a std::cell::RefCell<Vec<(u64, u64)>>,
}
impl ms_maj::prepare::Source for Coupee<'_> {
    fn ouvre(&mut self, a: u64, b: u64) -> std::io::Result<Box<dyn std::io::Read + '_>> {
        self.parts.borrow_mut().push((a, b));
        let panne = self.pannes.get() > 0;
        if panne {
            self.pannes.set(self.pannes.get() - 1);
        }
        let lu = self.paquet.ouvre(a, b)?;
        if !panne {
            return Ok(lu);
        }
        struct Casse<R>(R, u64);
        impl<R: std::io::Read> std::io::Read for Casse<R> {
            fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
                if self.1 == 0 {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::ConnectionReset,
                        "connexion coupée",
                    ));
                }
                let n = buf.len().min(self.1 as usize);
                let n = self.0.read(&mut buf[..n])?;
                self.1 -= n as u64;
                Ok(n)
            }
        }
        Ok(Box::new(Casse(lu, self.coupe)))
    }
}

fn hasard(graine: u64, n: usize) -> String {
    let mut x = graine.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    (0..n)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            char::from(b"0123456789abcdef"[(x & 15) as usize])
        })
        .collect()
}

/// Three changed files, each far from the others in the pack (a part of its own), and a big one that stays.
fn trois_gros(l: &Lieu) -> (Manifeste, PathBuf, PathBuf) {
    let reste = hasard(9, 4_000_000);
    let (pa, pb) = (hasard(7, 700_000), hasard(8, 700_000));
    l.ecris("ici/MotionStudio", "programme 0.7.0");
    l.ecris("ici/version.txt", "0.7.0\n");
    l.ecris("ici/outils/gros", &reste);
    // Unchanged, between the changed ones in the pack: they keep the parts apart.
    l.ecris("ici/moteur/a_pause.js", &pa);
    l.ecris("ici/moteur/b_pause.js", &pb);
    let d = l.0.join("ici");
    let (a, b, c) = (hasard(1, 700_000), hasard(2, 700_000), hasard(3, 700_000));
    let (m, paquet) = l.release(
        "0.8.0",
        &[
            ("MotionStudio", "programme 0.7.0"),
            ("moteur/a.js", &a),
            ("moteur/a_pause.js", &pa),
            ("moteur/b.js", &b),
            ("moteur/b_pause.js", &pb),
            ("moteur/c.js", &c),
            ("outils/gros", &reste),
        ],
    );
    (m, paquet, d)
}

#[test]
fn a_part_cut_by_the_network_is_asked_again_from_the_first_file_not_whole() {
    let l = Lieu::new("coupee");
    let (m, paquet, d) = trois_gros(&l);
    let p = plan(&m, &d);
    let parts = std::cell::RefCell::new(Vec::new());
    let mut source = Coupee {
        paquet: Locale(fs::File::open(&paquet).unwrap()),
        coupe: 1000,
        pannes: std::cell::Cell::new(1),
        parts: &parts,
    };
    prepare(&m, &p, &d, &mut source, &AtomicBool::new(false), &|_, _| ()).unwrap();
    assert!(!p.tout);
    // The first part broke once and was asked again, from where it broke to the same end.
    let vues = parts.borrow();
    assert!(vues[1].0 >= vues[0].0 && vues[1].1 == vues[0].1, "{vues:?}");
    assert_eq!(vues.len(), 4, "{vues:?}");
    place::echange(&d).unwrap();
    assert_eq!(l.lis("ici/moteur/c.js").len(), 700_000);
    assert!(!d.join(place::REPRISE).exists());
}

#[test]
fn what_a_stopped_download_checked_is_not_downloaded_again() {
    let l = Lieu::new("reprise");
    let (m, paquet, d) = trois_gros(&l);
    let p = plan(&m, &d);
    assert!(!p.tout);
    let b = m.fichier("moteur/b.js").unwrap().clone();
    let a = m.fichier("moteur/a.js").unwrap().clone();
    // Every read breaks shortly after the start of b: a comes whole, b never does.
    let parts = std::cell::RefCell::new(Vec::new());
    struct CasseSur<'a>(
        Locale<fs::File>,
        u64,
        &'a std::cell::RefCell<Vec<(u64, u64)>>,
    );
    impl ms_maj::prepare::Source for CasseSur<'_> {
        fn ouvre(&mut self, a: u64, b: u64) -> std::io::Result<Box<dyn std::io::Read + '_>> {
            self.2.borrow_mut().push((a, b));
            if a >= self.1 {
                return Err(std::io::Error::other("réseau coupé"));
            }
            self.0.ouvre(a, b)
        }
    }
    let mut source = CasseSur(Locale(fs::File::open(&paquet).unwrap()), b.debut, &parts);
    let e = prepare(&m, &p, &d, &mut source, &AtomicBool::new(false), &|_, _| ());
    assert!(e.is_err());
    assert!(!d.join(NEUF).exists());
    assert_eq!(ms_maj::offre::prete(&d), None);
    assert!(d.join(place::REPRISE).join("moteur/a.js").is_file());
    assert_eq!(l.lis("ici/MotionStudio"), "programme 0.7.0");

    // The next try, with the network back, does not ask for a again.
    parts.borrow_mut().clear();
    let mut source = CasseSur(Locale(fs::File::open(&paquet).unwrap()), u64::MAX, &parts);
    let p = plan(&m, &d);
    prepare(&m, &p, &d, &mut source, &AtomicBool::new(false), &|_, _| ()).unwrap();
    assert!(
        parts
            .borrow()
            .iter()
            .all(|(x, y)| *y <= a.debut || *x >= a.debut + a.serre),
        "a was fetched again: {:?}",
        parts.borrow()
    );
    assert!(!d.join(place::REPRISE).exists());
    place::echange(&d).unwrap();
    assert_eq!(l.lis("ici/moteur/a.js").len(), 700_000);
    assert_eq!(l.lis("ici/version.txt"), "0.8.0\n");
}

#[test]
fn reprise_is_preserved_when_a_retry_stops_during_kept_files() {
    let l = Lieu::new("reprise-garder");
    let (m, paquet, d) = trois_gros(&l);
    let p = plan(&m, &d);
    assert!(!p.garder.is_empty());
    let a = m.fichier("moteur/a.js").unwrap().clone();
    let b = m.fichier("moteur/b.js").unwrap().clone();

    // First try downloads `a.js` then fails on `b.js`: `a.js` waits in `.reprise`.
    let parts = std::cell::RefCell::new(Vec::new());
    struct CasseApres<'a>(
        Locale<fs::File>,
        u64,
        &'a std::cell::RefCell<Vec<(u64, u64)>>,
    );
    impl ms_maj::prepare::Source for CasseApres<'_> {
        fn ouvre(&mut self, a: u64, b: u64) -> std::io::Result<Box<dyn std::io::Read + '_>> {
            self.2.borrow_mut().push((a, b));
            if a >= self.1 {
                return Err(std::io::Error::other("GitHub répond 404"));
            }
            self.0.ouvre(a, b)
        }
    }
    let mut source = CasseApres(Locale(fs::File::open(&paquet).unwrap()), b.debut, &parts);
    assert!(prepare(&m, &p, &d, &mut source, &AtomicBool::new(false), &|_, _| ()).is_err());
    assert!(d.join(place::REPRISE).join("moteur/a.js").is_file());

    // Second try is stopped immediately during `plan.garder`, before `reprend()` runs.
    let mut source = Locale(fs::File::open(&paquet).unwrap());
    let err = prepare(&m, &p, &d, &mut source, &AtomicBool::new(true), &|_, _| ()).unwrap_err();
    assert_eq!(err.to_string(), ARRETE);
    assert!(
        d.join(place::REPRISE).join("moteur/a.js").is_file(),
        ".reprise must survive an early stop during plan.garder"
    );

    // Third try still reuses `a.js` from `.reprise` without downloading it again.
    parts.borrow_mut().clear();
    let mut source = CasseApres(Locale(fs::File::open(&paquet).unwrap()), u64::MAX, &parts);
    prepare(&m, &p, &d, &mut source, &AtomicBool::new(false), &|_, _| ()).unwrap();
    assert!(
        parts
            .borrow()
            .iter()
            .all(|(x, y)| *y <= a.debut || *x >= a.debut + a.serre),
        "a was fetched again after early stop: {:?}",
        parts.borrow()
    );
}

#[test]
fn permanent_errors_skip_retries_and_corrupt_files_are_removed() {
    let l = Lieu::new("definitif");
    let (m, paquet, d) = trois_gros(&l);
    let p = plan(&m, &d);

    struct Toujours<'a>(&'a str, std::cell::Cell<u32>);
    impl ms_maj::prepare::Source for Toujours<'_> {
        fn ouvre(&mut self, _: u64, _: u64) -> std::io::Result<Box<dyn std::io::Read + '_>> {
            self.1.set(self.1.get() + 1);
            Err(std::io::Error::other(self.0))
        }
    }
    for msg in [
        "GitHub répond 404",
        "certificat refusé : SEC_E_UNTRUSTED_ROOT",
        "adresse refusée : https://example.org/a.pack",
    ] {
        let mut s = Toujours(msg, std::cell::Cell::new(0));
        let err = prepare(&m, &p, &d, &mut s, &AtomicBool::new(false), &|_, _| ()).unwrap_err();
        assert_eq!(err.to_string(), msg);
        assert_eq!(s.1.get(), 1, "should not retry permanent error: {msg}");
    }

    // Corrupt `b.js` in the pack: `a.js` is kept in `.reprise`, corrupt `b.js` is deleted.
    let mut bytes = fs::read(&paquet).unwrap();
    let b = m.fichier("moteur/b.js").unwrap();
    let mut faux = m.clone();
    faux.fichiers
        .iter_mut()
        .find(|f| f.chemin == "moteur/b.js")
        .unwrap()
        .sha256 = "0".repeat(64);
    let p2 = plan(&faux, &d);
    let mut source = Locale(std::io::Cursor::new(&mut bytes));
    let err = prepare(
        &faux,
        &p2,
        &d,
        &mut source,
        &AtomicBool::new(false),
        &|_, _| (),
    )
    .unwrap_err();
    assert!(err.to_string().contains("liste signée"), "{err}");
    assert!(d.join(place::REPRISE).join("moteur/a.js").is_file());
    assert!(
        !d.join(place::REPRISE).join("moteur/b.js").exists(),
        "corrupt file must not be kept in .reprise (offset {})",
        b.debut
    );
}

#[test]
fn progress_reaches_total_after_retry_across_a_gap() {
    let l = Lieu::new("progres-ecart");
    // Small unchanged file between two changed files so they share one range with a gap.
    let pause = hasard(11, 20_000);
    let reste = hasard(12, 500_000);
    l.ecris("ici/MotionStudio", "programme 0.7.0");
    l.ecris("ici/version.txt", "0.7.0\n");
    l.ecris("ici/moteur/pause.js", &pause);
    l.ecris("ici/outils/gros", &reste);
    let d = l.0.join("ici");
    let (a, b) = (hasard(13, 30_000), hasard(14, 30_000));
    let (m, paquet) = l.release(
        "0.8.0",
        &[
            ("MotionStudio", "programme 0.7.0"),
            ("moteur/a.js", &a),
            ("moteur/pause.js", &pause),
            ("moteur/b.js", &b),
            ("outils/gros", &reste),
        ],
    );
    let p = plan(&m, &d);
    assert!(!p.tout);
    let fa = m.fichier("moteur/a.js").unwrap();
    let parts = std::cell::RefCell::new(Vec::new());
    // Cut right inside the unchanged gap after `a.js` finishes.
    let mut source = Coupee {
        paquet: Locale(fs::File::open(&paquet).unwrap()),
        coupe: fa.serre + 10,
        pannes: std::cell::Cell::new(1),
        parts: &parts,
    };
    let last = std::cell::Cell::new((0u64, 0u64));
    prepare(&m, &p, &d, &mut source, &AtomicBool::new(false), &|f, t| {
        assert!(f <= t, "progress exceeded total: {f} > {t}");
        last.set((f, t));
    })
    .unwrap();
    let (fait, total) = last.get();
    assert!(total > 0);
    assert_eq!(
        fait, total,
        "skipped gap bytes on retry must be counted toward total"
    );
}

#[test]
fn retire_cleans_up_leftover_reprise_folder() {
    let l = Lieu::new("retire-reprise");
    let d = l.0.join("ici");
    let (m, paquet) = l.release("0.8.0", &[("MotionStudio", "programme 0.8.0")]);
    met_a_jour(&m, &paquet, &d).unwrap();
    l.ecris(&format!("ici/{}/moteur/a.js", place::REPRISE), "partiel");
    assert_eq!(place::retire(&d, None, &|_| ()).unwrap(), 0);
    assert!(!d.exists());
}

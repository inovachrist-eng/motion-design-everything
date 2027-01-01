//! The folder of the program: found, filled, replaced by a newer one, or taken away.
//!
//! Rule of this file: what the person put there is never erased, and a failure leaves the program that worked.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub(crate) fn faute(m: impl Into<String>) -> io::Error {
    io::Error::other(m.into())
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

pub const PROGRAMME: &str = "MotionStudio.exe";
pub const OUTIL: &str = "Desinstaller.exe";
/// Its first line is the version, the others are the files that were put there.
pub const LISTE: &str = "installation.txt";
/// The next version, made ready beside the one that runs.
pub const NEUF: &str = ".nouveau";
/// The former version, while the exchange lasts.
pub const VIEUX: &str = ".ancien";
/// What a download that stopped had already fetched and checked: the next try takes it back instead of
/// downloading it again. Outside `.nouveau`, which each try empties; never moved by the exchange.
pub const REPRISE: &str = ".reprise";
/// Files that were in the way and are not ours.
pub const GARDES: &str = "fichiers-gardes";
/// Marker kept while an updated version starts for the first time. Removed by [`valide_demarrage`];
/// if it is still present on the next startup, [`restaure_si_echec`] rolls back from `.ancien`.
pub const ESSAI: &str = ".essai-demarrage";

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
pub(crate) fn patiente<T>(f: impl Fn() -> io::Result<T>) -> io::Result<T> {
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

/// Exchanges `.nouveau` into `d`, keeping `.ancien` and writing [`.essai-demarrage`] until
/// [`valide_demarrage`] confirms the new binary boots cleanly.
pub fn echange_avec_secours(d: &Path) -> io::Result<usize> {
    let (neuf, vieux) = (d.join(NEUF), d.join(VIEUX));
    let avant = liste(d);
    let mut noms = haut(&neuf)?;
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
    let prev = version_de(&vieux).unwrap_or_default();
    fs::write(d.join(ESSAI), format!("0\n{prev}\n"))?;
    Ok(0)
}

/// Checks `.essai-demarrage` before the window opens:
/// - attempt `0` (first boot of a new version): bumps the marker to `1` and returns `Ok(false)` so the new binary gets a chance to reach [`valide_demarrage`].
/// - attempt `>= 1` (previous boot crashed before [`valide_demarrage`]): calls [`restaure_si_echec`] and returns `Ok(true)`.
pub fn marque_tentative_ou_restaure(d: &Path) -> io::Result<bool> {
    let marker = d.join(ESSAI);
    let vieux = d.join(VIEUX);
    if !marker.exists() || !vieux.is_dir() {
        return Ok(false);
    }
    let contenu = fs::read_to_string(&marker).unwrap_or_default();
    let mut lignes = contenu.lines();
    let premiere = lignes.next().unwrap_or_default().trim();
    if let Ok(attempts) = premiere.parse::<u32>() {
        if attempts == 0 {
            let reste = lignes.collect::<Vec<_>>().join("\n");
            let neuf = if reste.is_empty() {
                "1\n".to_owned()
            } else {
                format!("1\n{reste}\n")
            };
            fs::write(&marker, neuf)?;
            return Ok(false);
        }
        return restaure_si_echec(d);
    }
    // Legacy marker without a numeric attempt counter: give one boot attempt.
    fs::write(&marker, format!("1\n{contenu}"))?;
    Ok(false)
}

/// Marks the updated installation healthy: keeps foreign user files from `.ancien` and removes rollback backup.
pub fn valide_demarrage(d: &Path) -> io::Result<usize> {
    let marker = d.join(ESSAI);
    let vieux = d.join(VIEUX);
    let kept = if vieux.is_dir() {
        let avant = liste(&vieux);
        garde_les_autres(d, avant.as_ref())?
    } else {
        0
    };
    if marker.exists() {
        let _ = fs::remove_file(&marker);
    }
    Ok(kept)
}

/// Rolls back to `.ancien` when `.essai-demarrage` is still present (previous startup crashed before validation).
/// Returns `Ok(true)` when a rollback was performed.
pub fn restaure_si_echec(d: &Path) -> io::Result<bool> {
    let marker = d.join(ESSAI);
    let vieux = d.join(VIEUX);
    if !marker.exists() || !vieux.is_dir() {
        return Ok(false);
    }
    // Move current (broken) entries aside before restoring `.ancien`.
    let cassee = d.join(NEUF);
    if cassee.exists() {
        patiente(|| fs::remove_dir_all(&cassee))?;
    }
    fs::create_dir_all(&cassee)?;
    for n in haut(d)? {
        if matches!(n.as_str(), NEUF | VIEUX | REPRISE | GARDES | ESSAI) {
            continue;
        }
        deplace(&d.join(&n), &cassee.join(&n))?;
    }
    for n in haut(&vieux)? {
        deplace(&vieux.join(&n), &d.join(&n))?;
    }
    let _ = fs::remove_file(&marker);
    let _ = patiente(|| fs::remove_dir_all(&vieux));
    let _ = patiente(|| fs::remove_dir_all(&cassee));
    Ok(true)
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
    let reprise = d.join(REPRISE);
    if reprise.is_dir() {
        patiente(|| fs::remove_dir_all(&reprise))?;
    }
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
mod rollback_tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ms-maj-rb-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn rollback_restores_previous_version_on_unvalidated_startup() {
        let d = temp_dir("fail");
        fs::write(d.join(PROGRAMME), b"old-bin").unwrap();
        complete(&d, "0.7.7").unwrap();
        let neuf = prepare(&d).unwrap();
        fs::write(neuf.join(PROGRAMME), b"broken-bin").unwrap();
        complete(&neuf, "0.7.8").unwrap();

        echange_avec_secours(&d).unwrap();
        assert_eq!(version_de(&d).as_deref(), Some("0.7.8"));
        assert!(d.join(ESSAI).is_file());
        assert!(d.join(VIEUX).is_dir());

        // Simulate crash before valide_demarrage() -> next boot rolls back.
        assert!(restaure_si_echec(&d).unwrap());
        assert_eq!(version_de(&d).as_deref(), Some("0.7.7"));
        assert_eq!(fs::read(d.join(PROGRAMME)).unwrap(), b"old-bin");
        assert!(!d.join(ESSAI).exists());
        assert!(!d.join(VIEUX).exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn validated_startup_clears_rollback_marker_and_backup() {
        let d = temp_dir("ok");
        fs::write(d.join(PROGRAMME), b"old-bin").unwrap();
        complete(&d, "0.7.7").unwrap();
        let neuf = prepare(&d).unwrap();
        fs::write(neuf.join(PROGRAMME), b"good-bin").unwrap();
        complete(&neuf, "0.7.8").unwrap();

        echange_avec_secours(&d).unwrap();
        valide_demarrage(&d).unwrap();
        assert_eq!(version_de(&d).as_deref(), Some("0.7.8"));
        assert!(!d.join(ESSAI).exists());
        assert!(!d.join(VIEUX).exists());
        assert!(!restaure_si_echec(&d).unwrap());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn first_boot_marks_attempt_without_rollback_and_validate_clears_backup() {
        let d = temp_dir("first-boot-ok");
        fs::write(d.join(PROGRAMME), b"old-bin").unwrap();
        complete(&d, "0.7.7").unwrap();
        let neuf = prepare(&d).unwrap();
        fs::write(neuf.join(PROGRAMME), b"good-bin").unwrap();
        complete(&neuf, "0.7.8").unwrap();

        echange_avec_secours(&d).unwrap();
        assert!(!marque_tentative_ou_restaure(&d).unwrap());
        assert_eq!(version_de(&d).as_deref(), Some("0.7.8"));
        assert!(d.join(ESSAI).is_file());
        assert!(d.join(VIEUX).is_dir());

        valide_demarrage(&d).unwrap();
        assert_eq!(version_de(&d).as_deref(), Some("0.7.8"));
        assert!(!d.join(ESSAI).exists());
        assert!(!d.join(VIEUX).exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn second_boot_after_crash_restores_previous_version() {
        let d = temp_dir("second-boot-crash");
        fs::write(d.join(PROGRAMME), b"old-bin").unwrap();
        complete(&d, "0.7.7").unwrap();
        let neuf = prepare(&d).unwrap();
        fs::write(neuf.join(PROGRAMME), b"broken-bin").unwrap();
        complete(&neuf, "0.7.8").unwrap();

        echange_avec_secours(&d).unwrap();
        assert!(!marque_tentative_ou_restaure(&d).unwrap());
        assert_eq!(version_de(&d).as_deref(), Some("0.7.8"));

        // Simulated crash before valide_demarrage() -> second boot rolls back to .ancien.
        assert!(marque_tentative_ou_restaure(&d).unwrap());
        assert_eq!(version_de(&d).as_deref(), Some("0.7.7"));
        assert_eq!(fs::read(d.join(PROGRAMME)).unwrap(), b"old-bin");
        assert!(!d.join(ESSAI).exists());
        assert!(!d.join(VIEUX).exists());
        let _ = fs::remove_dir_all(&d);
    }
}

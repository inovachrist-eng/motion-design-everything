//! The last step: the version ready in `.nouveau` takes the place of the one that runs, then starts.
//!
//! Windows does not let a running program replace its own files: a helper does it once Motion Studio has
//! stopped. It is the `Desinstaller.exe` of the new version, copied out of the folder, with `--appliquer`.
//! Linux allows it: the program exchanges the folders itself, then a shell starts it again once it has left.

use crate::place;
use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

#[cfg(windows)]
pub fn lance_aide(dossier: &Path) -> io::Result<()> {
    use std::os::windows::process::CommandExt;
    let aide = dossier.join(place::NEUF).join(crate::offre::AIDE);
    let copie = std::env::temp_dir().join(format!(
        "MotionStudio-mise-a-jour-{}.exe",
        std::process::id()
    ));
    std::fs::copy(&aide, &copie)?;
    let mut c = Command::new(&copie);
    c.arg("--appliquer")
        .arg("--dossier")
        .arg(dossier)
        .arg("--relancer")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // It must outlive the program it closes. DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP, and out of its job when allowed.
    const LIBRE: u32 = 0x0000_0008 | 0x0000_0200;
    const HORS_DU_GROUPE: u32 = 0x0100_0000;
    if c.creation_flags(LIBRE | HORS_DU_GROUPE).spawn().is_ok() {
        return Ok(());
    }
    c.creation_flags(LIBRE).spawn().map(|_| ())
}

/// Puts the new version in place now, then starts it once this program has left. `args`: those it was started with.
#[cfg(unix)]
pub fn echange_et_relance(dossier: &Path, args: &[String]) -> io::Result<usize> {
    use std::os::unix::process::CommandExt;
    let gardes = place::echange_avec_secours(dossier).inspect_err(|_| place::abandonne(dossier))?;
    relance_apres(dossier, std::process::id(), args)
        .process_group(0)
        .spawn()?;
    Ok(gardes)
}

/// The shell that waits for the process `pid` to leave, then starts the program of `dossier` with `args`.
#[cfg(unix)]
fn relance_apres(dossier: &Path, pid: u32, args: &[String]) -> Command {
    let attend = r#"while kill -0 "$1" 2>/dev/null; do sleep 0.5; done; shift; exec "$@""#;
    let mut c = Command::new("sh");
    c.arg("-c")
        .arg(attend)
        .arg("motion-studio-relance")
        .arg(pid.to_string())
        .arg(dossier.join("MotionStudio"))
        .args(args)
        .current_dir(dossier)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    c
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    struct Lieu(PathBuf);
    impl Lieu {
        fn new(nom: &str) -> Self {
            let d = std::env::temp_dir().join(format!("ms-bascule é {nom} {}", std::process::id()));
            let _ = fs::remove_dir_all(&d);
            fs::create_dir_all(&d).unwrap();
            Self(d)
        }
        /// A version of the program, put there as the installer and the update do.
        fn version(&self, v: &str, fichiers: &[(&str, &str)]) {
            let neuf = place::prepare(&self.0).unwrap();
            for (n, m) in fichiers {
                let p = neuf.join(n);
                fs::create_dir_all(p.parent().unwrap()).unwrap();
                fs::write(p, m).unwrap();
            }
            place::complete(&neuf, v).unwrap();
        }
    }
    impl Drop for Lieu {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_ready_version_takes_the_place_of_the_one_that_runs_and_the_files_of_the_person_stay() {
        let l = Lieu::new("echange");
        let d = &l.0;
        l.version(
            "0.7.5",
            &[(place::PROGRAMME, "ancien"), ("moteur/a.js", "a")],
        );
        place::echange(d).unwrap();
        fs::write(d.join("note à moi.txt"), "précieux").unwrap();
        l.version("0.7.6", &[(place::PROGRAMME, "neuf"), ("moteur/b.js", "b")]);
        assert_eq!(crate::offre::prete(d).as_deref(), Some("0.7.6"));

        // The shell only waits for a process that never leaves here: the test checks what it would start.
        let gardes = place::echange(d).unwrap();
        assert_eq!(gardes, 0);
        assert_eq!(place::version_de(d).as_deref(), Some("0.7.6"));
        assert_eq!(
            fs::read_to_string(d.join(place::PROGRAMME)).unwrap(),
            "neuf"
        );
        assert!(!d.join("moteur/a.js").exists() && d.join("moteur/b.js").exists());
        assert_eq!(
            fs::read_to_string(d.join("note à moi.txt")).unwrap(),
            "précieux"
        );
        assert!(!d.join(place::NEUF).exists() && !d.join(place::VIEUX).exists());
        assert!(crate::offre::prete(d).is_none());
    }

    #[test]
    fn a_broken_or_missing_new_version_leaves_the_one_that_runs() {
        let l = Lieu::new("abime");
        let d = &l.0;
        l.version(
            "0.7.5",
            &[(place::PROGRAMME, "ancien"), ("moteur/a.js", "a")],
        );
        place::echange(d).unwrap();
        // Missing: nothing to exchange.
        assert!(echange_et_relance(d, &[]).is_err());
        assert_eq!(place::version_de(d).as_deref(), Some("0.7.5"));
        // Broken: a `.nouveau` that is a file and not a folder.
        fs::write(d.join(place::NEUF), "pas un dossier").unwrap();
        assert!(echange_et_relance(d, &[]).is_err());
        assert_eq!(
            fs::read_to_string(d.join(place::PROGRAMME)).unwrap(),
            "ancien"
        );
        assert_eq!(fs::read_to_string(d.join("moteur/a.js")).unwrap(), "a");
        assert!(!d.join(place::VIEUX).exists());
    }

    #[test]
    fn the_program_starts_again_with_its_arguments_once_the_old_one_has_left() {
        let l = Lieu::new("relance");
        let d = &l.0;
        let trace = d.join("trace.txt");
        let programme = d.join("MotionStudio");
        fs::write(
            &programme,
            format!("#!/bin/sh\necho \"$@\" > '{}'\n", trace.display()),
        )
        .unwrap();
        fs::set_permissions(&programme, fs::Permissions::from_mode(0o755)).unwrap();
        // A process that leaves at once stands for Motion Studio closing its window.
        let mut parti = Command::new("true").spawn().unwrap();
        let pid = parti.id();
        parti.wait().unwrap();
        let args = vec!["--open".to_owned(), "un film".to_owned()];
        let mut c = relance_apres(d, pid, &args).spawn().unwrap();
        c.wait().unwrap();
        let debut = Instant::now();
        while !trace.exists() && debut.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(fs::read_to_string(&trace).unwrap().trim(), "--open un film");
    }
}

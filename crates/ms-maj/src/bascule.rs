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
    let gardes = place::echange(dossier).inspect_err(|_| place::abandonne(dossier))?;
    let attend = r#"while kill -0 "$1" 2>/dev/null; do sleep 0.5; done; shift; exec "$@""#;
    Command::new("sh")
        .arg("-c")
        .arg(attend)
        .arg("motion-studio-relance")
        .arg(std::process::id().to_string())
        .arg(dossier.join("MotionStudio"))
        .args(args)
        .current_dir(dossier)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()?;
    Ok(gardes)
}

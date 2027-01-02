//! Words out of a voice, on this computer: whisper.cpp, fetched only when the person asks for it. Nothing is sent anywhere.

use crate::places::Places;
use ms_core::langue::l;
use std::path::{Path, PathBuf};

/// What the person has to fetch once, in millions of bytes, for the small model and for the better one.
pub const WEIGHS: [u32; 2] = [69, 200];

fn found(p: &Places) -> Option<(PathBuf, PathBuf)> {
    let dir = p.data.join("parole");
    let v: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.join("chemin.json")).ok()?).ok()?;
    let (exe, model) = (
        dir.join(v["programme"].as_str()?),
        dir.join(v["modele"].as_str()?),
    );
    (exe.is_file() && model.is_file()).then_some((exe, model))
}
pub fn ready(p: &Places) -> bool {
    found(p).is_some()
}

fn last_words(said: &[u8]) -> String {
    let t = String::from_utf8_lossy(said);
    t.trim()
        .lines()
        .last()
        .unwrap_or("?")
        .chars()
        .take(300)
        .collect()
}

pub async fn install(p: &Places, better: bool) -> Result<(), String> {
    let done = p
        .command("node")
        .args(["--experimental-strip-types", "--no-warnings"])
        .arg(p.engine.join("scripts/get-speech.mjs"))
        .arg("--to")
        .arg(p.data.join("parole"))
        .args(["--modele", if better { "moyen" } else { "petit" }])
        .kill_on_drop(true)
        .output()
        .await
        .map_err(|e| e.to_string())?;
    if done.status.success() {
        Ok(())
    } else {
        Err(last_words(&done.stderr))
    }
}

/// `wav`: 16 kHz, one voice. An empty answer: nothing was said.
pub async fn hear(p: &Places, wav: &Path, language: &str) -> Result<String, String> {
    let (exe, model) = found(p).ok_or_else(|| {
        l(
            "Le programme d’écoute n’est pas installé.",
            "The listening program is not installed.",
        )
        .to_owned()
    })?;
    let threads =
        std::thread::available_parallelism().map_or(1, |n| n.get().saturating_sub(1).max(1));
    let mut c = tokio::process::Command::new(&exe);
    #[cfg(windows)]
    c.creation_flags(0x0800_0000);
    let done = c
        .current_dir(exe.parent().unwrap_or(Path::new(".")))
        .arg("-m")
        .arg(&model)
        .args([
            "-l",
            language,
            "-nt",
            "-np",
            "-t",
            &threads.to_string(),
            "-f",
        ])
        .arg(wav)
        .kill_on_drop(true)
        .output()
        .await
        .map_err(|e| e.to_string())?;
    if !done.status.success() {
        return Err(last_words(&done.stderr));
    }
    Ok(clean(&String::from_utf8_lossy(&done.stdout)))
}

/// What it writes for a noise or a silence is between brackets: nobody said it.
fn clean(said: &str) -> String {
    let mut out = String::new();
    let mut inside = 0;
    for c in said.chars() {
        match c {
            '[' | '(' => inside += 1,
            ']' | ')' => inside = (inside - 1).max(0),
            c if inside == 0 => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_words_are_kept() {
        assert_eq!(
            super::clean(" Bonjour  à tous.\n [Musique]\n (rires) Oui."),
            "Bonjour à tous. Oui."
        );
        assert_eq!(super::clean("[BLANK_AUDIO]\n"), "");
    }
}

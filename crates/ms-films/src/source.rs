//! `film.mdsl` is the film: the person and the AIs write it, and nothing else. The `film.json` beside it is made here,
//! for the render engine alone. Nobody writes it, and nobody has to read it.

use ms_core::{dis, langue, CoreError};
use ms_mde_lang::scenes::{places, Place};
use ms_mde_lang::{compile_text, to_json, Lang, Output};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

pub use ms_mde_lang::scenes;

pub const FILM: &str = "film.mdsl";
/// What the program makes from it.
pub const MADE: &str = "film.json";
/// Beside the file it made, the program notes its sha256: a `film.json` that is not that one was written by someone else.
fn mark_of(made: &Path) -> PathBuf {
    let name = made.file_name().unwrap_or_default().to_string_lossy();
    made.with_file_name(format!(".{name}.sha256"))
}
fn sha(text: &str) -> String {
    hex::encode(Sha256::digest(text.as_bytes()))
}
/// Whether this `film.json` is one the program made: only its `.sha256` note proves it.
fn made_by_us(made: &Path, now: &str) -> bool {
    let now = now.trim_end();
    match std::fs::read_to_string(mark_of(made)) {
        Ok(mark) => mark.trim() == sha(now),
        Err(_) => now.is_empty(),
    }
}
/// A new name for a film.json written by someone else: `film.old-20261230-111900.json`, `-2`, `-3`… if it is taken.
/// Nothing reads it, and it is never lost nor written over.
fn keep_aside(made: &Path) -> std::io::Result<PathBuf> {
    let stem = made.file_name().unwrap_or_default().to_string_lossy();
    let stem = stem.strip_suffix(".json").unwrap_or(&stem).to_string();
    let when: String = ms_core::now_utc_iso()
        .chars()
        .take(19)
        .filter(|c| c.is_ascii_digit() || *c == 'T')
        .map(|c| if c == 'T' { '-' } else { c })
        .collect();
    for n in 1..1000 {
        let more = if n == 1 {
            String::new()
        } else {
            format!("-{n}")
        };
        let to = made.with_file_name(format!("{stem}.old-{when}{more}.json"));
        // Created only if it is not there: two copies kept the same second never meet.
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&to)
        {
            Ok(_) => {
                std::fs::copy(made, &to)?;
                return Ok(to);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::other("no free name"))
}

/// What stops a film from being read, at its place in the text.
#[derive(Clone, Debug, PartialEq)]
pub struct Fault {
    pub file: String,
    pub line: usize,
    pub col: usize,
    pub words: String,
}

/// A text and the film it gives.
pub struct Script {
    pub text: String,
    /// What could be read, even when there are faults.
    pub film: Value,
    pub places: Vec<Place>,
    pub faults: Vec<Fault>,
    made: String,
    out: Output,
}

fn lang() -> Lang {
    if langue::anglais() {
        Lang::En
    } else {
        Lang::Fr
    }
}

/// Written in the language, and not the promises of a film.
pub fn is_film(p: &Path) -> bool {
    let name = p.file_name().unwrap_or_default().to_string_lossy();
    let name = name.to_lowercase();
    name.ends_with(".mdsl") && !name.ends_with(".promises.mdsl")
}

/// The file the program makes for the engine: `film.json` for `film.mdsl`, `essai.film.json` for `essai.mdsl`.
pub fn made_file(film: &Path) -> PathBuf {
    match film.file_stem().unwrap_or_default().to_string_lossy() {
        n if n.eq_ignore_ascii_case("film") => film.with_file_name(MADE),
        n => film.with_file_name(format!("{n}.{MADE}")),
    }
}
/// Whether this name is a file made or kept by the program: `film.json`, `<name>.film.json`,
/// `.film.json.sha256`, `.<name>.film.json.sha256`, `film.old-*.json`, `<name>.film.old-*.json`,
/// case-insensitively and ignoring directory prefixes, Windows `:stream` ADS suffixes, and trailing spaces/dots.
pub fn is_made(name: &str) -> bool {
    let n = name
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(name)
        .split(':')
        .next()
        .unwrap_or("")
        .trim_end_matches([' ', '.'])
        .to_ascii_lowercase();
    if n == MADE || n.ends_with(&format!(".{MADE}")) {
        return true;
    }
    if n == format!(".{MADE}.sha256")
        || (n.starts_with('.') && n.ends_with(&format!(".{MADE}.sha256")))
    {
        return true;
    }
    if let Some(rest) = n.strip_prefix("film.old-") {
        return rest.ends_with(".json");
    }
    if let Some(idx) = n.find(".film.old-") {
        return idx > 0 && n[idx + ".film.old-".len()..].ends_with(".json");
    }
    false
}

/// The first text of a project.
pub fn first(title: &str) -> String {
    let title = title.replace('\\', "\\\\").replace('"', "\\\"");
    dis!(
        "mde 5\ntitle \"{title}\"\n\n// Les plans s'écrivent ici, l'un après l'autre : scene street \"La rue\" 4s {{ … }}\n",
        "mde 5\ntitle \"{title}\"\n\n// The scenes are written here, one after the other: scene street \"The street\" 4s {{ … }}\n"
    )
}

/// Why this folder has no film to read.
pub fn missing(dir: &Path) -> String {
    if dir.join(MADE).is_file() {
        l(
            "Ce film est écrit en JSON, que Motion Studio ne lit plus. Un film s'écrit dans film.mdsl.",
            "This film is written in JSON, which Motion Studio no longer reads. A film is written in film.mdsl.",
        )
    } else {
        l(
            "Ce projet n'a pas encore de film.mdsl.",
            "This project has no film.mdsl yet.",
        )
    }
}
fn l(french: &str, english: &str) -> String {
    langue::l(french, english).to_owned()
}

impl Script {
    /// Compiles a text as if it were written in this file. The faults are said, never thrown.
    pub fn of(text: String, file: &Path) -> Self {
        let out = compile_text(&text, file);
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        let made = to_json(&out.value, false);
        let lang = lang();
        Self {
            film: serde_json::from_str(&made).unwrap_or_default(),
            places: places(&text, &name, &out),
            faults: out
                .diags
                .iter()
                .filter(|d| d.is_error())
                .map(|d| Fault {
                    file: d.file.clone(),
                    line: d.line as usize,
                    col: d.col as usize,
                    words: match &d.aide {
                        Some(a) => format!("{}. {}", lang.say(&d.message), lang.say(a)),
                        None => lang.say(&d.message),
                    },
                })
                .collect(),
            made,
            out,
            text,
        }
    }
    /// Compiles a file without re-lexing `scenes::places()` or parsing its JSON back into `Value`.
    pub fn open_for_compile(file: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(file).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => missing(file.parent().unwrap_or(file)),
            _ => format!("{} : {e}", file.display()),
        })?;
        let out = compile_text(&text, file);
        let made = to_json(&out.value, false);
        let lang = lang();
        Ok(Self {
            film: Value::Null,
            places: Vec::new(),
            faults: out
                .diags
                .iter()
                .filter(|d| d.is_error())
                .map(|d| Fault {
                    file: d.file.clone(),
                    line: d.line as usize,
                    col: d.col as usize,
                    words: match &d.aide {
                        Some(a) => format!("{}. {}", lang.say(&d.message), lang.say(a)),
                        None => lang.say(&d.message),
                    },
                })
                .collect(),
            made,
            out,
            text,
        })
    }
    pub fn open(file: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(file).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => missing(file.parent().unwrap_or(file)),
            _ => format!("{} : {e}", file.display()),
        })?;
        Ok(Self::of(text, file))
    }
    /// What the language gave, with its warnings and its checks.
    pub fn output(&self) -> &Output {
        &self.out
    }
    /// The faults in a few lines, for the one who must correct them.
    pub fn said(&self) -> Option<String> {
        let one = |f: &Fault| format!("- {}:{}:{} : {}", f.file, f.line, f.col, f.words);
        let all: Vec<String> = self.faults.iter().take(12).map(one).collect();
        (!all.is_empty()).then(|| all.join("\n"))
    }
    /// The line of the text that wrote this part of the film: `$.scenes[0].layers[1]` gives `film.mdsl:12:3`.
    pub fn line_of(&self, path: &str) -> Option<&str> {
        self.out
            .locate(path.trim_start_matches('$').trim_start_matches('.'))
    }
    /// Writes the film, then what the engine reads. A film with a fault is never written.
    pub fn write(&self, file: &Path) -> Result<PathBuf, String> {
        if let Some(said) = self.said() {
            return Err(said);
        }
        let part = file.with_extension("mdsl.part");
        std::fs::write(&part, &self.text)
            .and_then(|()| std::fs::rename(&part, file))
            .map_err(|e| format!("{} : {e}", file.display()))?;
        self.make(file)
    }
    /// The file the engine reads, made again only when the film gives another one.
    pub fn make(&self, file: &Path) -> Result<PathBuf, String> {
        if let Some(said) = self.said() {
            return Err(said);
        }
        let to = made_file(file);
        let mark = mark_of(&to);
        let io = |e: std::io::Error| format!("{} : {e}", to.display());
        let now = std::fs::read_to_string(&to).unwrap_or_default();
        if now.trim_end() == self.made {
            if !mark.exists() {
                std::fs::write(&mark, sha(&self.made)).map_err(io)?;
            }
            return Ok(to);
        }
        // Not the one the program made last: a film of someone, kept aside before anything is written.
        if to.exists() && !made_by_us(&to, &now) {
            keep_aside(&to).map_err(io)?;
        }
        std::fs::write(&to, format!("{}\n", self.made)).map_err(io)?;
        std::fs::write(&mark, sha(&self.made)).map_err(io)?;
        Ok(to)
    }
}

/// A new project has a film.mdsl, still without a scene: there is nothing to draw.
pub fn drawable(film: &Path) -> Result<(), CoreError> {
    let script = Script::open(film).map_err(CoreError::Validation)?;
    match script.said() {
        Some(said) => Err(CoreError::Validation(said)),
        None if script.film["scenes"].as_array().is_none_or(Vec::is_empty) => {
            Err(CoreError::Validation(l(
                "Ce film n'a pas encore de plan : écris le premier dans film.mdsl.",
                "This film has no scene yet: write the first one in film.mdsl.",
            )))
        }
        None => Ok(()),
    }
}

/// The file the engine reads for this film, up to date.
pub fn make(film: &Path) -> Result<PathBuf, CoreError> {
    if !is_film(film) {
        return Err(CoreError::Validation(missing(
            film.parent().unwrap_or(film),
        )));
    }
    Script::open(film)
        .and_then(|s| s.make(film))
        .map_err(CoreError::Validation)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder() -> PathBuf {
        let d = std::env::temp_dir().join(format!("source-{}", ms_core::new_id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn the_film_is_written_then_what_the_engine_reads() {
        let d = folder();
        let film = d.join(FILM);
        let made = Script::of("mde 5\nscene a \"Un\" 2s".into(), &film)
            .write(&film)
            .unwrap();
        assert_eq!(made, d.join("film.json"));
        let v: Value = serde_json::from_slice(&std::fs::read(&made).unwrap()).unwrap();
        assert_eq!(
            (&v["$schema"], &v["scenes"][0]["durationSec"]),
            (&"mde/v5".into(), &2.into())
        );
        // Made again only when it changes.
        let when = made.metadata().unwrap().modified().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        make(&film).unwrap();
        assert_eq!(made.metadata().unwrap().modified().unwrap(), when);
        // A fault writes nothing, and says its line.
        let bad = Script::of("mde 5\nscene a 2s\nfps: 30".into(), &film);
        let said = bad.write(&film).unwrap_err();
        assert!(said.starts_with("- film.mdsl:3:"), "{said}");
        assert!(std::fs::read_to_string(&film).unwrap().contains("Un"));
        assert_eq!(made_file(&d.join("essai.mdsl")), d.join("essai.film.json"));
        for made_name in [
            "film.json",
            "essai.film.json",
            "film.old-20261230-111900.json",
            "film.old-20261230-111900-2.json",
            "essai.film.old-20261230-111900.json",
            ".film.json.sha256",
            ".essai.film.json.sha256",
        ] {
            assert!(is_made(made_name), "expected is_made({made_name}) = true");
        }
        for user_name in ["film.mdsl", "data.json", "notes.old-2026.json"] {
            assert!(!is_made(user_name), "expected is_made({user_name}) = false");
        }
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_film_from_before_is_kept_aside_and_never_read() {
        let d = folder();
        let old = "{\n  \"title\": \"À moi\",\n  \"scenes\": []\n}\n";
        std::fs::write(d.join(MADE), old).unwrap();
        assert!(make(&d.join(MADE))
            .unwrap_err()
            .to_string()
            .contains("JSON"));
        assert!(make(&d.join(FILM))
            .unwrap_err()
            .to_string()
            .contains("JSON"));
        std::fs::write(d.join(FILM), first("Le \"neuf\"")).unwrap();
        make(&d.join(FILM)).unwrap();
        assert_eq!(kept(&d), vec![old.to_string()]);
        let s = Script::open(&d.join(FILM)).unwrap();
        assert_eq!(s.film["title"], "Le \"neuf\"");
        std::fs::remove_dir_all(d).unwrap();
    }

    /// The film.json kept aside, oldest first.
    fn kept(d: &Path) -> Vec<String> {
        let mut names: Vec<PathBuf> = std::fs::read_dir(d)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| {
                p.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("film.old-")
            })
            .collect();
        names.sort_by_key(|p| (p.to_string_lossy().len(), p.clone()));
        names
            .iter()
            .map(|p| std::fs::read_to_string(p).unwrap())
            .collect()
    }

    #[test]
    fn a_film_json_of_someone_is_never_written_over() {
        let d = folder();
        let film = d.join(FILM);
        std::fs::write(&film, first("Un")).unwrap();
        make(&film).unwrap();
        assert!(
            kept(&d).is_empty(),
            "the program's own file is not kept aside"
        );
        // Someone writes a film.json on one line, then on several, then again: each one is kept, none is lost.
        let one = "{\"title\":\"À la main\",\"scenes\":[]}";
        let two = "{\n  \"title\": \"Encore\"\n}\n";
        for (i, by_hand) in [one, two, one].iter().enumerate() {
            std::fs::write(d.join(MADE), by_hand).unwrap();
            std::fs::write(&film, first(&format!("Version {i}"))).unwrap();
            make(&film).unwrap();
        }
        assert_eq!(
            kept(&d),
            vec![one.to_string(), two.to_string(), one.to_string()]
        );
        // What the program made after them is its own again: changing the film keeps nothing more.
        std::fs::write(&film, first("Fin")).unwrap();
        make(&film).unwrap();
        assert_eq!(kept(&d).len(), 3);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_one_line_film_json_without_its_note_is_kept_aside() {
        let d = folder();
        let film = d.join(FILM);
        let by_hand = "{\"$schema\":\"mde/v5\",\"title\":\"Hand\",\"scenes\":[]}";
        std::fs::write(d.join(MADE), by_hand).unwrap();
        std::fs::write(&film, first("Deux")).unwrap();
        make(&film).unwrap();
        assert_eq!(kept(&d), vec![by_hand.to_string()]);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn made_files_are_recognized_case_insensitively_with_windows_suffixes() {
        for yes in [
            "film.json",
            "FILM.JSON",
            "film.json.",
            "film.json ",
            "film.json:stream",
            "essai.film.json",
            "ESSAI.FILM.JSON.",
            "film.old-20261230-111900.json",
            "film.old-20261230-111900-2.json",
            "essai.film.old-1.json",
            ".film.json.sha256",
            ".essai.film.json.sha256",
            ".FILM.JSON.SHA256.",
            "scenes/../film.json",
        ] {
            assert!(is_made(yes), "expected program file: {yes}");
        }
        for no in [
            "donnees/ventes.json",
            "film.mdsl",
            "reglages.json",
            "other.json",
            "film.promises.mdsl",
            "notes.txt",
        ] {
            assert!(!is_made(no), "expected non-program file: {no}");
        }
    }
}

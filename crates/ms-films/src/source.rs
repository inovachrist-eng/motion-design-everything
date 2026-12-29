//! `film.mdsl` is the film: the person and the AIs write it, and nothing else. The `film.json` beside it is made here,
//! for the render engine alone. Nobody writes it, and nobody has to read it.

use ms_core::{dis, langue, CoreError};
use ms_mde_lang::scenes::{places, Place};
use ms_mde_lang::{compile_text, to_json, Lang, Output};
use serde_json::Value;
use std::path::{Path, PathBuf};

pub use ms_mde_lang::scenes;

pub const FILM: &str = "film.mdsl";
/// What the program makes from it.
pub const MADE: &str = "film.json";
/// Where a film written in JSON before this rule is kept: nothing reads it, and it is never lost.
const OLD: &str = "film.ancien.json";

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
/// Whether this name is one of those files.
pub fn is_made(name: &str) -> bool {
    name == MADE || name.ends_with(&format!(".{MADE}"))
}

/// The first text of a project.
pub fn first(title: &str) -> String {
    let title = title.replace('\\', "\\\\").replace('"', "\\\"");
    dis!(
        "mde 5\ntitle \"{title}\"\n\n// Les plans s'écrivent ici, l'un après l'autre : scene rue \"La rue\" 4s {{ … }}\n",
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
        let now = std::fs::read_to_string(&to).unwrap_or_default();
        if now.trim_end() == self.made {
            return Ok(to);
        }
        let io = |e: std::io::Error| format!("{} : {e}", to.display());
        // The program writes it on one line. Written otherwise, it is a film of the person from before: kept aside.
        let old = to.with_file_name(OLD);
        if now.trim_end().contains('\n') && !old.exists() {
            std::fs::rename(&to, &old).map_err(io)?;
        }
        std::fs::write(&to, format!("{}\n", self.made)).map_err(io)?;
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
        assert!(is_made("essai.film.json") && !is_made("film.ancien.json"));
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
        assert_eq!(std::fs::read_to_string(d.join(OLD)).unwrap(), old);
        let s = Script::open(&d.join(FILM)).unwrap();
        assert_eq!(s.film["title"], "Le \"neuf\"");
        std::fs::remove_dir_all(d).unwrap();
    }
}

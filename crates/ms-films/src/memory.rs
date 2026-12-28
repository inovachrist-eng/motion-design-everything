//! What the projects themselves teach. Nobody has to write it: each folder is read again, and what
//! was made by hand there, what it took from elsewhere and what was looked for in vain are kept.

use crate::library::{list_dir, name_of, scenes_of, Entry};
use crate::types::AtelierKind;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const CODE: [&str; 9] = [
    "ts", "tsx", "js", "jsx", "mjs", "py", "wgsl", "glsl", "html",
];
/// Drafts, media and copies: nothing there was made for this film alone.
const ELSEWHERE: [&str; 14] = [
    "atelier",
    "node_modules",
    "tmp",
    "cache",
    "sources",
    "media",
    "medias",
    "assets",
    "sorties",
    "renders",
    "output",
    "preview",
    "previews",
    "essais",
];
/// Under this size there is nothing to learn from a file.
const LEAST: u64 = 600;
const MOST: u64 = 400_000;
const PIECES: usize = 10;

/// A file written by hand for a film, that another film could start from.
#[derive(Debug, Clone)]
pub(crate) struct Piece {
    pub id: String,
    pub kind: AtelierKind,
    pub name: String,
    pub summary: String,
    pub body: String,
    /// The techniques its code shows.
    pub words: Vec<String>,
    pub ms: u64,
    /// The file and all it imports, by their place in the project.
    pub files: Vec<PathBuf>,
    /// Other pieces and items it relies on.
    pub links: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct Lived {
    pub id: String,
    pub title: String,
    pub dir: PathBuf,
    pub ms: u64,
    pub has_video: bool,
    /// Items of the atelier that the film really shows.
    pub used: BTreeSet<String>,
    pub made: Vec<Piece>,
}

fn has_ext(p: &Path, list: &[&str]) -> bool {
    p.extension()
        .is_some_and(|e| list.iter().any(|l| e.eq_ignore_ascii_case(l)))
}

fn code_of(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    for p in list_dir(dir) {
        let n = name_of(&p);
        if n.starts_with('.') {
            continue;
        }
        if p.is_dir() {
            if depth > 0 && !ELSEWHERE.contains(&n.to_lowercase().as_str()) {
                code_of(&p, depth - 1, out);
            }
        } else if has_ext(&p, &CODE) && p.metadata().is_ok_and(|m| (LEAST..MOST).contains(&m.len()))
        {
            out.push(p);
        }
    }
}

/// Local files named by `from './x.ts'` or `import './x.ts'`.
fn imports_of(file: &Path, text: &str) -> Vec<PathBuf> {
    let home = file.parent().unwrap_or(Path::new(""));
    text.split(['\'', '"'])
        .filter(|s| (s.starts_with("./") || s.starts_with("../")) && s.len() < 200)
        .map(|s| home.join(s).components().fold(PathBuf::new(), flatten))
        .filter(|p| p.is_file())
        .collect()
}

fn flatten(mut out: PathBuf, c: std::path::Component) -> PathBuf {
    match c {
        std::path::Component::ParentDir => {
            out.pop();
        }
        std::path::Component::CurDir => {}
        c => out.push(c),
    }
    out
}

/// The words written in the code, one paragraph for each group of lines: they say what it is for,
/// the code itself does not.
fn comments_of(text: &str) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    let mut out = String::new();
    let mut size = 0;
    for line in text.lines().map(str::trim) {
        let said = ["/**", "//!", "//", "/*", "* ", "\"\"\"", "# "]
            .iter()
            .find_map(|m| line.strip_prefix(m));
        if let Some(said) = said {
            let said = said.trim_matches(|c| "*/-=\" ".contains(c));
            size += said.len();
            out += said;
            out.push(' ');
        }
        if (said.is_none() || line.ends_with("*/")) && !out.trim().is_empty() {
            all.push(std::mem::take(&mut out).trim().to_owned());
        }
        if size > 3000 {
            break;
        }
    }
    all.push(out.trim().to_owned());
    all.retain(|p| !p.is_empty());
    all
}

fn cut(text: &str, most: usize) -> String {
    if text.chars().count() <= most {
        return text.to_owned();
    }
    let kept: String = text.chars().take(most).collect();
    let end = kept.rfind(' ').unwrap_or(kept.len());
    format!("{}…", &kept[..end])
}

fn capital(name: &str) -> String {
    let text = name.replace(['-', '_', '.'], " ");
    let mut c = text.chars();
    c.next()
        .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
        .unwrap_or_default()
}

fn modified(p: &Path) -> u64 {
    p.metadata()
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_millis() as u64)
}

/// What one project lived. A folder with videos alone taught nothing.
/// `twin`: another project has the same title, so the folder tells them apart.
pub(crate) fn lived(e: &Entry, twin: bool) -> Option<Lived> {
    let film = e
        .project
        .as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok());
    let vision = std::fs::read_to_string(e.dir.join("VISION.md")).ok();
    if film.is_none() && vision.is_none() {
        return None;
    }
    let film = film.unwrap_or_default();
    let slug = if twin {
        ms_core::slugify(&format!("{} {}", e.film.title, e.film.folder))
    } else {
        ms_core::slugify(&e.film.title)
    };
    let mut files = Vec::new();
    code_of(&e.dir, 2, &mut files);
    let texts: Vec<(PathBuf, String)> = files
        .into_iter()
        .filter_map(|p| Some((p.clone(), std::fs::read_to_string(p).ok()?)))
        .collect();

    let used = list_dir(&e.dir.join("atelier"))
        .iter()
        .filter(|p| p.is_dir())
        .map(|p| name_of(p))
        .filter(|id| {
            film.contains(&format!("\"{id}\""))
                || texts
                    .iter()
                    .any(|(_, t)| t.contains(&format!("atelier/{id}/")))
        })
        .collect();

    // What the film is about helps to find what was made for it.
    let scenes: Vec<String> = serde_json::from_str(film.trim_start_matches('\u{feff}'))
        .map(|v| scenes_of(&v).into_iter().map(|s| s.title).collect())
        .unwrap_or_default();
    let about = cut(
        &format!("{} {}", vision.unwrap_or_default(), scenes.join(". ")),
        2400,
    );
    let id_of = |p: &Path| {
        let stem = p.file_stem().unwrap_or_default().to_string_lossy();
        ms_core::slugify(&format!("{slug} {stem}"))
    };
    let mut largest: Vec<&(PathBuf, String)> = texts.iter().collect();
    largest.sort_by_key(|(_, t)| std::cmp::Reverse(t.len()));
    largest.truncate(PIECES);
    let kept: BTreeSet<String> = largest.iter().map(|(p, _)| id_of(p)).collect();

    let made = largest
        .iter()
        .map(|(p, text)| {
            let mut files = vec![p.clone()];
            let mut links = BTreeSet::new();
            let mut words = BTreeSet::new();
            let mut at = 0;
            while at < files.len() && files.len() < 40 {
                let text = std::fs::read_to_string(&files[at]).unwrap_or_default();
                // What comes from the atelier is known there already.
                if !files[at].starts_with(e.dir.join("atelier")) {
                    words.extend(techniques_of(&text));
                }
                for i in imports_of(&files[at], &text) {
                    if i.starts_with(&e.dir) && !files.contains(&i) {
                        let place = i.strip_prefix(&e.dir).unwrap_or(&i);
                        let mut parts = place.components().map(|c| c.as_os_str().to_string_lossy());
                        if parts.next().is_some_and(|c| c == "atelier") {
                            links.extend(parts.next().map(|c| c.into_owned()));
                        } else if kept.contains(&id_of(&i)) {
                            links.insert(id_of(&i));
                        }
                        files.push(i);
                    }
                }
                at += 1;
            }
            let said = comments_of(text);
            let first = said
                .iter()
                .map(|p| p.split(". ").next().unwrap_or_default().trim())
                .find(|p| p.chars().count() > 20);
            let made_for = format!("Écrit à la main pour « {} »", e.film.title);
            let scene = has_ext(p, &["tsx", "jsx"]) && text.contains("export default");
            Piece {
                id: id_of(p),
                kind: if scene {
                    AtelierKind::Composant
                } else {
                    AtelierKind::Script
                },
                name: capital(&p.file_stem().unwrap_or_default().to_string_lossy()),
                summary: first.map_or(made_for, |p| cut(p, 200)),
                body: format!("{}\n\n{about}", said.join(" ")),
                words: words.into_iter().map(str::to_owned).collect(),
                ms: modified(p),
                files,
                links: links.into_iter().collect(),
            }
        })
        .collect();
    Some(Lived {
        id: e.film.id.clone(),
        title: e.film.title.clone(),
        dir: e.dir.clone(),
        ms: e.film.updated_ms,
        has_video: !e.videos.is_empty(),
        used,
        made,
    })
}

/// How sure a tie is after `times` films where both served: 0.2, 0.36, 0.49…
pub(crate) fn bond(times: u32) -> f64 {
    1.0 - 0.8_f64.powi(times as i32)
}

/// What is seen in the code and said nowhere: particles, masks, depth.
fn techniques_of(text: &str) -> BTreeSet<&'static str> {
    let text = text.to_lowercase();
    include_str!("techniques.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once(' '))
        .filter(|(sign, _)| text.contains(&sign.replace('_', " ")) || text.contains(sign))
        .flat_map(|(_, words)| words.split(' '))
        .collect()
}

/// One line for each idea: a word in French or in English leads to the same place.
const SAME: &str = include_str!("mots.txt");

/// The word that stands for all those that mean the same.
pub(crate) fn meaning(word: &str) -> Option<&'static str> {
    use std::collections::HashMap;
    use std::sync::OnceLock;
    static ALL: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    ALL.get_or_init(|| {
        SAME.lines()
            .filter(|l| !l.starts_with('#'))
            .flat_map(|l| {
                let first = l.split_whitespace().next().unwrap_or_default();
                l.split_whitespace().map(move |w| (w, first))
            })
            .collect()
    })
    .get(word)
    .copied()
}

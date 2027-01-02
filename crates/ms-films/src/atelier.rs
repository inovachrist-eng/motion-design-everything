//! The long memory of the projects of a person. It starts empty and fills from the work itself:
//! what was made by hand in a project is seen (`memory.rs`), what served twice is tied more tightly,
//! what was looked for in vain is remembered. What comes with the program is a library beside it:
//! it is found by the same search, and only its uses are written here.
//!
//! An item kept on purpose is a folder with a note `<id>.md`, whose `[[links]]`
//! make the graph: Obsidian opens it as it is. The files are the only truth, nothing is in the database.
//!
//! Nothing is deleted here. What no longer serves fades: it is found less, then proposed for the
//! archive. What a living item needs stays alive with it.

use crate::library::{list_dir, name_of, Library, Scan};
use crate::memory::{bond, lived, meaning, Lived};
use crate::types::*;
use ms_core::CoreError;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

const JOURNAL: &str = "journal.jsonl";
const STUDIO_STATE: &str = "studio-state.json";
const STUDIO_STATE_TMP: &str = "studio-state.json.tmp";
const VERSIONS: &str = "versions";
const MAX_FILES: usize = 60;
const MAX_BYTES: u64 = 64 << 20;
const DAY_MS: f64 = 86_400_000.0;
/// Words that say nothing about what is looked for.
const EMPTY_WORDS: [&str; 52] = [
    "avec",
    "pour",
    "dans",
    "une",
    "des",
    "les",
    "sur",
    "qui",
    "que",
    "est",
    "aux",
    "par",
    "pas",
    "plus",
    "the",
    "and",
    "for",
    "with",
    "from",
    "video",
    "film",
    "fais",
    "faire",
    "moi",
    "son",
    "ses",
    "mon",
    "mes",
    "montrer",
    "montre",
    "fait",
    "creer",
    "mettre",
    "voir",
    "avoir",
    "veux",
    "afficher",
    "presenter",
    // How long it lasts says nothing about what it shows.
    "seconde",
    "second",
    "minute",
    "duree",
    "court",
    "courte",
    "show",
    "into",
    "this",
    "that",
    "too",
    "over",
    "its",
    "cette",
];
/// What the person's memory says of items it does not hold: their uses, their rest.
const USES: &str = "usages";
/// Looked for in vain, one line each.
const GAPS: &str = "manques.jsonl";
/// Copies of the library that former versions put in the memory. Kept, out of the way.
const FORMER: &str = ".anciens";
/// Under this, only a common word brought it.
const NEAR: f64 = 0.25;
/// From here on, it is worth proposing without being asked.
const SURE: f64 = 0.8;
const SAID: &str = "mots : ";
/// A long demand is not worse than a short one: beyond this many words, more words cost nothing.
const ENOUGH_WORDS: usize = 5;

fn default_active_tab() -> String {
    "objets".into()
}
fn default_preview_mode() -> String {
    "auto".into()
}

/// Persisted UI state of the Studio view (stored atomically in `studio-state.json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StudioViewState {
    #[serde(default = "default_active_tab")]
    pub active_tab: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_item_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_project_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_style_id: Option<String>,
    #[serde(default = "default_preview_mode")]
    pub preview_mode: String,
    #[serde(default)]
    pub show_details: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_study_path: Option<String>,
    #[serde(default)]
    pub updated_at_ms: u64,
}

impl Default for StudioViewState {
    fn default() -> Self {
        Self {
            active_tab: default_active_tab(),
            selected_item_id: None,
            selected_project_id: None,
            active_style_id: None,
            preview_mode: default_preview_mode(),
            show_details: false,
            last_study_path: None,
            updated_at_ms: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Line {
    ms: u64,
    act: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    project: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    note: Option<String>,
}

#[derive(Debug, Clone)]
struct Item {
    card: AtelierCard,
    dir: PathBuf,
    body: String,
    journal: Vec<Line>,
    /// Life without the help of the items that rely on it.
    own: f64,
    from: Source,
}

#[derive(Debug, Clone, PartialEq)]
enum Source {
    /// Kept in the memory of the person.
    Kept,
    /// In the library of the program: never written there.
    Given,
    /// Made by hand in a project, with the files it needs.
    Seen(Vec<PathBuf>),
}

impl Item {
    /// Each file, and its place in a project that takes it.
    fn files(&self) -> Vec<(PathBuf, String)> {
        match &self.from {
            Source::Seen(files) => files
                .iter()
                .map(|p| (p.clone(), relative(&self.dir, p)))
                .collect(),
            _ => files_of(&self.dir)
                .into_iter()
                .map(|p| (p.clone(), relative(&self.dir, &p)))
                .collect(),
        }
    }
}

fn dir_stamp(root: &Path) -> u64 {
    fn walk(dir: &Path, depth: u8, acc: &mut u64) {
        if depth == 0 {
            return;
        }
        for p in list_dir(dir) {
            if let Ok(m) = p.metadata() {
                let ns = m
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map_or(0, |d| d.as_nanos() as u64);
                *acc = acc.wrapping_add(ns.wrapping_mul(31).wrapping_add(m.len()));
                if m.is_dir() {
                    walk(&p, depth - 1, acc);
                }
            }
        }
    }
    let mut sum = 0u64;
    walk(root, 3, &mut sum);
    sum
}

struct CachedMind {
    root_stamp: u64,
    films_ptr: usize,
    mind: Arc<Mind>,
}

#[derive(Clone)]
pub struct Atelier {
    root: PathBuf,
    /// What comes with the program.
    given: PathBuf,
    library: Library,
    writing: Arc<Mutex<()>>,
    /// What the projects lived, from their last reading.
    films: Arc<Mutex<Films>>,
    /// Cached in-memory mind graph, invalidated on mutations or root/films changes.
    cache: Arc<RwLock<Option<CachedMind>>>,
}

/// The scan that was read, and what the projects of that scan lived.
type Films = (Option<Scan>, Arc<Vec<Lived>>);

/// Every item, and how much each pair served together.
struct Mind {
    items: BTreeMap<String, Item>,
    bonds: BTreeMap<(String, String), f64>,
}

impl Mind {
    fn force(&self, a: &str, b: &str) -> f64 {
        let key = if a < b { (a, b) } else { (b, a) };
        let learnt = self.bonds.get(&(key.0.to_owned(), key.1.to_owned()));
        let written = self.items.get(a).map_or(0.0, |i| {
            if i.card.needs.iter().any(|n| n == b) {
                0.9
            } else if i.card.links.iter().chain(&i.card.linked_by).any(|n| n == b) {
                0.5
            } else {
                0.0
            }
        });
        learnt.copied().unwrap_or(0.0).max(written)
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}
fn invalid(text: impl Into<String>) -> CoreError {
    CoreError::Validation(text.into())
}
fn io(what: &'static str) -> impl Fn(std::io::Error) -> CoreError {
    move |e| CoreError::Internal(format!("atelier, {what}: {e}"))
}

fn written_ms(file: &Path) -> u64 {
    std::fs::metadata(file)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(u64::MAX, |d| d.as_millis() as u64)
}

fn read_lines(file: &Path) -> Vec<Line> {
    std::fs::read_to_string(file)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

fn blank() -> AtelierCard {
    AtelierCard {
        id: String::new(),
        kind: AtelierKind::Script,
        name: String::new(),
        name_en: None,
        summary_en: None,
        conditions_en: None,
        limits_en: None,
        proof_en: None,
        summary: String::new(),
        words: vec![],
        state: AtelierState::Essai,
        version: 1,
        needs: vec![],
        links: vec![],
        linked_by: vec![],
        uses: 0,
        good: 0,
        bad: 0,
        last_ms: 0,
        life: 0.0,
        adjustable: false,
        licence: None,
        origin: None,
        conditions: None,
        limits: None,
        proof: None,
        given: false,
        films: vec![],
        show: None,
        colours: BTreeMap::new(),
    }
}

/// Drawn once for an item, to recognise it at a glance. It stays out of the projects that take it.
fn is_preview(file: &str) -> bool {
    matches!(file, "apercu.webp" | "apercu.jpg" | "apercu.png")
}

/// The file that shows an item best: a picture of it, then what it holds.
fn shown(kind: AtelierKind, files: &[(PathBuf, String)]) -> Option<String> {
    let ends = |ext: &[&str]| {
        files
            .iter()
            .map(|(_, rel)| rel)
            .find(|rel| {
                Path::new(rel)
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| ext.contains(&e.to_ascii_lowercase().as_str()))
            })
            .cloned()
    };
    let drawn = files.iter().map(|(_, rel)| rel).find(|rel| is_preview(rel));
    drawn.cloned().or_else(|| match kind {
        AtelierKind::Son => ends(&["mp3", "wav", "ogg", "m4a"]),
        AtelierKind::Image => ends(&["webp", "jpg", "jpeg", "png", "svg"]),
        AtelierKind::Composant | AtelierKind::Script | AtelierKind::Modele => {
            ends(&["tsx", "ts", "jsx", "js", "mjs", "mdsl", "wgsl"])
        }
        _ => None,
    })
}

/// The colours a style gives, each under its role. Anything else in the file is left alone.
fn colours_of(dir: &Path) -> BTreeMap<String, String> {
    let read = std::fs::read_to_string(dir.join("couleurs.json")).unwrap_or_default();
    let all: BTreeMap<String, serde_json::Value> = serde_json::from_str(&read).unwrap_or_default();
    all.into_iter()
        .filter_map(|(role, v)| Some((role, v.as_str()?.to_owned())))
        .filter(|(_, v)| {
            v.strip_prefix('#')
                .is_some_and(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()))
        })
        .collect()
}

fn words_of(text: &str) -> BTreeSet<String> {
    ms_core::slugify(text)
        .split('-')
        .map(|w| (w, w.strip_suffix('s').filter(|w| w.len() > 3).unwrap_or(w)))
        .filter(|(whole, w)| {
            w.len() > 2 && !EMPTY_WORDS.contains(whole) && !EMPTY_WORDS.contains(w)
        })
        .map(|(whole, w)| meaning(whole).or_else(|| meaning(w)).unwrap_or(w))
        .map(str::to_owned)
        .collect()
}
/// The same word, or the same with another ending: `anime` and `animees`, not `reel` and `reelle`.
fn same_word(a: &str, b: &str) -> bool {
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    a == b || (short.len() >= 5 && long.len() - short.len() <= 3 && long.starts_with(short))
}

/// `key: value`, `key: [a, b]`, or a list of `- a` lines, as Obsidian writes them.
fn read_note(text: &str) -> (HashMap<String, Vec<String>>, String) {
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let clean = |s: &str| {
        s.trim()
            .trim_matches(|c| c == '"' || c == '\'')
            .trim_start_matches("[[")
            .trim_end_matches("]]")
            .to_owned()
    };
    let mut head: HashMap<String, Vec<String>> = HashMap::new();
    let Some((top, body)) = text
        .strip_prefix("---\n")
        .and_then(|t| t.split_once("\n---"))
    else {
        return (head, text.trim().to_owned());
    };
    let mut last = String::new();
    for line in top.lines() {
        if let Some(value) = line.trim_start().strip_prefix("- ") {
            head.entry(last.clone()).or_default().push(clean(value));
        } else if let Some((key, value)) = line.split_once(':') {
            last = key.trim().to_owned();
            let value = value.trim();
            let list = value.strip_prefix('[').and_then(|v| v.strip_suffix(']'));
            let values = match list {
                Some(list) if !value.starts_with("[[") => list.split(',').map(clean).collect(),
                _ => vec![clean(value)],
            };
            head.insert(
                last.clone(),
                values.into_iter().filter(|v| !v.is_empty()).collect(),
            );
        }
    }
    (head, body.trim_start_matches('-').trim().to_owned())
}

/// `[[id]]`, `[[id|text]]` and `[[id#part]]`.
fn links_in(body: &str) -> Vec<String> {
    body.split("[[")
        .skip(1)
        .filter_map(|rest| rest.split_once("]]"))
        .map(|(inside, _)| ms_core::slugify(inside.split(['|', '#']).next().unwrap_or(inside)))
        .filter(|id| !id.is_empty())
        .collect()
}

/// What a component accepts, read by the engine and by the AI in place of its code.
const SETTINGS: &str = "reglages.json";
const SETTING_TYPES: [&str; 12] = [
    "texte", "nombre", "seconde", "couleur", "oui-non", "image", "video", "choix", "liste",
    "objet", "element", "libre",
];

fn settings_of(dir: &Path) -> Option<serde_json::Value> {
    serde_json::from_str(&std::fs::read_to_string(dir.join(SETTINGS)).ok()?).ok()
}

/// A component is worth keeping when the next film can set it without reading its code.
fn check_component(dir: &Path, id: &str) -> Result<(), CoreError> {
    let how = "each setting is \"name\": { \"type\": …, \"role\": \"what it changes\", \"requis\": true, \"exemple\": … } or { …, \"defaut\": … }";
    let text = std::fs::read_to_string(dir.join(SETTINGS))
        .map_err(|_| invalid(format!("a component needs {SETTINGS}: {how}")))?;
    let rules: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(&text).map_err(|e| invalid(format!("{SETTINGS}: {e}. {how}")))?;
    for (name, rule) in &rules {
        let kind = rule["type"].as_str().unwrap_or_default();
        if !SETTING_TYPES.contains(&kind) {
            return Err(invalid(format!(
                "{SETTINGS}, {name}: type is one of {}",
                SETTING_TYPES.join(", ")
            )));
        }
        if rule["role"].as_str().unwrap_or_default().trim().is_empty() {
            return Err(invalid(format!("{SETTINGS}, {name}: say its role")));
        }
        if rule["requis"] == true && rule["exemple"].is_null() {
            return Err(invalid(format!(
                "{SETTINGS}, {name}: a required setting needs an exemple"
            )));
        }
    }
    let scenes: Vec<PathBuf> = list_dir(dir)
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "tsx" || e == "jsx"))
        .collect();
    let entry = scenes
        .iter()
        .find(|p| p.file_stem().is_some_and(|s| s == id))
        .or(scenes.first().filter(|_| scenes.len() == 1))
        .ok_or_else(|| invalid(format!("the component itself is in {id}.tsx")))?;
    let code = std::fs::read_to_string(entry).map_err(io("read component"))?;
    if !code.contains("export default") && !code.contains("as default") {
        return Err(invalid(format!(
            "{}: export the component by default",
            name_of(entry)
        )));
    }
    Ok(())
}

fn write_note(card: &AtelierCard, body: &str) -> String {
    // One line each: a line break would write another key.
    let one = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let list = |l: &[String]| {
        l.iter()
            .map(|w| one(w).replace([',', '[', ']'], " "))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut out = format!(
        "---\nnom: {}\ntype: {}\nresume: {}\nmots: [{}]\netat: {}\nversion: {}\n",
        one(&card.name),
        card.kind.name(),
        one(&card.summary),
        list(&card.words),
        card.state.name(),
        card.version
    );
    if !card.needs.is_empty() {
        out += &format!("besoin: [{}]\n", list(&card.needs));
    }
    for (key, value) in [
        ("conditions", &card.conditions),
        ("limites", &card.limits),
        ("preuve", &card.proof),
        ("licence", &card.licence),
        ("origine", &card.origin),
    ] {
        if let Some(v) = value {
            out += &format!("{key}: {}\n", one(v));
        }
    }
    out + "---\n\n" + body.trim() + "\n"
}

/// Between 0 and 1. Each use makes the next silence longer to matter, as with what one learns.
fn life(card: &AtelierCard, now: u64) -> f64 {
    let state = match card.state {
        AtelierState::Valide => 1.0,
        AtelierState::Essai => 0.7,
        AtelierState::Candidat => 0.5,
        AtelierState::Archive => return 0.02,
    };
    let slow = match card.kind {
        AtelierKind::Lecon | AtelierKind::Skill => 4.0,
        _ => 1.0,
    };
    let days = now.saturating_sub(card.last_ms) as f64 / DAY_MS;
    let fresh = 0.5_f64.powf(days / (45.0 * slow * f64::from(1 + card.uses)));
    let trust = f64::from(2 * (card.good + 1)) / f64::from(card.good + card.bad + 2);
    (state * (0.3 + 0.7 * fresh) * trust.min(1.2)).min(1.0)
}

/// The files of an item, from its folder, without its note, journal and former versions.
fn files_of(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut todo = vec![dir.to_path_buf()];
    let note = format!("{}.md", name_of(dir));
    while let Some(d) = todo.pop() {
        for p in list_dir(&d) {
            let n = name_of(&p);
            if n.starts_with('.') || (d == dir && (n == JOURNAL || n == VERSIONS || n == note)) {
                continue;
            }
            if p.is_dir() {
                todo.push(p);
            } else if out.len() < MAX_FILES {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}
fn relative(dir: &Path, p: &Path) -> String {
    p.strip_prefix(dir)
        .unwrap_or(p)
        .to_string_lossy()
        .replace('\\', "/")
}
/// A path that stays under the item, with no hidden or reserved name.
fn inside(path: &str) -> Result<PathBuf, CoreError> {
    let p = PathBuf::from(path.replace('\\', "/"));
    let plain = p.components().all(|c| match c {
        Component::Normal(n) => {
            let n = n.to_string_lossy();
            !n.starts_with('.') && !n.contains([':', '*', '?', '"', '<', '>', '|'])
        }
        _ => false,
    });
    let first = p.components().next().map(|c| c.as_os_str().to_os_string());
    if !plain || first.is_none_or(|f| f == JOURNAL || f == VERSIONS) {
        return Err(CoreError::PathTraversal(path.into()));
    }
    Ok(p)
}

impl Atelier {
    pub fn new(root: PathBuf, library: Library) -> Self {
        Self {
            given: library.places().engine.join("packages/atelier-depart"),
            root,
            library,
            writing: Arc::default(),
            films: Arc::default(),
            cache: Arc::default(),
        }
    }

    fn invalidate(&self) {
        *self.cache.write().unwrap_or_else(|e| e.into_inner()) = None;
    }

    /// Path of the persisted Studio view state file at the atelier root.
    pub fn studio_state_path(&self) -> PathBuf {
        self.root.join(STUDIO_STATE)
    }

    /// Loads the persisted Studio view state from `studio-state.json`.
    /// Returns defaults if the file is missing or unreadable.
    pub fn load_studio_state(&self) -> StudioViewState {
        let path = self.studio_state_path();
        std::fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_json::from_str::<StudioViewState>(&raw).ok())
            .unwrap_or_default()
    }

    /// Saves the Studio view state atomically (`studio-state.json.tmp` → `studio-state.json`).
    pub fn save_studio_state(&self, state: &StudioViewState) -> Result<(), CoreError> {
        let _turn = self.writing.lock().unwrap();
        std::fs::create_dir_all(&self.root).map_err(io("create atelier folder"))?;
        let mut to_write = state.clone();
        if to_write.updated_at_ms == 0 {
            to_write.updated_at_ms = now_ms();
        }
        let json = serde_json::to_string_pretty(&to_write)
            .map_err(|e| CoreError::Internal(format!("atelier, serialize studio state: {e}")))?;
        let tmp = self.root.join(STUDIO_STATE_TMP);
        let dst = self.root.join(STUDIO_STATE);
        {
            use std::io::Write;
            let mut f = std::fs::File::create(&tmp).map_err(io("create studio state tmp"))?;
            f.write_all(json.as_bytes())
                .map_err(io("write studio state tmp"))?;
            f.sync_all().map_err(io("sync studio state tmp"))?;
        }
        if let Err(e) = std::fs::rename(&tmp, &dst) {
            let _ = std::fs::remove_file(&tmp);
            return Err(io("rename studio state")(e));
        }
        Ok(())
    }

    /// Reads the projects again when they changed: this is how the memory fills.
    pub async fn look(&self) {
        let Ok(scan) = self.library.entries().await else {
            return;
        };
        let same = |old: &Option<Scan>| old.as_ref().is_some_and(|o| Arc::ptr_eq(o, &scan));
        if same(&self.films.lock().unwrap().0) {
            return;
        }
        let read = scan.clone();
        let films = tokio::task::spawn_blocking(move || {
            let twin = |e: &&crate::library::Entry| {
                let same = |o: &&crate::library::Entry| o.film.title == e.film.title;
                read.iter().filter(same).count() > 1
            };
            read.iter()
                .filter_map(|e| lived(e, twin(&e)))
                .collect::<Vec<_>>()
        });
        if let Ok(films) = films.await {
            *self.films.lock().unwrap() = (Some(scan), Arc::new(films));
            self.invalidate();
        }
    }

    /// Former versions copied the library in the memory of the person. Those copies go in a folder
    /// apart, with nothing lost: one that the person or the AI changed stays where it is.
    pub fn part_from_library(&self) -> Result<usize, CoreError> {
        let _turn = self.writing.lock().unwrap();
        let list = self.root.join(".depart");
        let Ok(placed) = std::fs::read_to_string(&list) else {
            return Ok(0);
        };
        let text =
            |p: &Path| std::fs::read(p).map(|b| String::from_utf8_lossy(&b).replace("\r\n", "\n"));
        let mut moved = 0;
        for id in placed.lines().filter(|l| !l.is_empty()) {
            for kind in AtelierKind::ALL {
                let given = self.given.join(kind.folder()).join(id);
                if !given.is_dir() {
                    continue;
                }
                let own = self.root.join(kind.folder()).join(id);
                if !own.is_dir() {
                    // The person had removed it: it stays out of their sight.
                    self.write_use(id, "archive", None, None)?;
                    continue;
                }
                let journal = std::fs::read_to_string(own.join(JOURNAL)).unwrap_or_default();
                let lines: Vec<Line> = journal
                    .lines()
                    .filter_map(|l| serde_json::from_str(l).ok())
                    .collect();
                let places = |dir: &Path| -> Vec<String> {
                    files_of(dir).iter().map(|p| relative(dir, p)).collect()
                };
                // The former library is not always the one of today: a copy nobody wrote in since
                // it was put there is not the work of the person either.
                let put = lines.iter().find(|l| l.act == "cree").map_or(0, |l| l.ms);
                let untouched = files_of(&own)
                    .iter()
                    .chain([&own.join(format!("{id}.md"))])
                    .all(|f| written_ms(f) <= put + 5000);
                let same = !lines.iter().any(|l| l.act == "version")
                    && (untouched
                        || (places(&own) == places(&given)
                            && places(&own)
                                .iter()
                                .all(|f| text(&own.join(f)).ok() == text(&given.join(f)).ok())));
                if !same {
                    continue;
                }
                for l in lines.into_iter().filter(|l| l.act != "cree") {
                    Self::add_line(&self.uses_of(id), &l)?;
                }
                let to = self.root.join(FORMER).join(kind.folder());
                std::fs::create_dir_all(&to).map_err(io("create folder"))?;
                std::fs::rename(&own, to.join(id)).map_err(io("move"))?;
                moved += 1;
            }
        }
        std::fs::create_dir_all(self.root.join(FORMER)).map_err(io("create folder"))?;
        std::fs::rename(&list, self.root.join(FORMER).join("depart.txt")).map_err(io("move"))?;
        for kind in AtelierKind::ALL {
            // Only succeeds on an empty folder.
            let _ = std::fs::remove_dir(self.root.join(kind.folder()));
        }
        Ok(moved)
    }

    fn uses_of(&self, id: &str) -> PathBuf {
        self.root.join(USES).join(format!("{id}.jsonl"))
    }

    fn read_item(&self, dir: PathBuf, kind: AtelierKind, given: bool) -> Option<Item> {
        let id = name_of(&dir);
        let text = std::fs::read_to_string(dir.join(format!("{id}.md"))).ok()?;
        let (head, body) = read_note(&text);
        let one = |k: &str| head.get(k).and_then(|v| v.first()).cloned();
        let many = |k: &str| head.get(k).cloned().unwrap_or_default();
        let mut journal = if given {
            vec![]
        } else {
            read_lines(&dir.join(JOURNAL))
        };
        journal.extend(read_lines(&self.uses_of(&id)));
        journal.sort_by_key(|l| l.ms);
        let needs: Vec<String> = many("besoin").iter().map(|n| ms_core::slugify(n)).collect();
        let mut links = needs.clone();
        links.extend(links_in(&body));
        let mut seen = BTreeSet::from([id.clone()]);
        links.retain(|l| seen.insert(l.clone()));
        let proof = one("preuve");
        let good = journal.iter().filter(|l| l.act == "bien").count();
        let state = match AtelierState::from_name(one("etat").as_deref()) {
            // Said trusted, but nothing shows it: still a try.
            AtelierState::Valide if proof.is_none() && good == 0 => AtelierState::Essai,
            // Its note is not ours to change: what the films said counts.
            AtelierState::Essai if given && good > 0 => AtelierState::Valide,
            state => state,
        };
        let card = AtelierCard {
            name: one("nom").unwrap_or_else(|| id.clone()),
            kind,
            summary: one("resume").unwrap_or_default(),
            name_en: one("nom-en"),
            summary_en: one("resume-en"),
            conditions_en: one("conditions-en"),
            limits_en: one("limites-en"),
            proof_en: one("preuve-en"),
            words: many("mots"),
            state,
            version: one("version").and_then(|v| v.parse().ok()).unwrap_or(1),
            needs,
            links,
            adjustable: dir.join(SETTINGS).is_file(),
            licence: one("licence"),
            origin: one("origine"),
            conditions: one("conditions"),
            limits: one("limites"),
            proof,
            given,
            id,
            ..blank()
        };
        let from = if given { Source::Given } else { Source::Kept };
        let mut item = Item {
            card,
            dir,
            body,
            journal,
            own: 0.0,
            from,
        };
        item.card.show = shown(kind, &item.files());
        if kind == AtelierKind::Style {
            item.card.colours = colours_of(&item.dir);
        }
        Some(item)
    }

    fn read(&self) -> BTreeMap<String, Item> {
        self.mind().items.clone()
    }

    fn mind(&self) -> Arc<Mind> {
        let films = self.films.lock().unwrap().1.clone();
        let films_ptr = Arc::as_ptr(&films) as usize;
        let root_stamp = dir_stamp(&self.root);
        if let Some(c) = self
            .cache
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
        {
            if c.root_stamp == root_stamp && c.films_ptr == films_ptr {
                return c.mind.clone();
            }
        }
        let mind = Arc::new(self.build_mind(films));
        *self.cache.write().unwrap_or_else(|e| e.into_inner()) = Some(CachedMind {
            root_stamp,
            films_ptr,
            mind: mind.clone(),
        });
        mind
    }

    fn build_mind(&self, films: Arc<Vec<Lived>>) -> Mind {
        let now = now_ms();
        let mut all: BTreeMap<String, Item> = BTreeMap::new();
        for (root, given) in [(&self.root, false), (&self.given, true)] {
            for kind in AtelierKind::ALL {
                for dir in list_dir(&root.join(kind.folder())) {
                    // The person's own version comes before the one of the program.
                    if !all.contains_key(&name_of(&dir)) {
                        if let Some(item) = self.read_item(dir, kind, given) {
                            all.insert(item.card.id.clone(), item);
                        }
                    }
                }
            }
        }
        for film in films.iter() {
            for p in &film.made {
                if all.contains_key(&p.id) {
                    continue;
                }
                let mut journal = vec![Line {
                    ms: p.ms,
                    act: "vu".into(),
                    project: Some(film.title.clone()),
                    note: None,
                }];
                journal.extend(read_lines(&self.uses_of(&p.id)));
                let card = AtelierCard {
                    id: p.id.clone(),
                    kind: p.kind,
                    name: p.name.clone(),
                    summary: p.summary.clone(),
                    state: AtelierState::Candidat,
                    words: p.words.clone(),
                    links: p.links.clone(),
                    origin: Some(film.title.clone()),
                    show: shown(
                        p.kind,
                        &p.files
                            .iter()
                            .map(|f| (f.clone(), relative(&film.dir, f)))
                            .collect::<Vec<_>>(),
                    ),
                    ..blank()
                };
                all.insert(
                    p.id.clone(),
                    Item {
                        card,
                        dir: film.dir.clone(),
                        body: p.body.clone(),
                        journal,
                        own: 0.0,
                        from: Source::Seen(p.files.clone()),
                    },
                );
            }
        }

        // What was kept on purpose hangs from the project where it was learnt.
        for item in all.values_mut() {
            for film in films.iter() {
                let there = |l: &Line| {
                    l.project
                        .as_ref()
                        .is_some_and(|p| *p == film.id || *p == film.title)
                };
                if matches!(item.from, Source::Kept)
                    && !film.used.contains(&item.card.id)
                    && item.journal.iter().any(there)
                {
                    item.card.films.push(film.id.clone());
                }
            }
        }

        let mut together: BTreeMap<(String, String), u32> = BTreeMap::new();
        for film in films.iter() {
            for id in film.used.iter().chain(film.made.iter().map(|p| &p.id)) {
                if let Some(i) = all.get_mut(id) {
                    i.card.films.push(film.id.clone());
                    i.card.last_ms = i.card.last_ms.max(film.ms);
                }
            }
            let used: Vec<&String> = film.used.iter().filter(|u| all.contains_key(*u)).collect();
            for (n, a) in used.iter().enumerate() {
                for b in &used[n + 1..] {
                    *together.entry(((*a).clone(), (*b).clone())).or_default() += 1;
                }
            }
        }
        for item in all.values_mut() {
            let count = |act: &str| item.journal.iter().filter(|l| l.act == act).count() as u32;
            let (uses, good, bad) = (count("utilise"), count("bien"), count("mal"));
            let rest = item
                .journal
                .iter()
                .rev()
                .find(|l| l.act == "archive" || l.act == "retour")
                .is_some_and(|l| l.act == "archive");
            let c = &mut item.card;
            // A film that shows it is a use, even when nobody told the program.
            let shown = films.iter().filter(|f| f.used.contains(&c.id)).count() as u32;
            (c.uses, c.good, c.bad) = (uses.max(shown), good, bad);
            c.last_ms = c.last_ms.max(item.journal.last().map_or(0, |l| l.ms));
            if rest && item.from != Source::Kept {
                c.state = AtelierState::Archive;
            }
            item.own = life(&item.card, now);
        }
        // What disappoints ties nothing.
        let trust = |id: &str| {
            let c = &all[id].card;
            (f64::from(2 * (c.good + 1)) / f64::from(c.good + c.bad + 2)).min(1.0)
        };
        let bonds = together
            .into_iter()
            .map(|((a, b), n)| {
                let force = bond(n) * trust(&a).min(trust(&b));
                ((a, b), force)
            })
            .collect();

        // What a living item relies on lives with it.
        let ties: Vec<(String, String, f64)> = all
            .values()
            .flat_map(|i| {
                i.card.links.iter().map(|to| {
                    let share = if i.card.needs.contains(to) { 0.9 } else { 0.5 };
                    (i.card.id.clone(), to.clone(), i.own * share)
                })
            })
            .collect();
        for item in all.values_mut() {
            item.card.life = item.own;
        }
        for (from, to, given) in ties {
            if let Some(item) = all.get_mut(&to) {
                item.card.linked_by.push(from);
                if item.card.state != AtelierState::Archive {
                    item.card.life = item.card.life.max(given);
                }
            }
        }
        Mind { items: all, bonds }
    }

    fn get(&self, id: &str) -> Result<Item, CoreError> {
        let mind = self.mind();
        mind.items
            .get(id)
            .cloned()
            .ok_or_else(|| CoreError::NotFound(format!("atelier item {id}")))
    }

    pub fn view(&self) -> AtelierView {
        let mind = self.mind();
        let films = self.films.lock().unwrap().1.clone();
        let gaps = self.gaps(&mind);
        let bonds = mind
            .bonds
            .iter()
            .map(|((a, b), force)| AtelierBond {
                a: a.clone(),
                b: b.clone(),
                force: *force,
            })
            .collect();
        let known = |ids: &mut dyn Iterator<Item = &String>| -> Vec<String> {
            ids.filter(|id| mind.items.contains_key(*id))
                .cloned()
                .collect()
        };
        let films = films
            .iter()
            .map(|f| AtelierFilm {
                id: f.id.clone(),
                title: f.title.clone(),
                updated_ms: f.ms,
                has_video: f.has_video,
                made: known(&mut f.made.iter().map(|p| &p.id)),
                used: known(&mut f.used.iter()),
            })
            .collect();
        let mut cards: Vec<_> = mind.items.values().map(|i| i.card.clone()).collect();
        cards.sort_by(|a, b| b.life.total_cmp(&a.life));
        AtelierView {
            path: self.root.to_string_lossy().into_owned(),
            cards,
            films,
            bonds,
            gaps,
        }
    }

    pub fn detail(&self, id: &str) -> Result<AtelierItem, CoreError> {
        let item = self.get(id)?;
        let seen = matches!(item.from, Source::Seen(_));
        Ok(AtelierItem {
            files: item.files().into_iter().map(|(_, rel)| rel).collect(),
            path: item.dir.to_string_lossy().into_owned(),
            settings: settings_of(&item.dir).filter(|_| !seen),
            history: item
                .journal
                .iter()
                .rev()
                .take(20)
                .map(|l| AtelierEvent {
                    ms: l.ms,
                    act: l.act.clone(),
                    project: l.project.clone(),
                    note: l.note.clone(),
                })
                .collect(),
            // The words of the whole film only help the search.
            body: if seen {
                item.body.split("\n\n").next().unwrap_or_default().into()
            } else {
                item.body
            },
            card: item.card,
        })
    }

    /// Something was looked for and the memory had nothing: worth knowing for the next ones.
    pub fn remember_gap(&self, words: &str, project: Option<String>) -> Result<(), CoreError> {
        let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
        if words_of(&words).is_empty() {
            return Ok(());
        }
        let _turn = self.writing.lock().unwrap();
        std::fs::create_dir_all(&self.root).map_err(io("create folder"))?;
        let line = Line {
            ms: now_ms(),
            act: "cherche".into(),
            project,
            note: Some(words.chars().take(240).collect()),
        };
        Self::add_line(&self.root.join(GAPS), &line)
    }

    /// Those that nothing answers today, the latest first.
    fn gaps(&self, mind: &Mind) -> Vec<AtelierGap> {
        let mut all: Vec<AtelierGap> = Vec::new();
        for l in read_lines(&self.root.join(GAPS))
            .into_iter()
            .rev()
            .take(200)
        {
            let Some(words) = l.note else { continue };
            match all
                .iter_mut()
                .find(|g| words_of(&g.words) == words_of(&words))
            {
                Some(g) => g.times += 1,
                None => all.push(AtelierGap {
                    words,
                    ms: l.ms,
                    times: 1,
                }),
            }
        }
        all.truncate(24);
        all.retain(|g| {
            !Self::found(mind, &g.words, None, 1)
                .first()
                .is_some_and(|f| f.score >= NEAR)
        });
        all
    }

    /// What helps for these words: the items that say them, then those they wake up.
    pub fn search(&self, ask: &str, kind: Option<AtelierKind>, limit: usize) -> Vec<AtelierFound> {
        Self::found(&self.mind(), ask, kind, limit)
    }

    /// What to propose without being asked: only what the words name, and well.
    pub fn suited(&self, ask: &str, limit: usize) -> Vec<AtelierFound> {
        let mut found = self.search(ask, None, 12);
        found.retain(|f| f.score >= SURE && f.why.starts_with(SAID));
        for f in &mut found {
            // Down-rank ungeneralized candidat items tied to a single project so reusable items come first.
            let single_project = f.card.state == AtelierState::Candidat
                && f.card.films.len() <= 1
                && (f.card.origin.is_some() || f.card.summary.starts_with("Écrit à la main pour"));
            if single_project {
                f.score *= 0.5;
            }
        }
        found.sort_by(|a, b| {
            b.score
                .total_cmp(&a.score)
                .then_with(|| a.card.id.cmp(&b.card.id))
        });
        found.truncate(limit);
        found
    }

    fn found(mind: &Mind, ask: &str, kind: Option<AtelierKind>, limit: usize) -> Vec<AtelierFound> {
        let all = &mind.items;
        let asked = words_of(ask);
        let mut found: HashMap<&str, (f64, String)> = HashMap::new();
        for item in all.values() {
            let c = &item.card;
            // What a film tells is not what a piece of it does.
            let story = if matches!(item.from, Source::Seen(_)) {
                0.4
            } else {
                1.0
            };
            let fields = [
                (4.0, words_of(&format!("{} {}", c.name, c.id))),
                (3.0, words_of(&c.words.join(" "))),
                (2.0, words_of(&c.summary)),
                (story, words_of(&item.body)),
            ];
            let mut said = Vec::new();
            let mut score = 0.0;
            for word in &asked {
                // The best place counts whole; said again elsewhere, it is more about this.
                let mut hits = fields
                    .iter()
                    .filter(|(_, w)| w.iter().any(|w| same_word(w, word)))
                    .map(|(weight, _)| weight);
                if let Some(best) = hits.next() {
                    score += best + hits.sum::<f64>() * 0.1;
                    said.push(word.as_str());
                }
            }
            if asked.is_empty() {
                found.insert(&c.id, (c.life, "le plus vivant".into()));
            } else if score > 0.0 {
                // At equal words, what is set without code comes first.
                let ease = if c.adjustable { 1.2 } else { 1.0 };
                let words = asked.len().min(ENOUGH_WORDS.max(said.len())) as f64;
                let score = score / words * (0.3 + 0.7 * c.life) * ease;
                found.insert(&c.id, (score, format!("{SAID}{}", said.join(", "))));
            }
        }
        if !asked.is_empty() {
            // What was found wakes its neighbours, which wake theirs, each time more weakly.
            // One tied to everything wakes little: it says nothing about this demand.
            let mut awake: Vec<(&str, f64)> = found.iter().map(|(id, (s, _))| (*id, *s)).collect();
            for _ in 0..2 {
                let mut next: Vec<(&str, f64)> = Vec::new();
                for (from, score) in awake {
                    let c = &all[from].card;
                    let mut near: BTreeSet<&str> = c
                        .links
                        .iter()
                        .chain(&c.linked_by)
                        .map(String::as_str)
                        .collect();
                    for (a, b) in mind.bonds.keys() {
                        if a == from {
                            near.insert(b);
                        } else if b == from {
                            near.insert(a);
                        }
                    }
                    let fan = 1.0 + 0.35 * (near.len().max(1) as f64).ln();
                    for to in near {
                        let Some((to, other)) = all.get_key_value(to) else {
                            continue;
                        };
                        let given = score * 0.9 * mind.force(from, to) / fan
                            * (0.3 + 0.7 * other.card.life);
                        let e = found
                            .entry(to.as_str())
                            .or_insert_with(|| (0.0, format!("lié à {from}")));
                        if given > e.0 {
                            e.0 = given;
                            next.push((to.as_str(), given));
                        }
                    }
                }
                awake = next;
            }
        }
        let mut out: Vec<AtelierFound> = found
            .into_iter()
            .map(|(id, (score, why))| (&all[id].card, score, why))
            .filter(|(c, ..)| kind.is_none_or(|k| c.kind == k))
            .map(|(c, score, why)| AtelierFound {
                card: c.clone(),
                score,
                why,
            })
            .collect();
        out.sort_by(|a, b| {
            b.score
                .total_cmp(&a.score)
                .then_with(|| a.card.id.cmp(&b.card.id))
        });
        out.truncate(limit);
        out
    }

    /// Items of the same kind that say nearly the same thing.
    fn near(all: &BTreeMap<String, Item>, card: &AtelierCard, least: f64) -> Vec<String> {
        let said =
            |c: &AtelierCard| words_of(&format!("{} {} {}", c.name, c.words.join(" "), c.summary));
        let mine = said(card);
        all.values()
            .map(|i| &i.card)
            .filter(|c| c.id != card.id && c.kind == card.kind)
            .filter(|c| !matches!(c.state, AtelierState::Archive | AtelierState::Candidat))
            .filter(|c| {
                let other = said(c);
                let both = mine.intersection(&other).count() as f64;
                both / mine.union(&other).count().max(1) as f64 >= least
            })
            .map(|c| c.id.clone())
            .collect()
    }

    fn write_line(
        dir: &Path,
        act: &str,
        project: Option<String>,
        note: Option<String>,
    ) -> Result<(), CoreError> {
        let line = Line {
            ms: now_ms(),
            act: act.into(),
            project,
            note: note.filter(|n| !n.trim().is_empty()),
        };
        Self::add_line(&dir.join(JOURNAL), &line)
    }

    fn add_line(file: &Path, line: &Line) -> Result<(), CoreError> {
        use std::io::Write;
        let text = serde_json::to_string(line).map_err(|e| CoreError::Internal(e.to_string()))?;
        std::fs::create_dir_all(file.parent().unwrap_or(file)).map_err(io("create folder"))?;
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(file)
            .and_then(|mut f| writeln!(f, "{text}"))
            .map_err(io("write journal"))
    }

    fn write_use(
        &self,
        id: &str,
        act: &str,
        project: Option<String>,
        note: Option<String>,
    ) -> Result<(), CoreError> {
        let line = Line {
            ms: now_ms(),
            act: act.into(),
            project,
            note: note.filter(|n| !n.trim().is_empty()),
        };
        Self::add_line(&self.uses_of(id), &line)
    }

    /// Beside the item when it is ours, in the memory when it belongs to the program or a project.
    fn write_act(
        &self,
        item: &Item,
        act: &str,
        project: Option<String>,
        note: Option<String>,
    ) -> Result<(), CoreError> {
        if item.from == Source::Kept {
            Self::write_line(&item.dir, act, project, note)
        } else {
            self.write_use(&item.card.id, act, project, note)
        }
    }

    /// Keeps something new, or a new version of `id`: the former one stays in `versions/`.
    pub fn save(&self, ask: SaveAtelier) -> Result<AtelierSaved, CoreError> {
        let _turn = self.writing.lock().unwrap();
        let all = self.read();
        let before = match &ask.id {
            Some(id) => Some(
                all.get(id)
                    .ok_or_else(|| CoreError::NotFound(format!("atelier item {id}")))?,
            ),
            None => None,
        };
        // What was only seen in a project takes its true kind when it is made general.
        if before.is_some_and(|b| b.card.kind != ask.kind && !matches!(b.from, Source::Seen(_))) {
            return Err(invalid("a new version keeps the kind of the former one"));
        }
        let id = ask
            .id
            .clone()
            .unwrap_or_else(|| ms_core::slugify(&ask.name));
        if id.is_empty() || id.len() > 60 {
            return Err(invalid("a name of 1 to 60 characters is needed"));
        }
        if before.is_none() && all.contains_key(&id) {
            return Err(invalid(format!(
                "\"{id}\" already exists. Read it, then save with id \"{id}\" to make it better, or choose another name"
            )));
        }
        let length = ask.summary.trim().chars().count();
        if !(10..=300).contains(&length) {
            return Err(invalid(
                "summary: say in 10 to 300 characters what it does and when to use it",
            ));
        }
        let needs: Vec<String> = ask.needs.iter().map(|n| ms_core::slugify(n)).collect();
        if let Some(lost) = needs.iter().find(|n| **n == id || !all.contains_key(*n)) {
            return Err(invalid(format!(
                "needs: \"{lost}\" is not another item of the atelier"
            )));
        }
        let ends = |list: &[&str]| {
            ask.files
                .iter()
                .any(|f| list.iter().any(|e| f.path.to_lowercase().ends_with(e)))
        };
        let given = |v: &Option<String>| v.as_deref().is_some_and(|v| !v.trim().is_empty());
        match ask.kind {
            AtelierKind::Composant if !ends(&[".tsx", ".jsx", ".mdsl", ".wgsl"]) => {
                return Err(invalid(
                    "a component needs a .tsx, .jsx, .mdsl or .wgsl file",
                ))
            }
            AtelierKind::Son | AtelierKind::Image
                if ask.files.is_empty() || !given(&ask.licence) || !given(&ask.origin) =>
            {
                return Err(invalid(
                    "a sound or a picture needs its file, its licence and its origin",
                ))
            }
            AtelierKind::Lecon | AtelierKind::Skill if ask.body.trim().len() < 20 => {
                return Err(invalid("body: write the lesson itself"))
            }
            _ => {}
        }
        if ask.files.len() > MAX_FILES {
            return Err(invalid(format!("{MAX_FILES} files at most")));
        }

        let kept = |asked: &Option<String>, former: fn(&AtelierCard) -> &Option<String>| {
            asked
                .clone()
                .filter(|v| !v.trim().is_empty())
                .or_else(|| before.and_then(|b| former(&b.card).clone()))
        };

        // Everything is written beside first: a refused file changes nothing.
        let dir = self.root.join(ask.kind.folder()).join(&id);
        let fresh = self.root.join(format!(".nouveau-{}", ms_core::new_id()));
        std::fs::create_dir_all(&fresh).map_err(io("create folder"))?;
        let done = self.write_files(&fresh, &id, &ask.files).and_then(|()| {
            if ask.kind == AtelierKind::Composant && ends(&[".tsx", ".jsx"]) {
                check_component(&fresh, &id)?;
            }
            let card = AtelierCard {
                id: id.clone(),
                kind: ask.kind,
                name: ask.name.trim().to_owned(),
                summary: ask.summary.trim().to_owned(),
                words: ask.words.clone(),
                // What is new has to prove itself again.
                state: AtelierState::Essai,
                version: before
                    .filter(|b| !matches!(b.from, Source::Seen(_)))
                    .map_or(1, |b| b.card.version + 1),
                needs: needs.clone(),
                last_ms: now_ms(),
                adjustable: fresh.join(SETTINGS).is_file(),
                licence: ask.licence.clone().filter(|v| !v.trim().is_empty()),
                origin: ask.origin.clone().filter(|v| !v.trim().is_empty()),
                // A new version that says nothing of its limits keeps those already learnt.
                conditions: kept(&ask.conditions, |c| &c.conditions),
                limits: kept(&ask.limits, |c| &c.limits),
                // The proof of the former version proves nothing about this one.
                proof: ask.proof.clone().filter(|v| !v.trim().is_empty()),
                ..blank()
            };
            std::fs::write(fresh.join(format!("{id}.md")), write_note(&card, &ask.body))
                .map_err(io("write note"))?;
            if let Some(b) = before.filter(|b| b.from == Source::Kept) {
                let old = b.dir.join(VERSIONS).join(format!("v{}", b.card.version));
                std::fs::create_dir_all(&old).map_err(io("keep version"))?;
                for p in list_dir(&b.dir) {
                    let n = name_of(&p);
                    if n != VERSIONS && n != JOURNAL {
                        std::fs::rename(&p, old.join(n)).map_err(io("keep version"))?;
                    }
                }
            }
            std::fs::create_dir_all(&dir).map_err(io("create folder"))?;
            for p in list_dir(&fresh) {
                std::fs::rename(&p, dir.join(name_of(&p))).map_err(io("place files"))?;
            }
            let act = if before.is_some() { "version" } else { "cree" };
            Self::write_line(&dir, act, ask.project.clone(), None)?;
            Ok(card)
        });
        let _ = std::fs::remove_dir_all(&fresh);
        let card = done?;
        self.invalidate();
        let mind = self.mind();
        let near = Self::near(&mind.items, &card, 0.3);
        Ok(AtelierSaved {
            path: dir.to_string_lossy().into_owned(),
            near,
            id,
            version: card.version,
        })
    }

    fn write_files(&self, to: &Path, id: &str, files: &[AtelierFile]) -> Result<(), CoreError> {
        let mut total = 0;
        for f in files {
            let rel = inside(&f.path)?;
            if rel == Path::new(&format!("{id}.md")) {
                return Err(invalid("the note is written from body, not from a file"));
            }
            let target = to.join(rel);
            std::fs::create_dir_all(target.parent().unwrap_or(to)).map_err(io("create folder"))?;
            match (&f.content, &f.from) {
                (Some(text), None) => {
                    total += text.len() as u64;
                    std::fs::write(&target, text).map_err(io("write file"))?;
                }
                (None, Some(from)) => {
                    let source = self.library.own_file(from)?;
                    total += source.metadata().map_or(0, |m| m.len());
                    if total <= MAX_BYTES {
                        std::fs::copy(&source, &target).map_err(io("copy file"))?;
                    }
                }
                _ => return Err(invalid("each file needs either content or from")),
            }
            if total > MAX_BYTES {
                return Err(invalid(format!("{} MB at most", MAX_BYTES >> 20)));
            }
        }
        Ok(())
    }

    /// Copies an item and all it needs in a project: the film stays whole if the atelier changes.
    pub async fn take(&self, id: &str, project: &str) -> Result<AtelierTaken, CoreError> {
        let (dir, title) = self.library.folder(project).await?;
        let _turn = self.writing.lock().unwrap();
        let mind = self.mind();
        let mut order = Vec::new();
        let mut todo = vec![id.to_owned()];
        while let Some(next) = todo.pop() {
            if order.contains(&next) {
                continue;
            }
            let item = mind
                .items
                .get(&next)
                .ok_or_else(|| CoreError::NotFound(format!("atelier item {next}")))?;
            todo.extend(item.card.needs.clone());
            order.push(next);
        }
        let mut items = Vec::new();
        let mut changed = false;
        for id in order {
            let item = &mind.items[&id];
            let to = dir.join("atelier").join(&id);
            // A project may have changed its copy: it is never written over.
            let kept = to.exists();
            let mut files = item.files();
            files.retain(|(_, rel)| !is_preview(rel));
            if !kept {
                let note = format!("{id}.md");
                let note = (item.dir.join(&note), note);
                for (p, rel) in files.iter().chain([&note]).filter(|(p, _)| p.is_file()) {
                    let target = to.join(rel);
                    std::fs::create_dir_all(target.parent().unwrap_or(&to)).map_err(io("copy"))?;
                    std::fs::copy(p, target).map_err(io("copy"))?;
                }
                self.write_act(item, "utilise", Some(title.clone()), None)?;
                changed = true;
            }
            items.push(AtelierCopy {
                files: files
                    .iter()
                    .map(|(_, rel)| format!("atelier/{id}/{rel}"))
                    .collect(),
                version: item.card.version,
                // Those of the copy: the project may have changed them.
                settings: settings_of(&to),
                already_there: kept,
                id,
            });
        }
        if changed {
            self.invalidate();
        }
        Ok(AtelierTaken {
            project: dir.to_string_lossy().into_owned(),
            items,
        })
    }

    fn set_state(&self, item: &Item, state: AtelierState) -> Result<(), CoreError> {
        let mut card = item.card.clone();
        card.state = state;
        let note = item.dir.join(format!("{}.md", card.id));
        let part = note.with_extension("part");
        std::fs::write(&part, write_note(&card, &item.body))
            .and_then(|()| std::fs::rename(&part, &note))
            .map_err(io("write note"))
    }

    /// What it gave in a real film. The first good result makes it trusted.
    pub fn feedback(&self, id: &str, ask: AtelierFeedback) -> Result<AtelierCard, CoreError> {
        let _turn = self.writing.lock().unwrap();
        let mut item = self.get(id)?;
        if !ask.good && ask.note.as_deref().unwrap_or_default().trim().is_empty() {
            return Err(invalid("note: say what went wrong, for the next one"));
        }
        let act = if ask.good { "bien" } else { "mal" };
        let seen: Vec<String> = [ask.project.clone(), ask.note.clone()]
            .into_iter()
            .flatten()
            .filter(|v| !v.trim().is_empty())
            .collect();
        self.write_act(&item, act, ask.project, ask.note)?;
        if ask.good {
            item.card.good += 1;
            if item.card.state == AtelierState::Essai && item.from == Source::Kept {
                if item.card.proof.is_none() && !seen.is_empty() {
                    item.card.proof = Some(format!("vu dans un film : {}", seen.join(", ")));
                }
                self.set_state(&item, AtelierState::Valide)?;
                item.card.state = AtelierState::Valide;
            } else if item.card.state == AtelierState::Essai && item.from == Source::Given {
                item.card.state = AtelierState::Valide;
            }
        } else {
            item.card.bad += 1;
        }
        item.card.last_ms = now_ms();
        self.invalidate();
        Ok(item.card)
    }

    /// Out of the way, never lost: `archive: false` brings it back.
    pub fn archive(&self, id: &str, ask: ArchiveAtelier) -> Result<AtelierCard, CoreError> {
        let _turn = self.writing.lock().unwrap();
        let item = self.get(id)?;
        if ask.archive {
            let all = self.read();
            let used: Vec<_> = item
                .card
                .linked_by
                .iter()
                .filter(|o| {
                    let c = &all[*o].card;
                    c.state != AtelierState::Archive && c.needs.contains(&item.card.id)
                })
                .cloned()
                .collect();
            if !used.is_empty() {
                return Err(invalid(format!("still needed by: {}", used.join(", "))));
            }
        }
        let (state, act) = if ask.archive {
            (AtelierState::Archive, "archive")
        } else {
            (AtelierState::Essai, "retour")
        };
        if item.from == Source::Kept {
            self.set_state(&item, state)?;
        }
        self.write_act(&item, act, None, ask.note)?;
        self.invalidate();
        Ok(self.get(id)?.card)
    }

    /// What deserves a decision. Changes nothing.
    pub fn tidy(&self) -> Vec<AtelierAdvice> {
        let all = self.read();
        let now = now_ms();
        let mut out = Vec::new();
        let mut say = |ids: Vec<String>, problem: &str, advice: String| {
            out.push(AtelierAdvice {
                ids,
                problem: problem.into(),
                advice,
            })
        };
        let mut same: BTreeMap<String, Vec<&Item>> = BTreeMap::new();
        for item in all
            .values()
            .filter(|i| i.card.state != AtelierState::Archive && i.from == Source::Kept)
        {
            let c = &item.card;
            let id = || vec![c.id.clone()];
            let files = files_of(&item.dir);
            if !files.is_empty() {
                let mut hash = Sha256::new();
                for f in &files {
                    hash.update(std::fs::read(f).unwrap_or_default());
                }
                same.entry(hex::encode(hash.finalize()))
                    .or_default()
                    .push(item);
            }
            for lost in c.links.iter().filter(|l| !all.contains_key(*l)) {
                say(
                    id(),
                    "lien_casse",
                    format!("[[{lost}]] n'existe pas : corriger ou créer"),
                );
            }
            let days = now.saturating_sub(c.last_ms) as f64 / DAY_MS;
            if c.bad >= 2 && c.bad > c.good {
                say(
                    id(),
                    "decevant",
                    format!("{} mauvais retours : améliorer ou archiver", c.bad),
                );
            } else if c.uses == 0 && days > 60.0 && c.life < 0.35 {
                say(
                    id(),
                    "jamais_servi",
                    format!("{days:.0} jours sans servir : archiver"),
                );
            }
            for other in Self::near(&all, c, 0.6)
                .into_iter()
                .filter(|o| *o > c.id || all[o].from != Source::Kept)
            {
                say(
                    vec![c.id.clone(), other],
                    "proches",
                    "comparer, garder le meilleur, archiver l'autre".into(),
                );
            }
        }
        for mut group in same.into_values().filter(|g| g.len() > 1) {
            group.sort_by(|a, b| b.card.life.total_cmp(&a.card.life));
            let keep = group[0].card.id.clone();
            say(
                group.iter().map(|i| i.card.id.clone()).collect(),
                "doublon",
                format!("mêmes fichiers : garder {keep}, archiver le reste"),
            );
        }
        out
    }

    /// A file of an item, to show it. Only those the item says it has.
    pub fn file(&self, id: &str, name: &str) -> Result<PathBuf, CoreError> {
        let files = self.get(id)?.files();
        files
            .into_iter()
            .find(|(_, rel)| rel == name)
            .map(|(path, _)| path)
            .ok_or_else(|| CoreError::NotFound(format!("file {name} of {id}")))
    }

    pub fn folder(&self, id: Option<&str>) -> Result<PathBuf, CoreError> {
        match id {
            Some(id) => Ok(self.get(id)?.dir),
            None => {
                std::fs::create_dir_all(&self.root).map_err(io("create folder"))?;
                Ok(self.root.clone())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::places::Places;

    fn ask(name: &str, kind: AtelierKind, summary: &str) -> SaveAtelier {
        SaveAtelier {
            id: None,
            kind,
            name: name.into(),
            summary: summary.into(),
            words: vec![],
            needs: vec![],
            body: "Une note assez longue pour être utile.".into(),
            files: vec![],
            licence: None,
            origin: None,
            project: None,
            conditions: None,
            limits: None,
            proof: None,
        }
    }
    fn file(path: &str, content: &str) -> AtelierFile {
        AtelierFile {
            path: path.into(),
            content: Some(content.into()),
            from: None,
        }
    }
    fn make() -> (PathBuf, Atelier, Library) {
        let root = std::env::temp_dir().join(format!("atelier-{}", ms_core::new_id()));
        let places = Places::find(
            &root.join("exe"),
            Some(root.join("data")),
            Some(root.join("films")),
        );
        let library = Library::new(Arc::new(places));
        let atelier = Atelier::new(library.places().atelier.clone(), library.clone());
        (root, atelier, library)
    }

    #[tokio::test]
    async fn a_component_serves_another_project_and_comes_back_better() {
        let (root, a, library) = make();
        let mut style = ask(
            "Encre et papier",
            AtelierKind::Style,
            "Palette chaude, papier crème et encre noire",
        );
        style.files = vec![file("couleurs.json", "{}")];
        a.save(style).unwrap();
        let mut card = ask(
            "Carte qui se retourne",
            AtelierKind::Composant,
            "Révèle une réponse au dos d'une carte",
        );
        card.words = vec!["3D".into(), "réponse, quiz".into()];
        card.needs = vec!["encre-et-papier".into()];
        card.body = "Va bien avec [[lecon-du-silence|le silence]].".into();
        card.files = vec![file("carte.tsx", "export default () => null")];
        // Without its settings, the next film would have to read the code.
        let refused = |rules: &str| {
            let mut c = card.clone();
            c.files.push(file("reglages.json", rules));
            a.save(c).unwrap_err().to_string()
        };
        assert!(a
            .save(card.clone())
            .unwrap_err()
            .to_string()
            .contains("needs reglages.json"));
        assert!(refused(r#"{"dos":{"type":"mot","role":"x"}}"#).contains("type is one of"));
        assert!(refused(r#"{"dos":{"type":"texte"}}"#).contains("say its role"));
        assert!(
            refused(r#"{"dos":{"type":"texte","role":"Au dos","requis":true}}"#)
                .contains("needs an exemple")
        );
        let rules = r#"{"dos":{"type":"texte","role":"Au dos","requis":true,"exemple":"Oui"}}"#;
        card.files.push(file("reglages.json", rules));
        assert!(a
            .save(SaveAtelier {
                files: vec![],
                ..card.clone()
            })
            .is_err());
        a.save(card.clone()).unwrap();
        // The same name does not write over: it has to be a new version.
        assert!(a
            .save(card.clone())
            .unwrap_err()
            .to_string()
            .contains("already exists"));

        // Found by its words, and brings what it is linked to.
        let found = a.search("un quiz avec des réponses", None, 5);
        assert_eq!(found[0].card.id, "carte-qui-se-retourne");
        assert_eq!(found[1].why, "lié à carte-qui-se-retourne");

        let film = library
            .create(&CreateFilm {
                title: "Le pain".into(),
                idea: None,
            })
            .unwrap();
        let taken = a.take("carte-qui-se-retourne", &film.id).await.unwrap();
        assert_eq!(
            taken.items[0].files,
            [
                "atelier/carte-qui-se-retourne/carte.tsx",
                "atelier/carte-qui-se-retourne/reglages.json"
            ]
        );
        assert_eq!(
            taken.items[0].settings.as_ref().unwrap()["dos"]["exemple"],
            "Oui"
        );
        let copy = Path::new(&film.path).join("atelier/carte-qui-se-retourne/carte.tsx");
        assert!(
            copy.is_file()
                && Path::new(&film.path)
                    .join("atelier/encre-et-papier/couleurs.json")
                    .is_file()
        );
        std::fs::write(&copy, "adapté au film").unwrap();
        assert!(
            a.take("carte-qui-se-retourne", &film.id)
                .await
                .unwrap()
                .items[0]
                .already_there
        );
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "adapté au film");
        // A folder is enough, as long as it is one of the person's projects.
        let by_folder = a.take("encre-et-papier", &film.path).await.unwrap();
        assert!(by_folder.items[0].already_there);
        let out = std::env::temp_dir().to_string_lossy().into_owned();
        assert!(a.take("encre-et-papier", &out).await.is_err());

        let good = AtelierFeedback {
            good: true,
            note: None,
            project: Some("Le pain".into()),
        };
        let c = a.feedback("carte-qui-se-retourne", good).unwrap();
        assert_eq!((c.state, c.uses, c.good), (AtelierState::Valide, 1, 1));

        card.id = Some("carte-qui-se-retourne".into());
        card.files = vec![
            file("carte.tsx", "export default () => 2"),
            file("reglages.json", rules),
        ];
        assert_eq!(a.save(card).unwrap().version, 2);
        let d = a.detail("carte-qui-se-retourne").unwrap();
        assert_eq!(
            (d.card.state, d.card.uses, d.files.len()),
            (AtelierState::Essai, 1, 2)
        );
        let old = Path::new(&d.path).join("versions/v1/carte.tsx");
        assert_eq!(
            std::fs::read_to_string(old).unwrap(),
            "export default () => null"
        );

        // Needed by the card: it cannot leave. The broken link is told.
        let away = ArchiveAtelier {
            archive: true,
            note: None,
        };
        assert!(a.archive("encre-et-papier", away.clone()).is_err());
        assert!(a.tidy().iter().any(|t| t.problem == "lien_casse"));
        a.archive("carte-qui-se-retourne", away).unwrap();
        assert!(Path::new(&d.path).join("carte.tsx").is_file());
        // The copies in the project are not taken for films.
        library.refresh();
        assert_eq!(library.list().await.unwrap().len(), 1);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn what_serves_lives_and_what_is_forgotten_fades() {
        let (root, a, _) = make();
        for (name, words) in [("Vague", "eau"), ("Socle", "base"), ("Oubli", "rien")] {
            let mut s = ask(
                name,
                AtelierKind::Script,
                &format!("Un script pour {words} et rien d'autre"),
            );
            s.files = vec![file("x.mjs", name)];
            if name == "Socle" {
                s.files = vec![file("x.mjs", "Vague")];
            }
            a.save(s).unwrap();
        }
        let old = now_ms() - (200.0 * DAY_MS) as u64;
        for id in ["socle", "oubli"] {
            let line = format!("{{\"ms\":{old},\"act\":\"cree\"}}\n");
            std::fs::write(a.root.join("scripts").join(id).join(JOURNAL), line).unwrap();
        }
        // Obsidian's way of writing a list, and a need added by hand.
        let note = a.root.join("scripts/vague/vague.md");
        let text = std::fs::read_to_string(&note).unwrap();
        std::fs::write(
            &note,
            text.replace("etat:", "besoin:\n  - \"[[socle]]\"\netat:"),
        )
        .unwrap();
        let life = |id: &str| a.detail(id).unwrap().card.life;
        assert!(life("vague") > life("oubli") && life("socle") > 2.0 * life("oubli"));
        let advice = a.tidy();
        let about = |p: &str| {
            advice
                .iter()
                .filter(|t| t.problem == p)
                .flat_map(|t| t.ids.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(about("jamais_servi"), ["oubli"]);
        assert_eq!(about("doublon"), ["vague", "socle"]);
        std::fs::remove_dir_all(&root).unwrap();
    }

    fn with_library(a: &Atelier) -> Atelier {
        Atelier {
            given: Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/atelier-depart"),
            cache: Arc::default(),
            ..a.clone()
        }
    }

    #[test]
    fn a_new_memory_is_empty_and_the_library_helps_without_filling_it() {
        let (root, a, _) = make();
        assert!(a.view().cards.is_empty());
        let a = with_library(&a);
        let cards = a.view().cards;
        assert!(cards.len() >= 12 && cards.iter().all(|c| c.given && c.uses == 0));
        for c in &cards {
            assert!((10..=300).contains(&c.summary.chars().count()), "{}", c.id);
            assert!(
                !c.links.is_empty() || !c.linked_by.is_empty(),
                "{} is alone",
                c.id
            );
            if c.kind == AtelierKind::Composant {
                check_component(&a.folder(Some(&c.id)).unwrap(), &c.id).unwrap();
            }
            // Each kind has something to show, and that file is really served.
            if let Some(file) = &c.show {
                assert!(a.file(&c.id, file).unwrap().is_file(), "{}", c.id);
            }
            match c.kind {
                AtelierKind::Composant | AtelierKind::Script | AtelierKind::Son => {
                    assert!(c.show.is_some(), "{} shows nothing", c.id);
                }
                AtelierKind::Style => assert_eq!(c.colours.len(), 5, "{}", c.id),
                _ => {}
            }
        }
        assert!(a.file("rhythm", "../polices/polices.ts").is_err());
        assert_eq!(a.tidy().len(), 0, "{:?}", a.tidy());
        for words in ["montrer une quantité", "show a quantity"] {
            assert_eq!(a.search(words, None, 3)[0].card.id, "point-matter");
        }
        assert!(!a.root.join("composants").exists());
        // Its uses are written in the memory, never in the library.
        let good = AtelierFeedback {
            good: true,
            note: None,
            project: Some("Le pain".into()),
        };
        let c = a.feedback("warm-night", good).unwrap();
        assert_eq!((c.state, c.good), (AtelierState::Valide, 1));
        assert!(!a.given.join("styles/warm-night").join(JOURNAL).exists());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn former_copies_of_the_library_leave_the_memory_and_nothing_is_lost() {
        let (root, a, _) = make();
        let a = with_library(&a);
        let copy = |id: &str, more: &str| {
            let (from, to) = (
                a.given.join("styles").join(id),
                a.root.join("styles").join(id),
            );
            std::fs::create_dir_all(&to).unwrap();
            for f in list_dir(&from) {
                std::fs::copy(&f, to.join(name_of(&f))).unwrap();
            }
            let lines = format!(
                "{{\"ms\":1,\"act\":\"cree\"}}\n{{\"ms\":2,\"act\":\"utilise\",\"project\":\"Le pain\"}}\n{more}"
            );
            std::fs::write(to.join(JOURNAL), lines).unwrap();
        };
        copy("warm-night", "");
        copy("morning-paper", "{\"ms\":3,\"act\":\"version\"}\n");
        // An older version of the library, put there and never opened since.
        let old = a.root.join("scripts/rhythm");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("rhythm.md"), "---\nnom: Vieux rythme\n---\n").unwrap();
        let line = format!("{{\"ms\":{},\"act\":\"cree\"}}\n", now_ms());
        std::fs::write(old.join(JOURNAL), line).unwrap();
        // The same, but written in by hand: its line is far older than its files.
        let mine = a.root.join("scripts/drawing");
        std::fs::create_dir_all(&mine).unwrap();
        std::fs::write(mine.join("drawing.md"), "---\nnom: Mon dessin\n---\n").unwrap();
        std::fs::write(mine.join(JOURNAL), "{\"ms\":1,\"act\":\"cree\"}\n").unwrap();
        std::fs::write(
            a.root.join(".depart"),
            "warm-night\nmorning-paper\nbig-number\nrhythm\ndrawing",
        )
        .unwrap();
        assert_eq!(a.part_from_library().unwrap(), 2);
        let card = |id: &str| a.detail(id).unwrap().card;
        assert!(card("warm-night").given && card("warm-night").uses == 1);
        assert!(card("rhythm").given && !card("drawing").given);
        // Made better by the AI: it belongs to the person.
        assert!(!card("morning-paper").given);
        // Removed by the person: it does not come back.
        assert_eq!(card("big-number").state, AtelierState::Archive);
        assert!(a.root.join(FORMER).join("styles/warm-night").is_dir());
        assert_eq!(a.part_from_library().unwrap(), 0);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[tokio::test]
    async fn a_project_teaches_by_itself_and_ties_grow_with_use() {
        let (root, a, library) = make();
        let a = with_library(&a);
        let mut paths = Vec::new();
        for title in ["Mercure", "Vif-argent"] {
            let film = library
                .create(&CreateFilm {
                    title: title.into(),
                    idea: Some("Un film de chrome liquide".into()),
                })
                .unwrap();
            for id in ["rhythm", "drawing"] {
                a.take(id, &film.id).await.unwrap();
            }
            let dir = PathBuf::from(&film.path);
            let scene = "import { arrive } from './atelier/rhythm/rhythm.ts';\nimport './atelier/drawing/drawing.ts';\nimport { eau } from './eau.ts';\n/** Une goutte de mercure qui tombe dans un bassin noir. */\nexport default function Goutte() { return null }\n";
            std::fs::write(
                dir.join("goutte.tsx"),
                scene.to_owned() + &"// chute\n".repeat(80),
            )
            .unwrap();
            std::fs::write(
                dir.join("eau.ts"),
                "export const eau = 'gl_PointSize = 2.; float d = smin(a, b, .3);';",
            )
            .unwrap();
            paths.push(dir);
        }
        library.refresh();
        a.look().await;
        let view = a.view();
        assert_eq!(view.films.len(), 2);
        let made = a.detail("mercure-goutte").unwrap();
        assert_eq!(made.card.state, AtelierState::Candidat);
        assert_eq!(
            made.card.summary,
            "Une goutte de mercure qui tombe dans un bassin noir."
        );
        assert!(made.files.iter().any(|f| f == "eau.ts"));
        // Nobody said it was used: the films show it.
        assert_eq!(a.detail("rhythm").unwrap().card.uses, 2);
        let tie = view
            .bonds
            .iter()
            .find(|b| b.a == "drawing" && b.b == "rhythm")
            .unwrap();
        assert!((tie.force - 0.36).abs() < 1e-9);
        assert!(a.search("liquid mercury drop", None, 2)[0]
            .card
            .id
            .ends_with("goutte"));
        // Its code draws particles, and nobody wrote it.
        let by_craft = &a.search("particules metaballs", None, 2)[0];
        assert!(by_craft.card.id.ends_with("goutte") && by_craft.score >= NEAR);

        // Another film starts from it, whole.
        let next = library
            .create(&CreateFilm {
                title: "Argent".into(),
                idea: None,
            })
            .unwrap();
        a.take("mercure-goutte", &next.id).await.unwrap();
        assert!(Path::new(&next.path)
            .join("atelier/mercure-goutte/eau.ts")
            .is_file());
        // The project it comes from is never written in.
        assert!(!paths[0].join(JOURNAL).exists());

        a.remember_gap("fumée volumétrique", None).unwrap();
        a.remember_gap("fumée volumétrique", None).unwrap();
        a.remember_gap("goutte de mercure", None).unwrap();
        let gaps = a.view().gaps;
        assert_eq!((gaps.len(), gaps[0].times), (1, 2));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn nothing_is_trusted_without_a_proof_and_its_limits_are_never_lost() {
        let (root, a, _) = make();
        let mut s = ask("Brume", AtelierKind::Lecon, "Ce que fait la brume au loin");
        s.conditions = Some("un décor de plus de 60 m".into());
        s.limits = Some("cache le relief si elle est forte".into());
        a.save(s.clone()).unwrap();
        // Written by hand: said trusted, with nothing to show.
        let note = a.root.join("lecons/brume/brume.md");
        let text = std::fs::read_to_string(&note).unwrap();
        std::fs::write(&note, text.replace("etat: essai", "etat: valide")).unwrap();
        assert_eq!(a.view().cards[0].state, AtelierState::Essai);

        let good = AtelierFeedback {
            good: true,
            note: Some("relief lisible".into()),
            project: Some("Nubie".into()),
        };
        let c = a.feedback("brume", good).unwrap();
        assert_eq!(c.state, AtelierState::Valide);
        assert_eq!(
            c.proof.as_deref(),
            Some("vu dans un film : Nubie, relief lisible")
        );
        assert_eq!(c.conditions.as_deref(), Some("un décor de plus de 60 m"));

        // A better version keeps the limits, and has to prove itself.
        s.id = Some("brume".into());
        s.conditions = None;
        s.limits = None;
        a.save(s).unwrap();
        let c = &a.view().cards[0];
        assert_eq!(
            c.limits.as_deref(),
            Some("cache le relief si elle est forte")
        );
        assert_eq!((c.state, c.proof.clone()), (AtelierState::Essai, None));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn nothing_gets_in_from_outside_or_without_its_licence() {
        let (root, a, library) = make();
        std::fs::create_dir_all(root.join("films/x/medias")).unwrap();
        std::fs::write(root.join("films/x/medias/a.wav"), "son").unwrap();
        std::fs::write(root.join("secret.txt"), "secret").unwrap();
        let from = |p: PathBuf| AtelierFile {
            path: "a.wav".into(),
            content: None,
            from: Some(p.to_string_lossy().into_owned()),
        };
        let mut s = ask(
            "Souffle",
            AtelierKind::Son,
            "Souffle court pour un passage rapide",
        );
        s.files = vec![from(root.join("films/x/medias/a.wav"))];
        assert!(a.save(s.clone()).is_err());
        s.licence = Some("CC0".into());
        s.origin = Some("https://exemple.org/a".into());
        for bad in [root.join("secret.txt"), root.join("films/../secret.txt")] {
            assert!(a
                .save(SaveAtelier {
                    files: vec![from(bad)],
                    ..s.clone()
                })
                .is_err());
        }
        for bad in [
            "../x.wav",
            "C:/x.wav",
            "/x.wav",
            "versions/x",
            ".cache/x",
            "",
        ] {
            assert!(
                a.save(SaveAtelier {
                    files: vec![file(bad, "x")],
                    ..s.clone()
                })
                .is_err(),
                "{bad}"
            );
        }
        a.save(s).unwrap();
        assert_eq!(a.view().cards.len(), 1);
        assert!(list_dir(&a.root)
            .iter()
            .all(|p| !name_of(p).starts_with('.')));
        drop(library);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_search_does_not_mistake_one_word_for_another() {
        for (a, b) in [
            ("anime", "animees"),
            ("carte", "carte"),
            ("explose", "exploser"),
        ] {
            assert!(same_word(a, b), "{a} {b}");
        }
        for (a, b) in [
            ("reel", "reelle"),
            ("vent", "vente"),
            ("photo", "photosynthese"),
        ] {
            assert!(!same_word(a, b), "{a} {b}");
        }
        assert_eq!(
            words_of("Un showreel de 15 secondes, une minute"),
            BTreeSet::from(["showreel".to_owned()])
        );
    }

    #[test]
    fn studio_view_state_roundtrip_and_atomic_write() {
        let (root, a, _) = make();
        let initial = a.load_studio_state();
        assert_eq!(initial, StudioViewState::default());
        assert_eq!(initial.active_tab, "objets");
        assert_eq!(initial.preview_mode, "auto");
        assert!(!initial.show_details);

        let saved = StudioViewState {
            active_tab: "reseau".into(),
            selected_item_id: Some("warm-night".into()),
            selected_project_id: Some("film-alpha".into()),
            active_style_id: Some("morning-paper".into()),
            preview_mode: "hd".into(),
            show_details: true,
            last_study_path: Some("refs/demo.mp4".into()),
            updated_at_ms: 1_700_000_000_000,
        };
        a.save_studio_state(&saved).unwrap();
        assert!(a.root.join(STUDIO_STATE).is_file());
        assert!(!a.root.join(STUDIO_STATE_TMP).exists());
        assert_eq!(a.load_studio_state(), saved);

        // Overwrite atomically with updated values and auto timestamp when 0.
        let updated = StudioViewState {
            active_tab: "mises".into(),
            preview_mode: "proxy".into(),
            show_details: false,
            updated_at_ms: 0,
            ..saved
        };
        a.save_studio_state(&updated).unwrap();
        let reloaded = a.load_studio_state();
        assert_eq!(reloaded.active_tab, "mises");
        assert_eq!(reloaded.preview_mode, "proxy");
        assert!(!reloaded.show_details);
        assert!(reloaded.updated_at_ms > 0);
        assert!(!a.root.join(STUDIO_STATE_TMP).exists());
        std::fs::remove_dir_all(&root).unwrap();
    }
}

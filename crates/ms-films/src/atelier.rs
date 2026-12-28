//! The long memory: components, scripts, skills, sounds, pictures, styles, lessons and models kept
//! from one project to the next. Every item is a folder with a note `<id>.md`, whose `[[links]]`
//! make the graph: Obsidian opens it as it is. The files are the only truth, nothing is in the database.
//!
//! Nothing is deleted here. What no longer serves fades: it is found less, then proposed for the
//! archive. What a living item needs stays alive with it.

use crate::library::{list_dir, name_of, Library};
use crate::types::*;
use ms_core::CoreError;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

const JOURNAL: &str = "journal.jsonl";
const VERSIONS: &str = "versions";
const MAX_FILES: usize = 60;
const MAX_BYTES: u64 = 64 << 20;
const DAY_MS: f64 = 86_400_000.0;
/// Words that say nothing about what is looked for.
const EMPTY_WORDS: [&str; 44] = [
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
];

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
}

#[derive(Clone)]
pub struct Atelier {
    root: PathBuf,
    library: Library,
    writing: Arc<Mutex<()>>,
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

fn words_of(text: &str) -> BTreeSet<String> {
    ms_core::slugify(text)
        .split('-')
        .map(|w| (w, w.strip_suffix('s').filter(|w| w.len() > 3).unwrap_or(w)))
        .filter(|(whole, w)| {
            w.len() > 2 && !EMPTY_WORDS.contains(whole) && !EMPTY_WORDS.contains(w)
        })
        .map(|(_, w)| w)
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
            root,
            library,
            writing: Arc::default(),
        }
    }

    /// The first items, given with the program. Each is placed once: one that the person removed
    /// or changed is left as they want it.
    pub fn start_with(&self, given: &Path) -> Result<(), CoreError> {
        let _turn = self.writing.lock().unwrap();
        let list = self.root.join(".depart");
        let placed = std::fs::read_to_string(&list).unwrap_or_default();
        let mut placed: BTreeSet<String> = placed.lines().map(str::to_owned).collect();
        let before = placed.len();
        for kind in AtelierKind::ALL {
            for from in list_dir(&given.join(kind.folder())) {
                let id = name_of(&from);
                let to = self.root.join(kind.folder()).join(&id);
                if !placed.insert(id) || to.exists() {
                    continue;
                }
                std::fs::create_dir_all(&to).map_err(io("create folder"))?;
                for file in list_dir(&from).iter().filter(|p| p.is_file()) {
                    std::fs::copy(file, to.join(name_of(file))).map_err(io("copy"))?;
                }
                Self::write_line(&to, "cree", None, None)?;
            }
        }
        if placed.len() > before {
            let text: Vec<_> = placed.into_iter().collect();
            std::fs::write(list, text.join("\n")).map_err(io("write list"))?;
        }
        Ok(())
    }

    fn read(&self) -> BTreeMap<String, Item> {
        let now = now_ms();
        let mut all = BTreeMap::new();
        for kind in AtelierKind::ALL {
            for dir in list_dir(&self.root.join(kind.folder())) {
                let id = name_of(&dir);
                let Ok(text) = std::fs::read_to_string(dir.join(format!("{id}.md"))) else {
                    continue;
                };
                let (head, body) = read_note(&text);
                let one = |k: &str| head.get(k).and_then(|v| v.first()).cloned();
                let many = |k: &str| head.get(k).cloned().unwrap_or_default();
                let journal: Vec<Line> = std::fs::read_to_string(dir.join(JOURNAL))
                    .unwrap_or_default()
                    .lines()
                    .filter_map(|l| serde_json::from_str(l).ok())
                    .collect();
                let count = |act: &str| journal.iter().filter(|l| l.act == act).count() as u32;
                let needs: Vec<String> =
                    many("besoin").iter().map(|n| ms_core::slugify(n)).collect();
                let mut links = needs.clone();
                links.extend(links_in(&body));
                let mut seen = BTreeSet::from([id.clone()]);
                links.retain(|l| seen.insert(l.clone()));
                let (proof, good) = (one("preuve"), count("bien"));
                let state = match AtelierState::from_name(one("etat").as_deref()) {
                    // Said trusted, but nothing shows it: still a try.
                    AtelierState::Valide if proof.is_none() && good == 0 => AtelierState::Essai,
                    state => state,
                };
                let card = AtelierCard {
                    name: one("nom").unwrap_or_else(|| id.clone()),
                    kind,
                    summary: one("resume").unwrap_or_default(),
                    words: many("mots"),
                    state,
                    version: one("version").and_then(|v| v.parse().ok()).unwrap_or(1),
                    needs,
                    links,
                    linked_by: vec![],
                    uses: count("utilise"),
                    good,
                    bad: count("mal"),
                    last_ms: journal.last().map_or(0, |l| l.ms),
                    life: 0.0,
                    adjustable: dir.join(SETTINGS).is_file(),
                    licence: one("licence"),
                    origin: one("origine"),
                    conditions: one("conditions"),
                    limits: one("limites"),
                    proof,
                    id: id.clone(),
                };
                let own = life(&card, now);
                all.insert(
                    id,
                    Item {
                        card,
                        dir,
                        body,
                        journal,
                        own,
                    },
                );
            }
        }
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
        all
    }

    fn get(&self, id: &str) -> Result<Item, CoreError> {
        self.read()
            .remove(id)
            .ok_or_else(|| CoreError::NotFound(format!("atelier item {id}")))
    }

    pub fn view(&self) -> AtelierView {
        let mut cards: Vec<_> = self.read().into_values().map(|i| i.card).collect();
        cards.sort_by(|a, b| b.life.total_cmp(&a.life));
        AtelierView {
            path: self.root.to_string_lossy().into_owned(),
            cards,
        }
    }

    pub fn detail(&self, id: &str) -> Result<AtelierItem, CoreError> {
        let item = self.get(id)?;
        Ok(AtelierItem {
            files: files_of(&item.dir)
                .iter()
                .map(|p| relative(&item.dir, p))
                .collect(),
            path: item.dir.to_string_lossy().into_owned(),
            settings: settings_of(&item.dir),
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
            body: item.body,
            card: item.card,
        })
    }

    /// What helps for these words: the items that say them, then those linked to them.
    pub fn search(&self, ask: &str, kind: Option<AtelierKind>, limit: usize) -> Vec<AtelierFound> {
        let all = self.read();
        let asked = words_of(ask);
        let mut found: HashMap<&str, (f64, String)> = HashMap::new();
        for item in all.values() {
            let c = &item.card;
            let fields = [
                (4.0, words_of(&format!("{} {}", c.name, c.id))),
                (3.0, words_of(&c.words.join(" "))),
                (2.0, words_of(&c.summary)),
                (1.0, words_of(&item.body)),
            ];
            let mut said = Vec::new();
            let mut score = 0.0;
            for word in &asked {
                let hit = fields
                    .iter()
                    .find(|(_, w)| w.iter().any(|w| same_word(w, word)));
                if let Some((weight, _)) = hit {
                    score += weight;
                    said.push(word.as_str());
                }
            }
            if asked.is_empty() {
                found.insert(&c.id, (c.life, "le plus vivant".into()));
            } else if score > 0.0 {
                // At equal words, what is set without code comes first.
                let ease = if c.adjustable { 1.2 } else { 1.0 };
                let score = score / asked.len() as f64 * (0.3 + 0.7 * c.life) * ease;
                found.insert(&c.id, (score, format!("mots : {}", said.join(", "))));
            }
        }
        if !asked.is_empty() {
            let direct: Vec<_> = found.iter().map(|(id, (s, _))| (*id, *s)).collect();
            for (from, score) in direct {
                let c = &all[from].card;
                for to in c.links.iter().chain(&c.linked_by) {
                    let Some(near) = all.get(to) else { continue };
                    let given = score * 0.35 * (0.3 + 0.7 * near.card.life);
                    let e = found
                        .entry(&near.card.id)
                        .or_insert_with(|| (0.0, format!("lié à {from}")));
                    e.0 = e.0.max(given);
                }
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
            .filter(|c| c.id != card.id && c.kind == card.kind && c.state != AtelierState::Archive)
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
        use std::io::Write;
        let line = Line {
            ms: now_ms(),
            act: act.into(),
            project,
            note: note.filter(|n| !n.trim().is_empty()),
        };
        let text = serde_json::to_string(&line).map_err(|e| CoreError::Internal(e.to_string()))?;
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join(JOURNAL))
            .and_then(|mut f| writeln!(f, "{text}"))
            .map_err(io("write journal"))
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
        if before.is_some_and(|b| b.card.kind != ask.kind) {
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
            AtelierKind::Composant if !ends(&[".tsx", ".jsx"]) => {
                return Err(invalid("a component needs a .tsx file"))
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
            if ask.kind == AtelierKind::Composant {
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
                version: before.map_or(1, |b| b.card.version + 1),
                needs: needs.clone(),
                links: vec![],
                linked_by: vec![],
                uses: 0,
                good: 0,
                bad: 0,
                last_ms: now_ms(),
                life: 0.0,
                adjustable: fresh.join(SETTINGS).is_file(),
                licence: ask.licence.clone().filter(|v| !v.trim().is_empty()),
                origin: ask.origin.clone().filter(|v| !v.trim().is_empty()),
                // A new version that says nothing of its limits keeps those already learnt.
                conditions: kept(&ask.conditions, |c| &c.conditions),
                limits: kept(&ask.limits, |c| &c.limits),
                // The proof of the former version proves nothing about this one.
                proof: ask.proof.clone().filter(|v| !v.trim().is_empty()),
            };
            std::fs::write(fresh.join(format!("{id}.md")), write_note(&card, &ask.body))
                .map_err(io("write note"))?;
            if let Some(b) = before {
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
        let all = self.read();
        let near = Self::near(&all, &card, 0.3);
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
        let all = self.read();
        let mut order = Vec::new();
        let mut todo = vec![id.to_owned()];
        while let Some(next) = todo.pop() {
            if order.contains(&next) {
                continue;
            }
            let item = all
                .get(&next)
                .ok_or_else(|| CoreError::NotFound(format!("atelier item {next}")))?;
            todo.extend(item.card.needs.clone());
            order.push(next);
        }
        let mut items = Vec::new();
        for id in order {
            let item = &all[&id];
            let to = dir.join("atelier").join(&id);
            // A project may have changed its copy: it is never written over.
            let kept = to.exists();
            let note = item.dir.join(format!("{id}.md"));
            let files = files_of(&item.dir);
            if !kept {
                for p in files.iter().chain([&note]) {
                    let target = to.join(relative(&item.dir, p));
                    std::fs::create_dir_all(target.parent().unwrap_or(&to)).map_err(io("copy"))?;
                    std::fs::copy(p, target).map_err(io("copy"))?;
                }
                Self::write_line(&item.dir, "utilise", Some(title.clone()), None)?;
            }
            items.push(AtelierCopy {
                files: files
                    .iter()
                    .map(|p| format!("atelier/{id}/{}", relative(&item.dir, p)))
                    .collect(),
                version: item.card.version,
                // Those of the copy: the project may have changed them.
                settings: settings_of(&to),
                already_there: kept,
                id,
            });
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
        let item = self.get(id)?;
        if !ask.good && ask.note.as_deref().unwrap_or_default().trim().is_empty() {
            return Err(invalid("note: say what went wrong, for the next one"));
        }
        let act = if ask.good { "bien" } else { "mal" };
        let seen: Vec<String> = [ask.project.clone(), ask.note.clone()]
            .into_iter()
            .flatten()
            .filter(|v| !v.trim().is_empty())
            .collect();
        Self::write_line(&item.dir, act, ask.project, ask.note)?;
        if ask.good && item.card.state == AtelierState::Essai {
            let mut item = item;
            if item.card.proof.is_none() && !seen.is_empty() {
                item.card.proof = Some(format!("vu dans un film : {}", seen.join(", ")));
            }
            self.set_state(&item, AtelierState::Valide)?;
        }
        Ok(self.get(id)?.card)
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
        self.set_state(&item, state)?;
        Self::write_line(&item.dir, act, None, ask.note)?;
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
            .filter(|i| i.card.state != AtelierState::Archive)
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
            for other in Self::near(&all, c, 0.6).into_iter().filter(|o| *o > c.id) {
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

    #[test]
    fn the_first_items_are_whole_and_never_come_back_once_removed() {
        let (root, a, _) = make();
        let given = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/atelier-depart");
        a.start_with(&given).unwrap();
        let cards = a.view().cards;
        assert!(cards.len() >= 12);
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
        }
        assert_eq!(a.tidy().len(), 0, "{:?}", a.tidy());
        assert_eq!(
            a.search("montrer une quantité", None, 3)[0].card.id,
            "matiere-de-points"
        );
        let gone = a.folder(Some("nuit-chaude")).unwrap();
        std::fs::remove_dir_all(&gone).unwrap();
        a.start_with(&given).unwrap();
        assert!(!gone.exists());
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
}

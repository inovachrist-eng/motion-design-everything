//! `film.mdsl` is written in English. The engines keep their own names in `film.json`: this pass turns each
//! English word into the name of the engine, and refuses the name of the engine written in the film.
//!
//! The words are in `schemas/mdsl-words.txt`, read here and by the printer of `packages/artistique/src/mdsl.ts`.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::value::{join_key, Value};

const TEXT: &str = include_str!("../../../schemas/mdsl-words.txt");

/// The settings of `direction` that the engines read (`packages/artistique/src/types.ts` `MdeDirection`, the
/// render and the sound).
pub const DIRECTION: &[&str] = &[
    "audioTrack",
    "autoDirector",
    "bpm",
    "captions",
    "defaultTransition",
    "fadeOutSec",
    "filmGrain",
    "fonts",
    "format",
    "fps",
    "genre",
    "hideFooter",
    "loudness",
    "mood",
    "motion",
    "motionBlur",
    "music",
    "palette",
    "safeZone",
    "sfx",
    "soundbeds",
    "soundtrack",
    "strictMotionRules",
    "strictSync",
    "syncMode",
    "theme",
    "voice",
    "voiceRate",
    "voiceSource",
];

/// What the value of a setting holds.
#[derive(Clone, Debug, PartialEq)]
pub enum Holds {
    Anything,
    Block(String),
    List(String),
    Word(String),
    BlockOrWord(String, String),
}

#[derive(Clone, Debug)]
pub struct Setting {
    pub english: String,
    pub engine: String,
    pub holds: Holds,
}

#[derive(Default, Debug)]
pub struct Words {
    pub blocks: HashMap<String, Vec<Setting>>,
    pub values: HashMap<String, Vec<(String, String)>>,
}

pub fn words() -> &'static Words {
    static W: OnceLock<Words> = OnceLock::new();
    W.get_or_init(|| read(TEXT))
}

fn read(text: &str) -> Words {
    let mut w = Words::default();
    let mut section: Option<(bool, String)> = None;
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = Some(match name.strip_prefix("values ") {
                Some(v) => (true, v.to_string()),
                None => (false, name.to_string()),
            });
            continue;
        }
        let mut parts = line.split_whitespace();
        let (Some(english), Some(engine)) = (parts.next(), parts.next()) else {
            continue;
        };
        match &section {
            Some((true, name)) => w
                .values
                .entry(name.clone())
                .or_default()
                .push((english.into(), engine.into())),
            Some((false, name)) => {
                let holds = match parts.next() {
                    None => Holds::Anything,
                    Some(h) => holds(h),
                };
                w.blocks.entry(name.clone()).or_default().push(Setting {
                    english: english.into(),
                    engine: engine.into(),
                    holds,
                });
            }
            None => {}
        }
    }
    w
}

fn holds(h: &str) -> Holds {
    let inner = |s: &str, a: char, b: char| {
        s.strip_prefix(a)
            .and_then(|s| s.strip_suffix(b))
            .map(str::to_string)
    };
    if let Some((block, values)) = h.split_once('=') {
        if let Some(b) = inner(block, '{', '}') {
            return Holds::BlockOrWord(b, values.into());
        }
        return Holds::Word(values.into());
    }
    if let Some(b) = inner(h, '{', '}') {
        return Holds::Block(b);
    }
    if let Some(b) = inner(h, '[', ']') {
        return Holds::List(b);
    }
    Holds::Anything
}

/// A fault of the pass: where, what, and what to write.
pub struct Fault {
    pub path: String,
    pub code: &'static str,
    pub message: String,
    pub aide: Option<String>,
}

/// What the pass did: the faults, and the paths that changed name (`…props.objects[0].color` → `…props.objets[0].couleur`).
#[derive(Default)]
pub struct Done {
    pub faults: Vec<Fault>,
    pub renamed: Vec<(String, String)>,
}

/// Turns the English of every scene into the names of the engines.
pub fn to_engine(root: &mut Value) -> Done {
    let mut done = Done::default();
    if let Some(Value::Obj(direction)) = root.get_mut("direction") {
        if let Some((_, g)) = direction.iter_mut().find(|(k, _)| k == "genre") {
            word(g, "genre", "direction.genre", "genre", &mut done);
        }
        // A setting the engines do not read would be lost in silence (`images 30` instead of `fps 30`).
        for (k, _) in direction.iter() {
            if !DIRECTION.contains(&k.as_str()) {
                let aide = crate::diag::suggest(k, DIRECTION.iter().copied())
                    .unwrap_or_else(|| format!("les réglages : {}", DIRECTION.join(", ")));
                done.faults.push(Fault {
                    path: join_key("direction", k),
                    code: "unknown-setting",
                    message: format!("« {k} » n'est pas un réglage de direction"),
                    aide: Some(aide),
                });
            }
        }
    }
    if let Some(Value::Arr(scenes)) = root.get_mut("scenes") {
        for (i, scene) in scenes.iter_mut().enumerate() {
            let at = format!("scenes[{i}]");
            if let Some(Value::Arr(layers)) = scene.get_mut("layers") {
                for (j, layer) in layers.iter_mut().enumerate() {
                    let p = format!("{at}.layers[{j}]");
                    layer_to_engine(layer, &p, &mut done);
                }
            }
            // A scene that uses one component, without layers: `use` and `props` beside its other settings.
            if scene.get("use").is_some() {
                use_to_engine(scene, &at, &mut done);
            }
        }
    }
    if let Some(Value::Obj(imports)) = root.get_mut("imports") {
        if let Some((_, Value::Obj(assets))) = imports.iter_mut().find(|(k, _)| k == "assets") {
            for (name, asset) in assets.iter_mut() {
                let p = format!("imports.assets.{name}");
                if let Some(t) = asset.get_mut("type") {
                    word(t, "asset", &join_key(&p, "type"), "type", &mut done);
                }
            }
        }
    }
    done
}

fn layer_to_engine(layer: &mut Value, at: &str, done: &mut Done) {
    let Value::Obj(o) = layer else { return };
    let w = words();
    for (k, v) in o.iter_mut() {
        if let Some(s) = w.blocks["layer"].iter().find(|s| s.english == *k) {
            let old = join_key(at, k);
            if let Holds::Word(list) = &s.holds {
                word(v, list, &old, k, done);
            }
            if s.engine != *k {
                done.renamed.push((old, join_key(at, &s.engine)));
                *k = s.engine.clone();
            }
        }
    }
    use_to_engine(layer, at, done);
}

/// `use` and its `props`: the built-in components and the 3D engine have names of their own.
fn use_to_engine(holder: &mut Value, at: &str, done: &mut Done) {
    let Some(Value::Str(use_)) = holder.get("use").cloned() else {
        return;
    };
    let w = words();
    let builtin = &w.values["use"];
    let block = if let Some((_, engine)) = builtin.iter().find(|(en, _)| *en == use_) {
        if *engine != use_ {
            if let Some(u) = holder.get_mut("use") {
                *u = Value::Str(engine.clone());
            }
        }
        match use_.as_str() {
            "scene-3d" | "scene-hdr" => "scene3d".to_string(),
            other => other.to_string(),
        }
    } else if let Some((en, _)) = builtin
        .iter()
        .find(|(en, engine)| *engine == use_ && en != engine)
    {
        done.faults
            .push(english_word(&join_key(at, "use"), &use_, en));
        return;
    } else {
        return;
    };
    let props_at = join_key(at, "props");
    if let Some(props) = holder.get_mut("props") {
        block_to_engine(props, &block, &props_at, done);
    }
}

fn english_word(path: &str, written: &str, english: &str) -> Fault {
    Fault {
        path: path.into(),
        code: "english-only",
        message: format!("« {written} » n'est pas un mot de film.mdsl"),
        aide: Some(format!(
            "les mots du langage sont anglais : écrivez « {english} »"
        )),
    }
}

/// The settings of a block: each English name becomes that of the engine, and what it holds follows.
fn block_to_engine(value: &mut Value, block: &str, at: &str, done: &mut Done) {
    let w = words();
    let Some(settings) = w.blocks.get(block) else {
        return;
    };
    let Value::Obj(o) = value else { return };
    for (k, v) in o.iter_mut() {
        let old = join_key(at, k);
        let Some(s) = settings.iter().find(|s| s.english == *k) else {
            done.faults.push(unknown_setting(k, block, settings, &old));
            continue;
        };
        let new = join_key(at, &s.engine);
        match &s.holds {
            Holds::Anything => {}
            Holds::Block(b) => block_to_engine(v, b, &old, done),
            Holds::List(b) => match v {
                Value::Arr(items) => {
                    for (i, item) in items.iter_mut().enumerate() {
                        let p = format!("{old}[{i}]");
                        block_to_engine(item, b, &p, done);
                        if s.engine != *k {
                            done.renamed.push((p, format!("{new}[{i}]")));
                        }
                    }
                }
                other => block_to_engine(other, b, &old, done),
            },
            Holds::Word(list) => word(v, list, &old, k, done),
            Holds::BlockOrWord(b, list) => match v {
                Value::Arr(items) => {
                    for (i, item) in items.iter_mut().enumerate() {
                        let p = format!("{old}[{i}]");
                        match item {
                            Value::Obj(_) => block_to_engine(item, b, &p, done),
                            _ => word(item, list, &p, k, done),
                        }
                        if s.engine != *k {
                            done.renamed.push((p, format!("{new}[{i}]")));
                        }
                    }
                }
                Value::Obj(_) => block_to_engine(v, b, &old, done),
                other => word(other, list, &old, k, done),
            },
        }
        if s.engine != *k {
            done.renamed.push((old, new));
            *k = s.engine.clone();
        }
    }
}

fn unknown_setting(key: &str, block: &str, settings: &[Setting], at: &str) -> Fault {
    if let Some(s) = settings.iter().find(|s| s.engine == key) {
        return english_word(at, key, &s.english);
    }
    let names: Vec<&str> = settings.iter().map(|s| s.english.as_str()).collect();
    let aide = crate::diag::suggest(key, names.iter().copied())
        .unwrap_or_else(|| format!("les réglages : {}", names.join(", ")));
    Fault {
        path: at.into(),
        code: "unknown-setting",
        message: format!("« {key} » n'est pas un réglage de {}", place_of(block)),
        aide: Some(aide),
    }
}

/// Where a block is, said to the reader.
fn place_of(block: &str) -> String {
    match block {
        "scene3d" => "scene-3d ni de scene-hdr".into(),
        "waypoint" => "waypoint".into(),
        "keyframe" | "swarmKeyframe" => "keyframe".into(),
        "background" => "background".into(),
        other => other.into(),
    }
}

/// A word of a list: one, or several in `[ … ]`. A `$name` read by the engine is left as it is.
fn word(v: &mut Value, list: &str, at: &str, key: &str, done: &mut Done) {
    match v {
        Value::Arr(items) => {
            for (i, item) in items.iter_mut().enumerate() {
                word(item, list, &format!("{at}[{i}]"), key, done);
            }
        }
        Value::Str(s) if !s.starts_with('$') => {
            if list == "ease" && s.starts_with("bezier(") && s.ends_with(')') {
                return;
            }
            let pairs = &words().values[list];
            if let Some((_, engine)) = pairs.iter().find(|(en, _)| en == s) {
                *s = engine.clone();
            } else if let Some((en, _)) = pairs.iter().find(|(_, engine)| engine == s) {
                done.faults.push(english_word(at, s, en));
            } else if list != "use" {
                let names: Vec<&str> = pairs.iter().map(|(en, _)| en.as_str()).collect();
                let aide = if list == "genre" {
                    match crate::diag::suggest(s, names.iter().copied()) {
                        Some(sug) => format!("{sug} — l'un de : {}", names.join(", ")),
                        None => format!("l'un de : {}", names.join(", ")),
                    }
                } else {
                    crate::diag::suggest(s, names.iter().copied())
                        .unwrap_or_else(|| format!("l'un de : {}", names.join(", ")))
                };
                done.faults.push(Fault {
                    path: at.into(),
                    code: "unknown-value",
                    message: format!("« {s} » n'est pas une valeur de « {key} »"),
                    aide: Some(aide),
                });
            }
        }
        other if list == "genre" && !matches!(other, Value::Str(_)) => {
            let pairs = &words().values[list];
            let names: Vec<&str> = pairs.iter().map(|(en, _)| en.as_str()).collect();
            done.faults.push(Fault {
                path: at.into(),
                code: "unknown-value",
                message: format!("« {key} » attend un nom de genre"),
                aide: Some(format!("l'un de : {}", names.join(", "))),
            });
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_block_and_list_named_exists() {
        let w = words();
        for (name, settings) in &w.blocks {
            for s in settings {
                let named = match &s.holds {
                    Holds::Anything => vec![],
                    Holds::Block(b) | Holds::List(b) => vec![(b, true)],
                    Holds::Word(v) => vec![(v, false)],
                    Holds::BlockOrWord(b, v) => vec![(b, true), (v, false)],
                };
                for (n, block) in named {
                    let found = if block {
                        w.blocks.contains_key(n)
                    } else {
                        w.values.contains_key(n)
                    };
                    assert!(found, "[{name}] {}: {n} is not described", s.english);
                }
            }
        }
    }

    #[test]
    fn an_english_word_is_never_written_twice_in_a_block() {
        let w = words();
        for (name, settings) in &w.blocks {
            let mut seen = std::collections::HashSet::new();
            for s in settings {
                assert!(seen.insert(&s.english), "[{name}] {} twice", s.english);
            }
        }
        for (name, pairs) in &w.values {
            let mut seen = std::collections::HashSet::new();
            for (en, _) in pairs {
                assert!(seen.insert(en), "[values {name}] {en} twice");
            }
        }
    }
}

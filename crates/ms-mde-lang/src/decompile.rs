//! De film.json au texte MDE : l'outil de migration.
//!
//! La garantie : `compile(decompile(film))` redonne exactement `film`. Un passage qui ne
//! se prête pas à un raccourci est écrit tel quel, dans la forme générale.

use crate::compile::{is_3d, Kind, LAYER_KEYS, PROPS3D_WORDS, ROOT_WORDS, SCENE_WORDS, UNIVERSAL};
use crate::lexer::number;
use crate::value::{fmt_num, quote, Value};

type Obj = Vec<(String, Value)>;

pub fn decompile(v: &Value) -> String {
    let mut w = W { out: String::new() };
    match v {
        Value::Obj(o) => w.root(o),
        other => {
            // Pas un film : on écrit la valeur telle quelle, c'est encore du texte MDE.
            w.out.push_str(&w.inline_or_block(other, Kind::Generic, 0));
            w.out.push('\n');
        }
    }
    w.out
}

struct W {
    out: String,
}

const VALUE_WORDS: [&str; 4] = ["true", "false", "null", "="];

/// Un texte qu'on peut écrire sans guillemets.
pub fn safe_word(s: &str) -> bool {
    !s.is_empty()
        && s.chars().all(|c| {
            !c.is_whitespace() && !c.is_control() && c != '\u{feff}' && !"{}[](),;\"`".contains(c)
        })
        && !s.starts_with("//")
        && !s.starts_with("/*")
        && !s.ends_with(':')
        && s != ":"
        && number(s).is_none()
        && !VALUE_WORDS.contains(&s)
        && (!s.starts_with('$') || reserved_ref(s))
}

fn reserved_ref(s: &str) -> bool {
    ["$assets", "$data", "$voice"]
        .iter()
        .any(|p| s == *p || s.starts_with(&format!("{p}.")))
}

fn is_keyword(k: &str) -> bool {
    UNIVERSAL.contains(&k)
        || ROOT_WORDS.contains(&k)
        || SCENE_WORDS.contains(&k)
        || PROPS3D_WORDS.contains(&k)
        || k == "keyframe"
}

fn key_text(k: &str, kind: Kind) -> String {
    let collides = if kind == Kind::Generic {
        UNIVERSAL.contains(&k)
    } else {
        is_keyword(k)
    };
    if safe_word(k) && !collides && !k.starts_with('$')
        || (k.starts_with('$') && safe_key_dollar(k) && !collides)
    {
        k.to_string()
    } else {
        quote(k)
    }
}

/// `$schema` comme clé : sûr, car une clé n'est jamais lue comme une valeur nommée.
fn safe_key_dollar(k: &str) -> bool {
    k.len() > 1 && k.chars().skip(1).all(|c| c.is_alphanumeric() || c == '_')
}

/// Une valeur comme on l'écrit dans le texte : `#fff`, `"Bonjour à tous"`, `[a, b]`, `{ … }`.
pub fn scalar_text_of(v: &Value) -> String {
    match v {
        Value::Arr(a) => inline_arr(a).unwrap_or_else(|| "[…]".into()),
        Value::Obj(o) => inline_obj(o).unwrap_or_else(|| "{ … }".into()),
        other => scalar_text(other),
    }
}

fn scalar_text(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => if *b { "true" } else { "false" }.into(),
        Value::Num(n) => fmt_num(*n),
        Value::Str(s) => {
            if safe_word(s) {
                s.clone()
            } else {
                quote(s)
            }
        }
        _ => unreachable!("une valeur simple"),
    }
}

/// Un texte de plusieurs lignes (du code, le plus souvent) en bloc : tel qu'il est, indenté avec le film.
/// La fermeture compte un accent grave de plus que la plus longue suite du texte : rien ne la ferme trop tôt.
fn text_block(s: &str, depth: usize) -> String {
    let longest = s.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat((longest + 1).max(3));
    let inner = pad(depth + 1);
    let mut out = format!("{fence}\n");
    for line in s.split('\n') {
        if !line.is_empty() {
            out.push_str(&inner);
            out.push_str(line);
        }
        out.push('\n');
    }
    out.push_str(&inner);
    out.push_str(&fence);
    out
}

fn time_text(v: &Value) -> String {
    match v {
        Value::Num(n) => format!("{}s", fmt_num(*n)),
        other => scalar_text(other),
    }
}

fn pad(depth: usize) -> String {
    "  ".repeat(depth)
}

fn objs(v: &Value) -> Option<Vec<&Obj>> {
    match v {
        Value::Arr(a) if !a.is_empty() => a
            .iter()
            .map(|x| if let Value::Obj(o) = x { Some(o) } else { None })
            .collect(),
        _ => None,
    }
}

fn get<'a>(o: &'a Obj, k: &str) -> Option<&'a Value> {
    o.iter().find(|(k2, _)| k2 == k).map(|(_, v)| v)
}

impl W {
    fn line(&mut self, depth: usize, s: &str) {
        self.out.push_str(&pad(depth));
        self.out.push_str(s);
        self.out.push('\n');
    }

    fn root(&mut self, o: &Obj) {
        let version = mde_version(o);
        for (k, v) in o {
            match k.as_str() {
                "$schema" if version.is_some() => self.line(
                    0,
                    &format!("mde {}", version.as_deref().unwrap_or_default()),
                ),
                "schemaVersion" if version.is_some() => {}
                "scenes"
                    if objs(v).is_some_and(|s| {
                        s.iter()
                            .all(|s| get(s, "id").is_some_and(|i| matches!(i, Value::Str(_))))
                    }) =>
                {
                    for s in objs(v).unwrap_or_default() {
                        self.out.push('\n');
                        self.scene(s);
                    }
                }
                "imports" if imports_sugar(v) => self.imports(v),
                _ => self.statement(0, k, v, Kind::Root),
            }
        }
    }

    fn imports(&mut self, v: &Value) {
        let Value::Obj(o) = v else { return };
        for (section, entries) in o {
            let Value::Obj(entries) = entries else {
                continue;
            };
            for (name, e) in entries {
                if section == "assets" {
                    let Value::Obj(a) = e else { continue };
                    let (t, s) = (get(a, "type"), get(a, "src"));
                    if let (Some(t), Some(s)) = (t, s) {
                        if t.is_scalar() && s.is_scalar() {
                            let rest: Obj = a
                                .iter()
                                .filter(|(k, _)| k != "type" && k != "src")
                                .cloned()
                                .collect();
                            let head = format!(
                                "asset {} {} {}",
                                scalar_text(&Value::Str(name.clone())),
                                scalar_text(t),
                                scalar_text(s)
                            );
                            self.with_block(0, &head, &rest, Kind::Generic);
                            continue;
                        }
                    }
                    self.with_block_forced(
                        0,
                        &format!("asset {}", scalar_text(&Value::Str(name.clone()))),
                        a,
                        Kind::Generic,
                    );
                } else {
                    let text = self.inline_or_block(e, Kind::Generic, 0);
                    self.line(0, &format!("data {name} {text}"));
                }
            }
        }
    }

    fn scene(&mut self, s: &Obj) {
        let mut head = format!(
            "scene {}",
            scalar_text(get(s, "id").unwrap_or(&Value::Null))
        );
        let title = get(s, "title").filter(|t| matches!(t, Value::Str(_)));
        let dur = get(s, "durationSec").filter(|d| matches!(d, Value::Num(_)));
        if let Some(t) = title {
            head.push(' ');
            head.push_str(&quote(t.as_str().unwrap_or_default()));
        }
        if let Some(d) = dur {
            head.push(' ');
            head.push_str(&time_text(d));
        }
        let rest: Obj = s
            .iter()
            .filter(|(k, _)| {
                !(k == "id"
                    || (k == "title" && title.is_some())
                    || (k == "durationSec" && dur.is_some()))
            })
            .cloned()
            .collect();
        if rest.is_empty() {
            self.line(0, &head);
            return;
        }
        self.line(0, &format!("{head} {{"));
        self.body(1, &rest, Kind::Scene);
        self.line(0, "}");
    }

    /// Les instructions d'un bloc, avec les raccourcis permis à cet endroit.
    fn body(&mut self, depth: usize, o: &Obj, kind: Kind) {
        for (k, v) in o {
            match (kind, k.as_str()) {
                (Kind::Scene, "layers") if layers_sugar(v) => {
                    for l in objs(v).unwrap_or_default() {
                        self.layer(depth, l);
                    }
                }
                (Kind::Scene, "cues") if timed(v, "atSec") => {
                    self.items(depth, v, "cue", "atSec", Some("sfx"), Kind::Generic, true)
                }
                (Kind::Props3d | Kind::Layer { three_d: true }, "objets") if objs(v).is_some() => {
                    self.items(depth, v, "object", "forme", None, Kind::Keyed, false)
                }
                (Kind::Props3d | Kind::Layer { three_d: true }, "nuees") if objs(v).is_some() => {
                    self.items(depth, v, "swarm", "genre", None, Kind::Keyed, false)
                }
                (Kind::Props3d | Kind::Layer { three_d: true }, "lumieres")
                    if objs(v).is_some() =>
                {
                    self.items(depth, v, "light", "", None, Kind::Generic, false)
                }
                (Kind::Props3d | Kind::Layer { three_d: true }, "trajet") if timed(v, "a") => {
                    self.items(depth, v, "waypoint", "a", None, Kind::Generic, true)
                }
                (Kind::Keyed, "cles") if timed(v, "a") => {
                    self.items(depth, v, "keyframe", "a", None, Kind::Generic, true)
                }
                _ => self.statement(depth, k, v, kind),
            }
        }
    }

    fn layer(&mut self, depth: usize, l: &Obj) {
        let use_ = get(l, "use").and_then(Value::as_str).unwrap_or_default();
        let three_d = is_3d(use_);
        let head = format!("layer {}", scalar_text(&Value::Str(use_.to_string())));
        let own: Obj = l
            .iter()
            .filter(|(k, _)| LAYER_KEYS.contains(&k.as_str()))
            .cloned()
            .collect();
        let props = get(l, "props");
        let props_kind = if three_d {
            Kind::Props3d
        } else {
            Kind::Generic
        };
        let props_obj: Obj = match props {
            Some(Value::Obj(p)) => p.clone(),
            _ => vec![],
        };
        // Une prop qui porte le nom d'une clé de calque s'écrit dans un bloc `props { … }` à part.
        let apart = matches!(props, Some(Value::Obj(p)) if p.is_empty() || p.iter().any(|(k, _)| LAYER_KEYS.contains(&k.as_str()) || k == "props"));
        if own.is_empty() && props_obj.is_empty() && !apart {
            self.line(depth, &head);
            return;
        }
        self.line(depth, &format!("{head} {{"));
        self.body(depth + 1, &own, Kind::Generic);
        if apart {
            self.with_block_forced(depth + 1, "props", &props_obj, props_kind);
        } else {
            self.body(depth + 1, &props_obj, Kind::Layer { three_d });
        }
        self.line(depth, "}");
    }

    /// `object sphere { … }`, `keyframe 0.6s { … }` : un élément par ligne d'en-tête.
    #[allow(clippy::too_many_arguments)]
    fn items(
        &mut self,
        depth: usize,
        v: &Value,
        word: &str,
        first: &str,
        second: Option<&str>,
        inner: Kind,
        time: bool,
    ) {
        for item in objs(v).unwrap_or_default() {
            let mut head = word.to_string();
            let mut used: Vec<&str> = vec![];
            if let Some(f) = (!first.is_empty()).then(|| get(item, first)).flatten() {
                let text = match f {
                    v if time && v.is_scalar() => Some(time_text(v)),
                    Value::Str(_) | Value::Num(_) | Value::Bool(_) | Value::Null if !time => {
                        Some(scalar_text(f))
                    }
                    Value::Arr(a) if !time && !a.is_empty() && a.iter().all(Value::is_scalar) => {
                        Some(format!(
                            "[{}]",
                            a.iter().map(scalar_text).collect::<Vec<_>>().join(" ")
                        ))
                    }
                    _ => None,
                };
                if let Some(t) = text {
                    head.push(' ');
                    head.push_str(&t);
                    used.push(first);
                    if let Some(s) =
                        second.and_then(|s| get(item, s).filter(|v| v.is_scalar()).map(|v| (s, v)))
                    {
                        head.push(' ');
                        head.push_str(&scalar_text(s.1));
                        used.push(s.0);
                    }
                }
            }
            let rest: Obj = item
                .iter()
                .filter(|(k, _)| !used.contains(&k.as_str()))
                .cloned()
                .collect();
            self.with_block(depth, &head, &rest, inner);
        }
    }

    fn with_block(&mut self, depth: usize, head: &str, rest: &Obj, kind: Kind) {
        if rest.is_empty() {
            self.line(depth, head);
        } else {
            self.with_block_forced(depth, head, rest, kind);
        }
    }

    fn with_block_forced(&mut self, depth: usize, head: &str, rest: &Obj, kind: Kind) {
        if kind == Kind::Generic {
            if let Some(t) = inline_obj(rest) {
                self.line(depth, &format!("{head} {t}"));
                return;
            }
        }
        if rest.is_empty() {
            self.line(depth, &format!("{head} {{}}"));
            return;
        }
        self.line(depth, &format!("{head} {{"));
        self.body(depth + 1, rest, kind);
        self.line(depth, "}");
    }

    fn statement(&mut self, depth: usize, k: &str, v: &Value, kind: Kind) {
        let key = key_text(k, kind);
        match v {
            Value::Arr(a) if inline_values(a) => {
                let vals: Vec<String> = a.iter().map(scalar_text).collect();
                self.line(depth, &format!("{key} {}", vals.join(" ")));
            }
            _ => {
                let text = self.inline_or_block(v, Kind::Generic, depth);
                self.line(depth, &format!("{key} {text}"));
            }
        }
    }

    /// Une valeur, sur une ligne si elle est courte, sinon en bloc indenté.
    fn inline_or_block(&self, v: &Value, kind: Kind, depth: usize) -> String {
        match v {
            Value::Obj(o) => {
                if let Some(t) = inline_obj(o) {
                    return t;
                }
                let mut w = W { out: String::new() };
                w.body(depth + 1, o, kind);
                format!("{{\n{}{}}}", w.out, pad(depth))
            }
            Value::Arr(a) => {
                if a.is_empty() {
                    return "[]".into();
                }
                if let Some(t) = inline_arr(a) {
                    return t;
                }
                let mut s = String::from("[\n");
                for x in a {
                    s.push_str(&pad(depth + 1));
                    s.push_str(&self.inline_or_block(x, Kind::Generic, depth + 1));
                    s.push('\n');
                }
                s.push_str(&pad(depth));
                s.push(']');
                s
            }
            Value::Str(t) if t.contains('\n') => text_block(t, depth),
            other => scalar_text(other),
        }
    }
}

const LINE: usize = 100;

/// `position 0 1.6 7` : quelques valeurs simples à la suite, sans crochets.
fn inline_values(a: &[Value]) -> bool {
    // Des mots seuls à la suite se liraient comme un texte oublié entre guillemets : `[a, b]`.
    let all_words = a.iter().all(|x| {
        matches!(x, Value::Str(s) if scalar_text(x) == *s && s.chars().next().is_some_and(char::is_alphabetic))
    });
    !all_words
        && a.len() >= 2
        && a.len() <= 8
        && a.iter()
            .all(|x| x.is_scalar() && !matches!(x, Value::Str(s) if s.contains('\n')))
        && a.iter().map(|x| scalar_text(x).len() + 1).sum::<usize>() <= LINE
}

fn inline_arr(a: &[Value]) -> Option<String> {
    let parts: Option<Vec<String>> = a
        .iter()
        .map(|x| match x {
            Value::Arr(inner) => inline_arr(inner),
            Value::Obj(o) => inline_obj(o),
            Value::Str(s) if s.contains('\n') => None,
            other => Some(scalar_text(other)),
        })
        .collect();
    let t = format!("[{}]", parts?.join(", "));
    (t.len() <= LINE).then_some(t)
}

fn inline_obj(o: &Obj) -> Option<String> {
    if o.is_empty() {
        return Some("{}".into());
    }
    if o.len() > 6 {
        return None;
    }
    let parts: Option<Vec<String>> = o
        .iter()
        .map(|(k, v)| {
            let val = match v {
                Value::Arr(a) if inline_values(a) => {
                    Some(a.iter().map(scalar_text).collect::<Vec<_>>().join(" "))
                }
                Value::Arr(a) => inline_arr(a),
                Value::Obj(inner) => inline_obj(inner),
                Value::Str(s) if s.contains('\n') => None,
                other => Some(scalar_text(other)),
            };
            val.map(|val| format!("{} {val}", key_text(k, Kind::Generic)))
        })
        .collect();
    let t = format!("{{ {} }}", parts?.join(", "));
    (t.len() <= LINE).then_some(t)
}

fn mde_version(o: &Obj) -> Option<String> {
    let schema = get(o, "$schema")?.as_str()?;
    let n = schema.strip_prefix("mde/v")?;
    let num: f64 = n.parse().ok()?;
    (fmt_num(num) == n && get(o, "schemaVersion")?.as_str()? == format!("{n}.0.0"))
        .then(|| n.to_string())
}

fn imports_sugar(v: &Value) -> bool {
    let Value::Obj(o) = v else { return false };
    !o.is_empty()
        && o.iter().all(|(k, v)| match (k.as_str(), v) {
            ("assets", Value::Obj(a)) => {
                !a.is_empty() && a.iter().all(|(_, x)| matches!(x, Value::Obj(_)))
            }
            ("data", Value::Obj(d)) => {
                !d.is_empty()
                    && d.iter()
                        .all(|(name, _)| safe_word(name) && !name.starts_with('$'))
            }
            _ => false,
        })
}

fn layers_sugar(v: &Value) -> bool {
    objs(v).is_some_and(|ls| {
        ls.iter().all(|l| {
            matches!(get(l, "use"), Some(Value::Str(_)))
                && matches!(get(l, "props"), None | Some(Value::Obj(_)))
                && l.iter()
                    .all(|(k, _)| k == "use" || k == "props" || LAYER_KEYS.contains(&k.as_str()))
        })
    })
}

fn timed(v: &Value, key: &str) -> bool {
    objs(v).is_some_and(|items| {
        items
            .iter()
            .all(|o| get(o, key).is_some_and(Value::is_scalar))
    })
}

//! Une valeur JSON qui garde l'ordre des clés, sans dépendance.

use crate::lexer::number;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Value>),
    Obj(Vec<(String, Value)>),
}

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Obj(o) => o.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut Value> {
        match self {
            Value::Obj(o) => o.iter_mut().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_num(&self) -> Option<f64> {
        match self {
            Value::Num(n) => Some(*n),
            _ => None,
        }
    }

    pub fn is_scalar(&self) -> bool {
        !matches!(self, Value::Arr(_) | Value::Obj(_))
    }

    /// Égalité au sens de JSON : l'ordre des clés d'un objet ne compte pas.
    pub fn same(&self, other: &Value) -> bool {
        match (self, other) {
            (Value::Obj(a), Value::Obj(b)) => {
                a.len() == b.len()
                    && a.iter().all(|(k, v)| {
                        b.iter()
                            .find(|(k2, _)| k2 == k)
                            .is_some_and(|(_, v2)| v.same(v2))
                    })
            }
            (Value::Arr(a), Value::Arr(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.same(y))
            }
            (Value::Num(a), Value::Num(b)) => a == b || (a - b).abs() <= 1e-9 * a.abs().max(1.0),
            _ => self == other,
        }
    }

    /// La première différence avec `other`, sous forme de chemin, pour les tests.
    pub fn first_difference(&self, other: &Value, path: &str) -> Option<String> {
        match (self, other) {
            (Value::Obj(a), Value::Obj(b)) => {
                for (k, v) in a {
                    let p = join_key(path, k);
                    match b.iter().find(|(k2, _)| k2 == k) {
                        None => return Some(format!("{p} manque à droite")),
                        Some((_, v2)) => {
                            if let Some(d) = v.first_difference(v2, &p) {
                                return Some(d);
                            }
                        }
                    }
                }
                b.iter()
                    .find(|(k, _)| !a.iter().any(|(k2, _)| k2 == k))
                    .map(|(k, _)| format!("{} manque à gauche", join_key(path, k)))
            }
            (Value::Arr(a), Value::Arr(b)) => {
                if a.len() != b.len() {
                    return Some(format!("{path}: {} éléments contre {}", a.len(), b.len()));
                }
                a.iter()
                    .zip(b)
                    .enumerate()
                    .find_map(|(i, (x, y))| x.first_difference(y, &format!("{path}[{i}]")))
            }
            _ if self.same(other) => None,
            _ => Some(format!(
                "{path}: {} contre {}",
                to_json(self, false),
                to_json(other, false)
            )),
        }
    }
}

pub fn join_key(path: &str, key: &str) -> String {
    if path.is_empty() {
        key.to_string()
    } else {
        format!("{path}.{key}")
    }
}

/// Le nombre le plus court qui redonne la même valeur.
pub fn fmt_num(n: f64) -> String {
    if n == 0.0 {
        return "0".into();
    }
    if n.fract() == 0.0 && n.abs() < 1e16 {
        return format!("{}", n as i64);
    }
    format!("{n}")
}

pub fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// JSON, lisible (`pretty`) ou compact. Les tableaux de nombres et de mots tiennent sur une ligne.
pub fn to_json(v: &Value, pretty: bool) -> String {
    let mut out = String::new();
    write_json(v, pretty, 0, &mut out);
    out
}

fn write_json(v: &Value, pretty: bool, depth: usize, out: &mut String) {
    let pad = |d: usize| "  ".repeat(d);
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Num(n) => out.push_str(&fmt_num(*n)),
        Value::Str(s) => out.push_str(&quote(s)),
        Value::Arr(a) => {
            if a.is_empty() {
                out.push_str("[]");
            } else if !pretty || a.iter().all(Value::is_scalar) {
                out.push('[');
                for (i, x) in a.iter().enumerate() {
                    if i > 0 {
                        out.push_str(if pretty { ", " } else { "," });
                    }
                    write_json(x, pretty, depth, out);
                }
                out.push(']');
            } else {
                out.push_str("[\n");
                for (i, x) in a.iter().enumerate() {
                    out.push_str(&pad(depth + 1));
                    write_json(x, pretty, depth + 1, out);
                    if i + 1 < a.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                out.push_str(&pad(depth));
                out.push(']');
            }
        }
        Value::Obj(o) => {
            if o.is_empty() {
                out.push_str("{}");
            } else if !pretty {
                out.push('{');
                for (i, (k, x)) in o.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    out.push_str(&quote(k));
                    out.push(':');
                    write_json(x, false, depth, out);
                }
                out.push('}');
            } else {
                out.push_str("{\n");
                for (i, (k, x)) in o.iter().enumerate() {
                    out.push_str(&pad(depth + 1));
                    out.push_str(&quote(k));
                    out.push_str(": ");
                    write_json(x, true, depth + 1, out);
                    if i + 1 < o.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                out.push_str(&pad(depth));
                out.push('}');
            }
        }
    }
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

/// Une valeur comme on l'écrit dans le texte, en court, pour un message.
pub fn short_text(v: &Value) -> String {
    match v {
        Value::Str(s) if safe_word(s) => s.clone(),
        Value::Arr(a) if a.iter().all(Value::is_scalar) => {
            let all: Vec<String> = a.iter().map(short_text).collect();
            format!("[{}]", all.join(", "))
        }
        Value::Arr(_) => "[…]".into(),
        Value::Obj(_) => "{ … }".into(),
        other => to_json(other, false),
    }
}

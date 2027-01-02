//! Ce qui ne va pas : où, pourquoi, et comment le corriger.

use crate::anglais::Lang;
use crate::value::{quote, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Clone, Debug)]
pub struct Diag {
    pub severity: Severity,
    /// Un code stable, pour les IA et les tests : `unknown-setting`, `duplicate`…
    pub code: &'static str,
    pub message: String,
    /// La correction proposée, quand il y en a une.
    pub aide: Option<String>,
    pub file: String,
    pub line: u32,
    pub col: u32,
}

impl Diag {
    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }

    /// `film.mdsl:12:5: erreur [duplicate] …`, puis la ligne du texte et un repère sous la faute.
    pub fn render(&self, source: Option<&str>) -> String {
        self.render_in(source, Lang::Fr)
    }

    pub fn render_in(&self, source: Option<&str>, lang: Lang) -> String {
        let (level, help) = match (self.severity, lang) {
            (Severity::Error, Lang::Fr) => ("erreur", "aide :"),
            (Severity::Warning, Lang::Fr) => ("attention", "aide :"),
            (Severity::Error, Lang::En) => ("error", "help:"),
            (Severity::Warning, Lang::En) => ("warning", "help:"),
        };
        let mut out = format!(
            "{}:{}:{}: {level} [{}] {}",
            self.file,
            self.line,
            self.col,
            self.code,
            lang.say(&self.message)
        );
        if let Some(text) = source.and_then(|s| s.lines().nth(self.line.saturating_sub(1) as usize))
        {
            let n = self.line.to_string();
            out.push_str(&format!(
                "\n {n} | {text}\n {} | {}^",
                " ".repeat(n.len()),
                {
                    let upto: String = text
                        .chars()
                        .take(self.col.saturating_sub(1) as usize)
                        .collect();
                    upto.chars()
                        .map(|c| if c == '\t' { '\t' } else { ' ' })
                        .collect::<String>()
                }
            ));
        }
        if let Some(a) = &self.aide {
            out.push_str(&format!("\n {help} {}", lang.say(a)));
        }
        out
    }

    pub fn to_value(&self, lang: Lang) -> Value {
        let mut o = vec![
            (
                "severity".to_string(),
                Value::Str(
                    match self.severity {
                        Severity::Error => "error",
                        Severity::Warning => "warning",
                    }
                    .into(),
                ),
            ),
            ("code".into(), Value::Str(self.code.into())),
            ("message".into(), Value::Str(lang.say(&self.message))),
            ("file".into(), Value::Str(self.file.clone())),
            ("line".into(), Value::Num(self.line as f64)),
            ("col".into(), Value::Num(self.col as f64)),
        ];
        if let Some(a) = &self.aide {
            o.push(("suggestion".into(), Value::Str(lang.say(a))));
        }
        if let Some(rule) = crate::explain::one_line(self.code, lang) {
            o.push(("explain".into(), Value::Str(rule)));
        }
        Value::Obj(o)
    }
}

/// Le mot connu le plus proche, s'il est assez proche pour être une faute de frappe.
pub fn closest<'a>(word: &str, candidates: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let w = word.to_lowercase();
    candidates
        .into_iter()
        .map(|c| (distance(&w, &c.to_lowercase()), c))
        .filter(|(d, c)| *d <= (c.chars().count().max(word.chars().count()) / 3).max(1))
        .min_by_key(|(d, _)| *d)
        .map(|(_, c)| c)
}

pub fn suggest<'a>(word: &str, candidates: impl IntoIterator<Item = &'a str>) -> Option<String> {
    closest(word, candidates).map(|c| format!("vouliez-vous dire {}", quote_word(c)))
}

fn quote_word(w: &str) -> String {
    if w.chars().all(|c| c.is_alphanumeric() || "-_$.".contains(c)) {
        format!("« {w} »")
    } else {
        quote(w)
    }
}

fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        prev = cur;
    }
    prev[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_typo() {
        assert_eq!(closest("layr", ["layer", "scene", "cue"]), Some("layer"));
        assert_eq!(closest("zzzz", ["layer", "scene"]), None);
    }
}

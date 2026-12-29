//! Les promesses de la personne : `film.promises.mdsl`, à côté du film.
//!
//! Idée prise à Rattle : la promesse est rangée à part de ce qui la tient, pour que l'IA corrige le
//! film et jamais la promesse. Motion Studio refuse que l'IA écrive ce fichier.
//!
//! ```text
//! promise "Moins d'une minute" { max-duration 60s }
//! promise "Format vertical" { format 9:16 }
//! promise "Le logo à la fin" { in-scene last, uses ./logo.tsx }
//! ```
//!
//! Ce sont des vérifications du film écrit, avant le rendu : elles ne disent rien de l'image.

use crate::compile::Output;
use crate::diag::{suggest, Diag, Severity};
use crate::value::Value;

/// Ce qu'une promesse peut dire.
pub const WORDS: [&str; 11] = [
    "format",
    "fps",
    "captions",
    "max-duration",
    "min-duration",
    "min-scenes",
    "max-scenes",
    "uses",
    "never-uses",
    "in-scene",
    "title",
];

/// Vérifie chaque promesse sur le film compilé. Les erreurs pointent la ligne de la promesse.
pub fn check(film: &Value, promises: &Output) -> Vec<Diag> {
    let mut out = vec![];
    let Some(Value::Arr(list)) = promises.value.get("promises") else {
        return out;
    };
    for (i, p) in list.iter().enumerate() {
        let (file, line, col) = where_(promises, &format!("promises[{i}]"));
        let title = p
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or("sans titre")
            .to_string();
        let at = (file.as_str(), line, col);
        let Value::Obj(rules) = p else { continue };
        for (k, _) in rules {
            if !WORDS.contains(&k.as_str()) {
                let aide = suggest(k, WORDS.iter().copied())
                    .or_else(|| Some(format!("une promesse dit : {}", WORDS.join(", "))));
                push(
                    &mut out,
                    at,
                    Severity::Error,
                    "promesse",
                    format!("« {title} » : « {k} » n'est pas une promesse connue"),
                    aide,
                );
            }
        }
        let scenes: Vec<&Value> = match film.get("scenes") {
            Some(Value::Arr(s)) => s.iter().collect(),
            _ => vec![],
        };
        // La cible : le film entier, ou une scène.
        let target: Option<(&Value, String)> = match p.get("in-scene") {
            None => None,
            Some(Value::Str(id)) => {
                let found = match id.as_str() {
                    "first" => scenes.first().copied(),
                    "last" => scenes.last().copied(),
                    _ => scenes
                        .iter()
                        .copied()
                        .find(|s| s.get("id").and_then(Value::as_str) == Some(id)),
                };
                match found {
                    Some(s) => Some((s, format!("la scène {}", scene_id(s)))),
                    None => {
                        push(
                            &mut out,
                            at,
                            Severity::Error,
                            "promesse-non-tenue",
                            format!("« {title} » : le film n'a pas de scène « {id} »"),
                            Some(KEEP.into()),
                        );
                        continue;
                    }
                }
            }
            Some(_) => {
                push(
                    &mut out,
                    at,
                    Severity::Error,
                    "promesse",
                    format!("« {title} » : in-scene attend l'id d'une scène, first ou last"),
                    None,
                );
                continue;
            }
        };
        let in_scene: Vec<&Value> = match &target {
            Some((s, _)) => vec![*s],
            None => scenes.clone(),
        };
        let who = target
            .as_ref()
            .map_or_else(|| "le film".to_string(), |(_, n)| n.clone());
        let direction = |k: &str| film.get("direction").and_then(|d| d.get(k)).cloned();
        if let Some(want) = p.get("format") {
            let have = direction("format");
            if have.as_ref() != Some(want) {
                broken(
                    &mut out,
                    at,
                    &title,
                    format!(
                        "le format est {}, la promesse dit {}",
                        have.map_or("absent".into(), |v| text(&v)),
                        text(want)
                    ),
                );
            }
        }
        if let Some(Value::Num(want)) = p.get("fps") {
            let have = direction("fps");
            if have != Some(Value::Num(*want)) {
                broken(
                    &mut out,
                    at,
                    &title,
                    format!(
                        "fps vaut {}, la promesse dit {}",
                        have.map_or("absent".into(), |v| text(&v)),
                        text(&Value::Num(*want))
                    ),
                );
            }
        }
        if let Some(Value::Bool(want)) = p.get("captions") {
            let have = direction("captions");
            if matches!(have, Some(Value::Bool(true))) != *want {
                broken(
                    &mut out,
                    at,
                    &title,
                    format!(
                        "les sous-titres sont {}, la promesse dit {}",
                        if *want { "absents" } else { "présents" },
                        if *want { "présents" } else { "absents" }
                    ),
                );
            }
        }
        let duration: Option<f64> = in_scene
            .iter()
            .map(|s| s.get("durationSec").and_then(Value::as_num))
            .sum();
        for (key, longer) in [("max-duration", true), ("min-duration", false)] {
            let Some(Value::Num(limit)) = p.get(key) else {
                continue;
            };
            match duration {
                None => push(
                    &mut out,
                    at,
                    Severity::Warning,
                    "promesse",
                    format!(
                        "« {title} » : la durée de {who} n'est pas connue avant le rendu (scène sans durationSec)"
                    ),
                    None,
                ),
                Some(d) if longer && d > *limit + 1e-9 => broken(&mut out, at, &title, format!(
                    "{who} dure {} s, la promesse dit au plus {} s",
                    secs(d),
                    secs(*limit)
                )),
                Some(d) if !longer && d + 1e-9 < *limit => broken(&mut out, at, &title, format!(
                    "{who} dure {} s, la promesse dit au moins {} s",
                    secs(d),
                    secs(*limit)
                )),
                _ => {}
            }
        }
        for (key, more) in [("min-scenes", false), ("max-scenes", true)] {
            if let Some(Value::Num(n)) = p.get(key) {
                let have = scenes.len() as f64;
                if (more && have > *n) || (!more && have < *n) {
                    broken(
                        &mut out,
                        at,
                        &title,
                        format!(
                            "le film a {} scènes, la promesse dit {} {}",
                            scenes.len(),
                            if more { "au plus" } else { "au moins" },
                            secs(*n)
                        ),
                    );
                }
            }
        }
        let uses: Vec<String> = in_scene.iter().flat_map(|s| layer_uses(s)).collect();
        for want in words(p.get("uses")) {
            if !uses.contains(&want) {
                broken(
                    &mut out,
                    at,
                    &title,
                    format!("{who} n'a pas de layer {want}"),
                );
            }
        }
        for never in words(p.get("never-uses")) {
            if uses.contains(&never) {
                broken(&mut out, at, &title, format!("{who} a un layer {never}"));
            }
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn push(
    out: &mut Vec<Diag>,
    at: (&str, u32, u32),
    severity: Severity,
    code: &'static str,
    message: String,
    aide: Option<String>,
) {
    out.push(Diag {
        severity,
        code,
        message,
        aide,
        file: at.0.to_string(),
        line: at.1,
        col: at.2,
    });
}

fn broken(out: &mut Vec<Diag>, at: (&str, u32, u32), title: &str, message: String) {
    push(
        out,
        at,
        Severity::Error,
        "promesse-non-tenue",
        format!("« {title} » : {message}"),
        Some(KEEP.into()),
    );
}

const KEEP: &str = "corrigez le film, pas la promesse : elle se change seulement avec la personne";

fn where_(o: &Output, path: &str) -> (String, u32, u32) {
    let at = o.locate(path).unwrap_or("film.promises.mdsl:1:1");
    let mut parts = at.rsplitn(3, ':');
    let col = parts.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    let line = parts.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    let file = parts.next().unwrap_or("film.promises.mdsl").to_string();
    (file, line, col)
}

fn scene_id(s: &Value) -> String {
    s.get("id")
        .and_then(Value::as_str)
        .unwrap_or("sans id")
        .to_string()
}

fn layer_uses(s: &Value) -> Vec<String> {
    match s.get("layers") {
        Some(Value::Arr(ls)) => ls
            .iter()
            .filter_map(|l| l.get("use").and_then(Value::as_str).map(str::to_string))
            .collect(),
        _ => vec![],
    }
}

fn words(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::Str(s)) => vec![s.clone()],
        Some(Value::Arr(a)) => a
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect(),
        _ => vec![],
    }
}

fn text(v: &Value) -> String {
    match v {
        Value::Str(s) => s.clone(),
        other => crate::types::show(other),
    }
}

fn secs(n: f64) -> String {
    let r = (n * 100.0).round() / 100.0;
    if r.fract() == 0.0 {
        format!("{}", r as i64)
    } else {
        format!("{r}")
    }
}

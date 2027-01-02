//! Les types des paramètres : ce qu'un `template` ou un composant (`extern`) accepte.
//!
//! Pensés pour les IA : peu de mots, et une erreur qui dit ce qui était attendu.
//!
//! ```text
//! template titre(texte: text, taille: number 40..200 = 120, style: neon|papier = neon) { … }
//! extern ./titre.tsx { texte: text, couleur: color = #ffffff, de: time }
//! ```

use crate::value::Value;

/// Les noms de type qu'on peut écrire, pour l'aide.
pub const NAMES: [&str; 11] = [
    "text", "number", "time", "length", "angle", "color", "bool", "list", "block", "path", "any",
];

#[derive(Clone, Debug, PartialEq)]
pub enum Ty {
    Text,
    /// Un nombre, et l'intervalle permis quand il est donné (bornes comprises).
    Number(Option<(f64, f64)>),
    /// Des secondes dans film.json.
    Time(Option<(f64, f64)>),
    /// Des mètres dans film.json.
    Length(Option<(f64, f64)>),
    /// Des degrés dans film.json.
    Angle(Option<(f64, f64)>),
    Color,
    Bool,
    List,
    Block,
    Path,
    Any,
    /// Un mot parmi ceux-ci : `neon|papier|nuit`.
    OneOf(Vec<String>),
}

/// Lit un type écrit en mots : `number`, `number 40..200`, `time 0.5s..10s`, `neon|papier`.
pub fn parse(words: &[String]) -> Result<Ty, String> {
    let Some(first) = words.first() else {
        return Err(format!(
            "un type est attendu après « : » ({})",
            NAMES.join(", ")
        ));
    };
    let range = match words.get(1) {
        Some(r) => Some(parse_range(r)?),
        None => None,
    };
    if words.len() > 2 {
        return Err(format!(
            "« {} » : un type tient en un ou deux mots",
            words.join(" ")
        ));
    }
    let ranged = |t: fn(Option<(f64, f64)>) -> Ty| Ok(t(range));
    let plain = |t: Ty| {
        if range.is_some() {
            Err(format!("« {first} » ne prend pas d'intervalle"))
        } else {
            Ok(t)
        }
    };
    match first.as_str() {
        "text" => plain(Ty::Text),
        "number" => ranged(Ty::Number),
        "time" => ranged(Ty::Time),
        "length" => ranged(Ty::Length),
        "angle" => ranged(Ty::Angle),
        "color" => plain(Ty::Color),
        "bool" => plain(Ty::Bool),
        "list" => plain(Ty::List),
        "block" => plain(Ty::Block),
        "path" => plain(Ty::Path),
        "any" => plain(Ty::Any),
        w if w.contains('|') => {
            let options: Vec<String> = w
                .split('|')
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect();
            if options.len() < 2 {
                return Err(format!("« {w} » : au moins deux choix, séparés par |"));
            }
            plain(Ty::OneOf(options))
        }
        w => Err(format!(
            "« {w} » n'est pas un type ; les types : {}, ou des choix a|b|c",
            NAMES.join(", ")
        )),
    }
}

/// `40..200`, `0.5s..10s`, `-90deg..90deg` : deux bornes, unités converties comme dans le film.
fn parse_range(w: &str) -> Result<(f64, f64), String> {
    let (a, b) = w
        .split_once("..")
        .ok_or_else(|| format!("« {w} » : un intervalle s'écrit min..max, par exemple 40..200"))?;
    let (a, b) = (
        number(a).ok_or_else(|| format!("« {a} » n'est pas un nombre"))?,
        number(b).ok_or_else(|| format!("« {b} » n'est pas un nombre"))?,
    );
    if a > b {
        return Err(format!("« {w} » : la première borne dépasse la seconde"));
    }
    Ok((a, b))
}

/// Un nombre avec son unité, converti dans l'unité de film.json.
pub fn number(s: &str) -> Option<f64> {
    let units: [(&str, f64); 8] = [
        ("min", 60.0),
        ("ms", 0.001),
        ("cm", 0.01),
        ("mm", 0.001),
        ("deg", 1.0),
        ("rad", 180.0 / std::f64::consts::PI),
        ("s", 1.0),
        ("m", 1.0),
    ];
    for (u, k) in units {
        if let Some(n) = s.strip_suffix(u) {
            if let Ok(x) = n.parse::<f64>() {
                return Some(x * k);
            }
        }
    }
    s.parse().ok()
}

impl Ty {
    /// Ce qui est attendu, dit simplement : « un nombre entre 40 et 200 ».
    pub fn describe(&self) -> String {
        let range = |what: &str, r: &Option<(f64, f64)>, unit: &str| match r {
            Some((a, b)) => format!("{what} entre {}{unit} et {}{unit}", fmt(*a), fmt(*b)),
            None => what.to_string(),
        };
        match self {
            Ty::Text => "un texte".into(),
            Ty::Number(r) => range("un nombre", r, ""),
            Ty::Time(r) => range("une durée", r, " s"),
            Ty::Length(r) => range("une longueur", r, " m"),
            Ty::Angle(r) => range("un angle", r, "°"),
            Ty::Color => "une couleur (#rrggbb ou un nom)".into(),
            Ty::Bool => "true ou false".into(),
            Ty::List => "une liste [ … ]".into(),
            Ty::Block => "un bloc { … }".into(),
            Ty::Path => "un chemin ./fichier".into(),
            Ty::Any => "une valeur".into(),
            Ty::OneOf(o) => format!("l'un de : {}", o.join(", ")),
        }
    }

    /// `Ok` si la valeur convient ; sinon ce qui ne va pas.
    pub fn check(&self, v: &Value) -> Result<(), String> {
        let bad = || {
            Err(format!(
                "{} attendu, reçu {}",
                self.describe(),
                crate::types::show(v)
            ))
        };
        let in_range = |n: f64, r: &Option<(f64, f64)>| match r {
            Some((a, b)) if n < *a || n > *b => bad(),
            _ => Ok(()),
        };
        match (self, v) {
            (Ty::Any, _) => Ok(()),
            (Ty::Text, Value::Str(_)) => Ok(()),
            (Ty::Number(r) | Ty::Time(r) | Ty::Length(r) | Ty::Angle(r), Value::Num(n)) => {
                in_range(*n, r)
            }
            (Ty::Color, Value::Str(s)) => {
                let hex = s.strip_prefix('#').is_some_and(|h| {
                    matches!(h.len(), 3 | 4 | 6 | 8) && h.chars().all(|c| c.is_ascii_hexdigit())
                });
                let name = !s.starts_with('#') && s.chars().all(|c| c.is_ascii_alphabetic());
                // Une formule du moteur ou une variable du composant reste permise.
                let computed =
                    s.starts_with("rgb") || s.starts_with("hsl") || s.starts_with("var(");
                if hex || name || computed {
                    Ok(())
                } else {
                    bad()
                }
            }
            (Ty::Bool, Value::Bool(_)) => Ok(()),
            (Ty::List, Value::Arr(_)) => Ok(()),
            (Ty::Block, Value::Obj(_)) => Ok(()),
            (Ty::Path, Value::Str(s))
                if s.starts_with("./") || s.starts_with("../") || s.starts_with('$') =>
            {
                Ok(())
            }
            (Ty::OneOf(o), Value::Str(s)) if o.contains(s) => Ok(()),
            // `$assets.rue` et `$data.ventes` sont lus par le moteur : leur type n'est pas connu ici.
            (_, Value::Str(s))
                if s.starts_with("$assets.")
                    || s.starts_with("$data.")
                    || s.starts_with("$voice.") =>
            {
                Ok(())
            }
            _ => bad(),
        }
    }
}

/// Une valeur, en peu de mots, pour un message.
pub fn show(v: &Value) -> String {
    match v {
        Value::Str(s) if s.chars().count() > 24 => {
            format!("« {}… »", s.chars().take(24).collect::<String>())
        }
        Value::Str(s) => format!("« {s} »"),
        Value::Num(n) => fmt(*n),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
        Value::Arr(a) => format!("une liste de {}", a.len()),
        Value::Obj(_) => "un bloc".into(),
    }
}

fn fmt(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(s: &str) -> Vec<String> {
        s.split_whitespace().map(str::to_string).collect()
    }

    #[test]
    fn reads_types_and_ranges() {
        assert_eq!(parse(&w("text")), Ok(Ty::Text));
        assert_eq!(
            parse(&w("number 40..200")),
            Ok(Ty::Number(Some((40.0, 200.0))))
        );
        assert_eq!(parse(&w("time 500ms..2s")), Ok(Ty::Time(Some((0.5, 2.0)))));
        assert_eq!(
            parse(&w("neon|papier")),
            Ok(Ty::OneOf(vec!["neon".into(), "papier".into()]))
        );
        assert!(parse(&w("texte")).unwrap_err().contains("text"));
        assert!(parse(&w("color 1..2")).is_err());
    }

    #[test]
    fn checks_values() {
        assert!(Ty::Number(Some((40.0, 200.0)))
            .check(&Value::Num(900.0))
            .is_err());
        assert!(Ty::Number(Some((40.0, 200.0)))
            .check(&Value::Num(120.0))
            .is_ok());
        assert!(Ty::Color.check(&Value::Str("#ff4d12".into())).is_ok());
        assert!(Ty::Color.check(&Value::Str("#ff4d1".into())).is_err());
        assert!(Ty::Text.check(&Value::Num(3.0)).is_err());
        assert!(Ty::Path.check(&Value::Str("$assets.rue".into())).is_ok());
    }
}

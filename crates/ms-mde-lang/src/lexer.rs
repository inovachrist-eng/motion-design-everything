//! Découpe le texte en mots. Entre parenthèses, on lit un calcul ; ailleurs, des valeurs.

use crate::diag::{Diag, Severity};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unit {
    S,
    Ms,
    Min,
    Beat,
    M,
    Cm,
    Mm,
    Deg,
    Rad,
    Db,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dim {
    Time,
    Length,
    Angle,
    Level,
}

impl Unit {
    pub fn parse(s: &str) -> Option<Unit> {
        Some(match s {
            "s" => Unit::S,
            "ms" => Unit::Ms,
            "min" => Unit::Min,
            "b" | "beat" => Unit::Beat,
            "m" => Unit::M,
            "cm" => Unit::Cm,
            "mm" => Unit::Mm,
            "deg" => Unit::Deg,
            "rad" => Unit::Rad,
            "dB" | "db" => Unit::Db,
            _ => return None,
        })
    }

    /// En secondes, en mètres, en degrés ou en décibels : les unités de film.json.
    pub fn to_base(self, n: f64) -> f64 {
        match self {
            Unit::S | Unit::Beat | Unit::M | Unit::Deg | Unit::Db => n,
            Unit::Ms | Unit::Mm => n / 1000.0,
            Unit::Min => n * 60.0,
            Unit::Cm => n / 100.0,
            Unit::Rad => n.to_degrees(),
        }
    }

    pub fn dim(self) -> Dim {
        match self {
            Unit::S | Unit::Ms | Unit::Min | Unit::Beat => Dim::Time,
            Unit::M | Unit::Cm | Unit::Mm => Dim::Length,
            Unit::Deg | Unit::Rad => Dim::Angle,
            Unit::Db => Dim::Level,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    LBrace,
    RBrace,
    LBrack,
    RBrack,
    LParen,
    RParen,
    Comma,
    Semi,
    Newline,
    Colon,
    Eq,
    /// Entre guillemets, ou entre accents graves (texte brut, sur plusieurs lignes).
    Str(String),
    /// Déjà converti dans l'unité de film.json ; l'unité écrite est gardée pour vérifier la clé.
    Num(f64, Option<Unit>),
    Word(String),
    /// `+ - * / %` dans un calcul.
    Op(char),
    /// `== != < > <= >=` dans un calcul.
    Cmp(&'static str),
    Eof,
}

#[derive(Clone, Debug)]
pub struct Token {
    pub tok: Tok,
    pub line: u32,
    pub col: u32,
}

pub fn lex(text: &str, file: &str, diags: &mut Vec<Diag>) -> Vec<Token> {
    let chars: Vec<char> = text.chars().collect();
    let mut out: Vec<Token> = Vec::new();
    let (mut i, mut line, mut col) = (0usize, 1u32, 1u32);
    let mut paren = 0usize;
    // Les parenthèses de `template nom( … )` : des paramètres, lus comme des valeurs, pas un calcul.
    let mut signature = 0usize;
    let err = |diags: &mut Vec<Diag>, line, col, code, message: String, aide: Option<&str>| {
        diags.push(Diag {
            severity: Severity::Error,
            code,
            message,
            aide: aide.map(str::to_string),
            file: file.to_string(),
            line,
            col,
        })
    };

    macro_rules! bump {
        () => {{
            if chars[i] == '\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
            i += 1;
        }};
    }

    while i < chars.len() {
        let c = chars[i];
        let (l0, c0) = (line, col);
        let push = |out: &mut Vec<Token>, tok| {
            out.push(Token {
                tok,
                line: l0,
                col: c0,
            })
        };
        // Espaces et commentaires.
        if c == '\n' {
            bump!();
            if paren == 0 && !matches!(out.last().map(|t| &t.tok), Some(Tok::Newline) | None) {
                push(&mut out, Tok::Newline);
            }
            continue;
        }
        if c.is_whitespace() || c == '\u{feff}' {
            bump!();
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                bump!();
            }
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'*') {
            bump!();
            bump!();
            while i < chars.len() && !(chars[i] == '*' && chars.get(i + 1) == Some(&'/')) {
                bump!();
            }
            if i >= chars.len() {
                err(
                    diags,
                    l0,
                    c0,
                    "open-comment",
                    "commentaire /* jamais fermé".into(),
                    Some("ajoutez */ à la fin du commentaire"),
                );
            } else {
                bump!();
                bump!();
            }
            continue;
        }
        // Signes.
        let single = match c {
            '{' => Some(Tok::LBrace),
            '}' => Some(Tok::RBrace),
            '[' => Some(Tok::LBrack),
            ']' => Some(Tok::RBrack),
            '(' => Some(Tok::LParen),
            ')' => Some(Tok::RParen),
            ',' => Some(Tok::Comma),
            ';' => Some(Tok::Semi),
            _ => None,
        };
        if let Some(t) = single {
            let after_template = paren == 0
                && signature == 0
                && matches!(
                    out.iter().rev().take(2).collect::<Vec<_>>().as_slice(),
                    [Token { tok: Tok::Word(_), .. }, Token { tok: Tok::Word(k), .. }] if k == "template"
                );
            match t {
                Tok::LParen if after_template => signature += 1,
                Tok::LParen => paren += 1,
                Tok::RParen if paren == 0 && signature > 0 => signature -= 1,
                Tok::RParen => paren = paren.saturating_sub(1),
                _ => {}
            }
            bump!();
            push(&mut out, t);
            continue;
        }
        if c == '"' {
            bump!();
            let mut s = String::new();
            let mut closed = false;
            while i < chars.len() {
                let d = chars[i];
                if d == '"' {
                    bump!();
                    closed = true;
                    break;
                }
                if d == '\n' {
                    break;
                }
                if d == '\\' {
                    bump!();
                    let Some(&e) = chars.get(i) else { break };
                    bump!();
                    match e {
                        'n' => s.push('\n'),
                        't' => s.push('\t'),
                        'r' => s.push('\r'),
                        'b' => s.push('\u{8}'),
                        'f' => s.push('\u{c}'),
                        'u' => {
                            let hex: String = chars[i..chars.len().min(i + 4)].iter().collect();
                            match u32::from_str_radix(&hex, 16) {
                                Ok(mut code) if hex.len() == 4 => {
                                    for _ in 0..4 {
                                        bump!();
                                    }
                                    // Une paire de substitution UTF-16.
                                    if (0xD800..0xDC00).contains(&code)
                                        && chars.get(i) == Some(&'\\')
                                        && chars.get(i + 1) == Some(&'u')
                                    {
                                        let low: String =
                                            chars[i + 2..chars.len().min(i + 6)].iter().collect();
                                        if let Ok(lo) = u32::from_str_radix(&low, 16) {
                                            if (0xDC00..0xE000).contains(&lo) {
                                                code = 0x10000
                                                    + ((code - 0xD800) << 10)
                                                    + (lo - 0xDC00);
                                                for _ in 0..6 {
                                                    bump!();
                                                }
                                            }
                                        }
                                    }
                                    s.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                                }
                                _ => err(
                                    diags,
                                    line,
                                    col,
                                    "escape",
                                    "\\u attend quatre chiffres hexadécimaux".into(),
                                    None,
                                ),
                            }
                        }
                        other => s.push(other),
                    }
                    continue;
                }
                s.push(d);
                bump!();
            }
            if !closed {
                err(diags, l0, c0, "open-text", "texte entre guillemets jamais fermé sur cette ligne".into(), Some("fermez le guillemet, ou écrivez un texte de plusieurs lignes entre accents graves `…`"));
            }
            push(&mut out, Tok::Str(s));
            continue;
        }
        if c == '`' {
            // Du code ou un long texte, gardé tel quel : `…`, ou un bloc ``` … ``` sur plusieurs lignes.
            match raw_text(&chars, i) {
                Ok((text, end)) => {
                    while i < end {
                        bump!();
                    }
                    push(&mut out, Tok::Str(text));
                }
                Err((end, message, aide)) => {
                    err(diags, l0, c0, "open-text", message, Some(aide));
                    while i < end {
                        bump!();
                    }
                    push(&mut out, Tok::Str(String::new()));
                }
            }
            continue;
        }
        if paren > 0 {
            // Un calcul : nombres, $noms, fonctions, opérateurs.
            if "+-*/%".contains(c) {
                bump!();
                push(&mut out, Tok::Op(c));
                continue;
            }
            let two: String = chars[i..chars.len().min(i + 2)].iter().collect();
            let cmp = match two.as_str() {
                "==" => Some("=="),
                "!=" => Some("!="),
                "<=" => Some("<="),
                ">=" => Some(">="),
                _ if c == '<' => Some("<"),
                _ if c == '>' => Some(">"),
                _ => None,
            };
            if let Some(op) = cmp {
                for _ in 0..op.len() {
                    bump!();
                }
                push(&mut out, Tok::Cmp(op));
                continue;
            }
            if c == '=' {
                bump!();
                push(&mut out, Tok::Eq);
                continue;
            }
            if c == '#' {
                let mut s = String::new();
                while i < chars.len() && (chars[i] == '#' || chars[i].is_ascii_alphanumeric()) {
                    s.push(chars[i]);
                    bump!();
                }
                push(&mut out, Tok::Str(s));
                continue;
            }
            if c.is_ascii_digit()
                || (c == '.' && chars.get(i + 1).is_some_and(char::is_ascii_digit))
            {
                let mut s = String::new();
                while i < chars.len()
                    && (chars[i].is_ascii_alphanumeric()
                        || (chars[i] == '.' && chars.get(i + 1) != Some(&'.'))
                        || ((chars[i] == '-' || chars[i] == '+')
                            && matches!(s.chars().last(), Some('e' | 'E'))
                            && s.chars()
                                .next()
                                .is_some_and(|f| f.is_ascii_digit() || f == '.')))
                {
                    s.push(chars[i]);
                    bump!();
                }
                match number(&s) {
                    Some((n, u)) => push(&mut out, Tok::Num(n, u)),
                    None => {
                        err(
                            diags,
                            l0,
                            c0,
                            "number",
                            format!("« {s} » n'est pas un nombre"),
                            Some("unités possibles : s, ms, min, m, cm, mm, deg, rad, dB"),
                        );
                        push(&mut out, Tok::Num(0.0, None));
                    }
                }
                continue;
            }
            if c.is_alphabetic() || c == '_' || c == '$' {
                let mut s = String::new();
                while i < chars.len()
                    && (chars[i].is_alphanumeric()
                        || "_$".contains(chars[i])
                        || (chars[i] == '.'
                            && chars
                                .get(i + 1)
                                .is_some_and(|n| n.is_alphanumeric() || *n == '_')))
                {
                    s.push(chars[i]);
                    bump!();
                }
                push(&mut out, Tok::Word(s));
                continue;
            }
            err(diags, l0, c0, "character", format!("« {c} » ne peut pas figurer dans un calcul"), Some("un calcul utilise des nombres, des $noms, + - * / % et des fonctions comme min(a, b)"));
            bump!();
            continue;
        }
        // `"fps":30` : les deux-points collés au début séparent la clé de sa valeur.
        if c == ':' {
            bump!();
            push(&mut out, Tok::Colon);
            continue;
        }
        // Un mot : tout jusqu'à un espace ou un signe.
        let mut s = String::new();
        while i < chars.len() {
            let d = chars[i];
            if d.is_whitespace() || "{}[](),;\"`".contains(d) {
                break;
            }
            s.push(d);
            bump!();
        }
        if s == "=" {
            push(&mut out, Tok::Eq);
            continue;
        }
        if s == ":" {
            push(&mut out, Tok::Colon);
            continue;
        }
        let (word, colon) = match s.strip_suffix(':') {
            Some(w) if !w.is_empty() && !w.ends_with(':') => (w.to_string(), true),
            _ => (s, false),
        };
        match number(&word) {
            Some((n, u)) => push(&mut out, Tok::Num(n, u)),
            None => push(&mut out, Tok::Word(word)),
        }
        if colon {
            out.push(Token {
                tok: Tok::Colon,
                line,
                col: col - 1,
            });
        }
    }
    out.push(Token {
        tok: Tok::Eof,
        line,
        col,
    });
    out
}

/// Un texte brut qui commence en `start` par N accents graves et finit par N accents graves.
///
/// - Sur une ligne : `` `fn f() {}` ``, ou ``` ``let s = `a`;`` ``` pour un texte qui contient des accents graves.
/// - En bloc : les accents graves d'ouverture terminent la ligne, ceux de fermeture sont seuls sur la leur.
///   Le retrait de la ligne de fermeture est ôté de chaque ligne : le code s'indente avec le film.
///
/// Renvoie le texte et l'indice qui suit la fermeture.
pub fn raw_text(
    chars: &[char],
    start: usize,
) -> Result<(String, usize), (usize, String, &'static str)> {
    let fence = chars[start..].iter().take_while(|c| **c == '`').count();
    let mut i = start + fence;
    // Un bloc : rien d'autre que des espaces jusqu'à la fin de la ligne d'ouverture.
    let mut j = i;
    while j < chars.len() && (chars[j] == ' ' || chars[j] == '\t' || chars[j] == '\r') {
        j += 1;
    }
    let block = j < chars.len() && chars[j] == '\n';
    let closes_at = |k: usize| {
        chars[k..].iter().take_while(|c| **c == '`').count() == fence
            && (k == 0 || chars[k - 1] != '`')
    };
    if !block {
        while i < chars.len() {
            if chars[i] == '`' && closes_at(i) {
                return Ok((chars[start + fence..i].iter().collect(), i + fence));
            }
            i += chars[i..].iter().take_while(|c| **c == '`').count().max(1);
        }
        let ticks = "`".repeat(fence);
        return Err((
            chars.len(),
            format!("texte entre {ticks} jamais fermé"),
            "fermez-le avec le même nombre d'accents graves",
        ));
    }
    // Les lignes du bloc, jusqu'à une ligne faite seulement d'un retrait et de la fermeture.
    let mut lines: Vec<String> = vec![];
    let mut k = j + 1;
    loop {
        if k > chars.len() {
            let ticks = "`".repeat(fence);
            return Err((
                chars.len(),
                format!("bloc {ticks} jamais fermé"),
                "fermez-le par une ligne qui ne contient que les accents graves",
            ));
        }
        let end = chars[k..]
            .iter()
            .position(|c| *c == '\n')
            .map_or(chars.len(), |p| k + p);
        let line: String = chars[k..end].iter().collect();
        let body = line.trim_start_matches([' ', '\t']);
        let indent = &line[..line.len() - body.len()];
        let ticks = body.chars().take_while(|c| *c == '`').count();
        if ticks == fence
            && body[ticks..].trim_end_matches(['\r', ' ', '\t']).is_empty()
            && !body.is_empty()
        {
            let mut text = Vec::with_capacity(lines.len());
            for l in &lines {
                if let Some(rest) = l.strip_prefix(indent) {
                    text.push(rest.to_string());
                } else if l
                    .trim_end_matches('\r')
                    .trim_start_matches([' ', '\t'])
                    .is_empty()
                {
                    text.push(String::new());
                } else {
                    return Err((
                        k + indent.chars().count() + fence,
                        "une ligne du bloc est moins en retrait que sa fermeture".into(),
                        "alignez les accents graves de fermeture sur le début du code",
                    ));
                }
            }
            return Ok((text.join("\n"), k + indent.chars().count() + fence));
        }
        lines.push(line);
        k = end + 1;
    }
}

/// `4`, `-0.36`, `1.2e3`, `4s`, `500ms`, `90deg` ; tout le reste est un mot.
pub fn number(s: &str) -> Option<(f64, Option<Unit>)> {
    let b = s.as_bytes();
    let mut i = 0;
    if b.first() == Some(&b'-') {
        i += 1;
    }
    let start = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    let int_digits = i - start;
    let mut frac_digits = 0;
    if i < b.len() && b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
            frac_digits += 1;
        }
    }
    if int_digits + frac_digits == 0 {
        return None;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        let k = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        if j > k {
            i = j;
        }
    }
    let n: f64 = s[..i].parse().ok()?;
    let rest = &s[i..];
    if rest.is_empty() {
        return Some((n, None));
    }
    let unit = Unit::parse(rest)?;
    Some((unit.to_base(n), Some(unit)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(s: &str) -> Vec<Tok> {
        let mut d = vec![];
        let t = lex(s, "t", &mut d);
        assert!(d.is_empty(), "{d:?}");
        t.into_iter().map(|t| t.tok).collect()
    }

    #[test]
    fn words_numbers_and_units() {
        assert_eq!(
            toks("format: 16:9 fps 30 de 500ms couleur #ff4d12 ./titre.tsx"),
            vec![
                Tok::Word("format".into()),
                Tok::Colon,
                Tok::Word("16:9".into()),
                Tok::Word("fps".into()),
                Tok::Num(30.0, None),
                Tok::Word("de".into()),
                Tok::Num(0.5, Some(Unit::Ms)),
                Tok::Word("couleur".into()),
                Tok::Word("#ff4d12".into()),
                Tok::Word("./titre.tsx".into()),
                Tok::Eof
            ]
        );
    }

    #[test]
    fn json_is_read_as_is() {
        assert_eq!(
            toks(r#"{"a": [-0.36, 1e3], "b": "x\"y\u00e9"}"#),
            vec![
                Tok::LBrace,
                Tok::Str("a".into()),
                Tok::Colon,
                Tok::LBrack,
                Tok::Num(-0.36, None),
                Tok::Comma,
                Tok::Num(1000.0, None),
                Tok::RBrack,
                Tok::Comma,
                Tok::Str("b".into()),
                Tok::Colon,
                Tok::Str("x\"yé".into()),
                Tok::RBrace,
                Tok::Eof
            ]
        );
    }

    #[test]
    fn a_url_is_not_a_comment() {
        assert_eq!(
            toks("src https://a.b/c // note")[1],
            Tok::Word("https://a.b/c".into())
        );
    }

    #[test]
    fn a_calculation() {
        assert_eq!(
            toks("($x-1.5s)"),
            vec![
                Tok::LParen,
                Tok::Word("$x".into()),
                Tok::Op('-'),
                Tok::Num(1.5, Some(Unit::S)),
                Tok::RParen,
                Tok::Eof
            ]
        );
    }
}

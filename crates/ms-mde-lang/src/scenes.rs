//! Où chaque plan s'écrit dans le texte d'un film, pour qu'un plan change et que le reste ne bouge pas :
//! les autres plans, les boucles, les modèles et les commentaires restent tels que la personne les a écrits.

use crate::compile::Output;
use crate::lexer::{lex, Tok, Token};
use crate::value::{fmt_num, quote, safe_word};
use std::ops::Range;

/// Un plan du film compilé : la ligne qui l'écrit et, s'il a son texte à lui, où est ce texte.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    /// `film.mdsl:12`.
    pub at: String,
    /// `None` : une boucle, un modèle ou un autre fichier l'écrit, peut-être avec d'autres plans.
    pub text: Option<Range<usize>>,
}

struct Lines<'a> {
    text: &'a str,
    starts: Vec<usize>,
}

impl<'a> Lines<'a> {
    fn new(text: &'a str) -> Self {
        let starts = std::iter::once(0)
            .chain(text.match_indices('\n').map(|(i, _)| i + 1))
            .collect();
        Self { text, starts }
    }
    /// Où commence un mot, en octets.
    fn of(&self, t: &Token) -> usize {
        let Some(&start) = self.starts.get(t.line as usize - 1) else {
            return self.text.len();
        };
        self.text[start..]
            .char_indices()
            .nth(t.col as usize - 1)
            .map_or(self.text.len(), |(i, _)| start + i)
    }
    /// Du mot `from` au dernier mot avant `end`, sans les espaces qui suivent.
    fn between(&self, toks: &[Token], from: usize, end: usize) -> Range<usize> {
        let start = self.of(&toks[from]);
        let stop = match toks[end - 1].tok {
            Tok::RBrace | Tok::RBrack | Tok::RParen => self.of(&toks[end - 1]) + 1,
            _ => self.of(&toks[end]),
        };
        let stop = stop.max(start);
        start..start + self.text[start..stop].trim_end().len()
    }
}

/// La fin de l'instruction qui commence à `i` : le premier séparateur hors de tout bloc.
fn end_of(toks: &[Token], mut i: usize) -> usize {
    let mut depth = 0usize;
    loop {
        match toks[i].tok {
            Tok::Eof => return i,
            Tok::Newline | Tok::Comma | Tok::Semi if depth == 0 => return i,
            Tok::RBrace if depth == 0 => return i,
            Tok::LBrace | Tok::LBrack | Tok::LParen => depth += 1,
            Tok::RBrace | Tok::RBrack | Tok::RParen => depth = depth.saturating_sub(1),
            _ => {}
        }
        i += 1;
    }
}

fn statements(toks: &[Token], mut i: usize) -> Vec<Range<usize>> {
    let mut all = vec![];
    loop {
        match toks[i].tok {
            Tok::Eof | Tok::RBrace => return all,
            Tok::Newline | Tok::Comma | Tok::Semi => i += 1,
            _ => {
                let end = end_of(toks, i).max(i + 1);
                all.push(i..end);
                i = end;
            }
        }
    }
}

/// Chaque plan du film, dans l'ordre où il se joue. `out` vient de la compilation de ce texte, sous ce nom.
pub fn places(text: &str, file_name: &str, out: &Output) -> Vec<Place> {
    let toks = lex(text, file_name, &mut vec![]);
    let lines = Lines::new(text);
    let own: Vec<(String, Range<usize>)> = statements(&toks, 0)
        .into_iter()
        .filter(|s| toks[s.start].tok == Tok::Word("scene".into()))
        .map(|s| {
            let t = &toks[s.start];
            let at = format!("{file_name}:{}:{}", t.line, t.col);
            (at, lines.between(&toks, s.start, s.end))
        })
        .collect();
    let count = match out.value.get("scenes") {
        Some(crate::Value::Arr(a)) => a.len(),
        _ => 0,
    };
    (0..count)
        .map(|i| {
            let path = format!("scenes[{i}]");
            let at = out.map.iter().find(|(p, _)| *p == path);
            let at = at.map(|(_, l)| l.as_str()).unwrap_or(file_name);
            Place {
                at: at.rsplit_once(':').map_or(at, |(line, _)| line).into(),
                text: own.iter().find(|(l, _)| l == at).map(|(_, r)| r.clone()),
            }
        })
        .collect()
}

/// Un plan avec ses lignes entières, et les commentaires écrits juste au-dessus de lui : ils parlent de lui.
fn whole(text: &str, r: &Range<usize>) -> Range<usize> {
    let mut start = r.start;
    let line = text[..start].rfind('\n').map_or(0, |i| i + 1);
    if text[line..start].trim().is_empty() {
        start = line;
        while start > 0 {
            let before = text[..start - 1].rfind('\n').map_or(0, |i| i + 1);
            if !text[before..start].trim_start().starts_with("//") {
                break;
            }
            start = before;
        }
    }
    let rest = text[r.end..].find('\n').map_or(text.len(), |i| r.end + i);
    let tail = text[r.end..rest].trim();
    let end = if tail.is_empty() || tail.starts_with("//") {
        rest - usize::from(text[r.end..rest].ends_with('\r'))
    } else {
        r.end
    };
    start..end
}

/// Le film où deux plans ont échangé leur place.
pub fn swapped(text: &str, a: &Range<usize>, b: &Range<usize>) -> String {
    let (a, b) = if a.start < b.start { (a, b) } else { (b, a) };
    let (a, b) = (whole(text, a), whole(text, b));
    [
        &text[..a.start],
        &text[b.clone()],
        &text[a.end..b.start],
        &text[a],
        &text[b.end..],
    ]
    .concat()
}

/// Le film sans ce plan.
pub fn without(text: &str, r: &Range<usize>) -> String {
    let r = whole(text, r);
    let rest = &text[r.end..];
    // Une ligne vide suffit entre deux plans : celle d'avant reste.
    let blank = rest.len() - rest.trim_start_matches(['\r', '\n']).len();
    format!("{}{}", &text[..r.start], &rest[blank..])
}

/// Le film avec un plan de plus, juste après un autre.
pub fn with_after(text: &str, r: &Range<usize>, scene: &str) -> String {
    let at = whole(text, r).end;
    format!("{}\n\n{}{}", &text[..at], scene.trim(), &text[at..])
}

/// Le film où un plan a pris la place d'un autre, avec ses commentaires. Ceux d'entre les deux glissent d'un rang.
pub fn moved(text: &str, from: &Range<usize>, to: &Range<usize>) -> String {
    let (piece, there) = (&text[whole(text, from)], whole(text, to));
    let rest = without(text, from);
    if from.start < to.start {
        let at = there.end - (text.len() - rest.len());
        format!("{}\n\n{piece}{}", &rest[..at], &rest[at..])
    } else {
        format!(
            "{}{piece}\n\n{}",
            &rest[..there.start],
            &rest[there.start..]
        )
    }
}

/// Le film où ce plan est écrit de nouveau.
pub fn with(text: &str, r: &Range<usize>, scene: &str) -> String {
    format!("{}{}{}", &text[..r.start], scene.trim(), &text[r.end..])
}

/// L'en-tête d'un plan : son id, son titre, sa durée, chacun à sa place dans le texte.
fn header(toks: &[Token], lines: &Lines) -> Vec<(Tok, Range<usize>)> {
    let mut all = vec![];
    let mut i = 1;
    while !matches!(
        toks[i].tok,
        Tok::LBrace | Tok::Newline | Tok::Semi | Tok::Comma | Tok::Eof
    ) {
        let mut end = i + 1;
        if toks[i].tok == Tok::LParen {
            let mut depth = 1;
            while depth > 0 && toks[end].tok != Tok::Eof {
                match toks[end].tok {
                    Tok::LParen => depth += 1,
                    Tok::RParen => depth -= 1,
                    _ => {}
                }
                end += 1;
            }
        }
        all.push((toks[i].tok.clone(), lines.between(toks, i, end)));
        i = end;
    }
    all
}

fn put(scene: &str, r: &Range<usize>, new: &str) -> String {
    format!("{}{new}{}", &scene[..r.start], &scene[r.end..])
}

/// Le plan sous un autre id.
pub fn with_id(scene: &str, id: &str) -> Option<String> {
    let toks = lex(scene, "", &mut vec![]);
    let head = header(&toks, &Lines::new(scene));
    let id = if safe_word(id) { id.into() } else { quote(id) };
    Some(put(scene, &head.first()?.1, &id))
}

/// Le plan avec une autre durée, écrite là où elle l'était. `titled` : le plan compilé a un titre.
pub fn with_seconds(scene: &str, seconds: f64, titled: bool) -> Option<String> {
    let new = format!("{}s", fmt_num(seconds));
    let (toks, lines) = (lex(scene, "", &mut vec![]), Lines::new(scene));
    let head = header(&toks, &lines);
    let last = head.last()?;
    let named = matches!(&last.0, Tok::Word(w) if w.starts_with('$'));
    let written = head.len() > 1
        && (matches!(last.0, Tok::Num(..) | Tok::LParen) || (named && (head.len() > 2 || !titled)));
    if written {
        return Some(put(scene, &last.1, &new));
    }
    let open = toks.iter().position(|t| t.tok == Tok::LBrace);
    let inside = open.map_or(vec![], |i| statements(&toks, i + 1));
    let line = inside.into_iter().find(|s| {
        matches!(&toks[s.start].tok, Tok::Word(w) | Tok::Str(w) if w == "durationSec")
            && s.len() > 1
    });
    Some(match line {
        Some(s) => put(scene, &lines.between(&toks, s.start + 1, s.end), &new),
        None => put(scene, &(last.1.end..last.1.end), &format!(" {new}")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{compile_source, to_json, Value};

    const FILM: &str = "\
mde 5
title \"Trois\"   // un titre
let court = 2s

// Le début : la rue.
scene rue \"La rue\" 4s {
  layer ./t.tsx { texte \"scene } fin\" }
}

for i in 0..2 {
  scene (\"boucle-\" + $i) 1s
}

scene fin \"La fin\" $court // au revoir
scene bis { durationSec 3 }
";

    fn read(text: &str) -> (Vec<Place>, Vec<String>, Vec<f64>) {
        let out = compile_source(text, "film.mdsl", None);
        assert!(out.ok(), "{text}\n{:?}", out.diags);
        let scenes = match out.value.get("scenes") {
            Some(Value::Arr(a)) => a.clone(),
            _ => vec![],
        };
        let id = |s: &Value| s.get("id").and_then(Value::as_str).unwrap().to_string();
        let sec = |s: &Value| s.get("durationSec").and_then(Value::as_num).unwrap_or(0.0);
        (
            places(text, "film.mdsl", &out),
            scenes.iter().map(id).collect(),
            scenes.iter().map(sec).collect(),
        )
    }
    fn at(text: &str, i: usize) -> Range<usize> {
        read(text).0[i].text.clone().expect("un texte à lui")
    }

    #[test]
    fn each_scene_has_its_text_and_a_loop_has_none() {
        let (p, ids, _) = read(FILM);
        assert_eq!(ids, ["rue", "boucle-0", "boucle-1", "fin", "bis"]);
        assert!(FILM[at(FILM, 0)].starts_with("scene rue") && FILM[at(FILM, 0)].ends_with("}\n}"));
        assert_eq!((p[1].at.as_str(), &p[1].text), ("film.mdsl:11", &None));
        assert_eq!(&FILM[at(FILM, 4)], "scene bis { durationSec 3 }");
    }

    #[test]
    fn scenes_move_with_their_comment_and_the_rest_stays() {
        let t = swapped(FILM, &at(FILM, 3), &at(FILM, 4));
        assert_eq!(read(&t).1, ["rue", "boucle-0", "boucle-1", "bis", "fin"]);
        assert!(t.contains("$court // au revoir"));
        let t = swapped(FILM, &at(FILM, 0), &at(FILM, 4));
        assert_eq!(read(&t).1, ["bis", "boucle-0", "boucle-1", "fin", "rue"]);
        assert!(t.contains("// Le début : la rue.\nscene rue"));
        let t = without(FILM, &at(FILM, 0));
        assert_eq!(read(&t).1, ["boucle-0", "boucle-1", "fin", "bis"]);
        assert!(!t.contains("Le début") && t.contains("let court = 2s\n\nfor i"));
        let t = with_after(FILM, &at(FILM, 0), "scene un 1s\n");
        assert_eq!(read(&t).1[..2], ["rue", "un"]);
        let t = with(FILM, &at(FILM, 4), "scene ter 1s");
        assert_eq!(
            t,
            FILM.replace("scene bis { durationSec 3 }", "scene ter 1s")
        );
    }

    #[test]
    fn the_length_and_the_name_change_where_they_are_written() {
        for (i, titled) in [(0, true), (3, true), (4, false)] {
            let r = at(FILM, i);
            let one = with_seconds(&FILM[r.clone()], 7.5, titled).unwrap();
            assert_eq!(read(&with(FILM, &r, &one)).2[i], 7.5, "{one}");
        }
        assert_eq!(
            with_seconds("scene a \"A\" { x 1 }", 2.0, true).unwrap(),
            "scene a \"A\" 2s { x 1 }"
        );
        assert_eq!(with_seconds("scene a", 2.0, false).unwrap(), "scene a 2s");
        assert_eq!(
            with_seconds("scene a $t { }", 2.0, true).unwrap(),
            "scene a $t 2s { }"
        );
        assert_eq!(
            with_seconds("scene a ($n * 1s) { }", 2.0, false).unwrap(),
            "scene a 2s { }"
        );
        assert_eq!(
            with_id("scene a \"A\" 2s { }", "a-2").unwrap(),
            "scene a-2 \"A\" 2s { }"
        );
        assert_eq!(
            with_id("scene a 2s", "deux mots").unwrap(),
            "scene \"deux mots\" 2s"
        );
    }

    #[test]
    fn windows_lines_and_accents_are_counted_right() {
        let t = "mde 5\r\ntitle \"été 🎬\"; scene é 1s\r\nscene b 2s\r\n";
        assert_eq!((&t[at(t, 0)], &t[at(t, 1)]), ("scene é 1s", "scene b 2s"));
        let t = without(t, &at(t, 1));
        assert_eq!(read(&t).1, ["é"]);
        assert!(to_json(&compile_source(&t, "film.mdsl", None).value, false).contains("🎬"));
    }
}

//! Where each scene sits in the text of a film, so that one scene changes and every other letter stays.

use std::ops::Range;

/// Skips a JSON value that starts at `i`, and gives the place just after it.
fn after(b: &[u8], mut i: usize) -> Option<usize> {
    match b.get(i)? {
        b'"' => {
            i += 1;
            while *b.get(i)? != b'"' {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            Some(i + 1)
        }
        b'{' | b'[' => {
            let mut depth = 0;
            loop {
                match b.get(i)? {
                    b'"' => {
                        i = after(b, i)?;
                        continue;
                    }
                    b'{' | b'[' => depth += 1,
                    b'}' | b']' => depth -= 1,
                    _ => {}
                }
                i += 1;
                if depth == 0 {
                    return Some(i);
                }
            }
        }
        _ => {
            while b
                .get(i)
                .is_some_and(|c| !matches!(c, b',' | b'}' | b']') && !c.is_ascii_whitespace())
            {
                i += 1;
            }
            Some(i)
        }
    }
}

fn skip_space(b: &[u8], mut i: usize) -> usize {
    while b
        .get(i)
        .is_some_and(|c| c.is_ascii_whitespace() || *c == b',' || *c == b':')
    {
        i += 1;
    }
    i
}

/// The scenes written at the top of the film, in their order.
pub fn scenes(text: &str) -> Option<Vec<Range<usize>>> {
    let b = text.as_bytes();
    let mut i = skip_space(b, text.find('{')? + 1);
    while *b.get(i)? != b'}' {
        let end = after(b, i)?;
        let name = &text[i..end];
        i = skip_space(b, end);
        if name == "\"scenes\"" && b.get(i) == Some(&b'[') {
            let mut all = Vec::new();
            i = skip_space(b, i + 1);
            while *b.get(i)? != b']' {
                let end = after(b, i)?;
                all.push(i..end);
                i = skip_space(b, end);
            }
            return Some(all);
        }
        i = skip_space(b, after(b, i)?);
    }
    None
}

/// The film with one scene written anew.
pub fn with_scene(text: &str, index: usize, scene: &str) -> Option<String> {
    let at = scenes(text)?.get(index)?.clone();
    Some(format!("{}{}{}", &text[..at.start], scene, &text[at.end..]))
}

/// Where the value of a name sits in a scene, when it is written at its top.
fn value(scene: &str, name: &str) -> Option<Range<usize>> {
    let b = scene.as_bytes();
    let mut i = skip_space(b, scene.find('{')? + 1);
    while *b.get(i)? != b'}' {
        let end = after(b, i)?;
        let here = scene[i..end].trim_matches('"') == name;
        i = skip_space(b, end);
        let end = after(b, i)?;
        if here {
            return Some(i..end);
        }
        i = skip_space(b, end);
    }
    None
}

/// The scene with one value written anew, or added first.
pub fn with_value(scene: &str, name: &str, new: &str) -> Option<String> {
    Some(match value(scene, name) {
        Some(r) => format!("{}{new}{}", &scene[..r.start], &scene[r.end..]),
        None => {
            let i = scene.find('{')? + 1;
            let comma = if scene[i..].trim_start().starts_with('}') {
                ""
            } else {
                ","
            };
            format!("{} \"{name}\": {new}{comma}{}", &scene[..i], &scene[i..])
        }
    })
}

/// The film without one scene, and without its comma.
pub fn without_scene(text: &str, index: usize) -> Option<String> {
    let all = scenes(text)?;
    let at = all.get(index)?;
    let (start, end) = match (index, all.get(index + 1)) {
        (_, Some(next)) => (at.start, next.start),
        (0, None) => (at.start, at.end),
        (_, None) => (all[index - 1].end, at.end),
    };
    Some(format!("{}{}", &text[..start], &text[end..]))
}

/// The film with one more scene, just after another.
pub fn with_scene_after(text: &str, index: usize, scene: &str) -> Option<String> {
    let at = scenes(text)?.get(index)?.clone();
    let space = &text[text[..at.start].rfind('\n').unwrap_or(at.start)..at.start];
    let space = if space.trim().is_empty() { space } else { " " };
    Some(format!(
        "{},{space}{scene}{}",
        &text[..at.end],
        &text[at.end..]
    ))
}

/// The film where a scene and the next one have changed places.
pub fn swapped(text: &str, index: usize) -> Option<String> {
    let all = scenes(text)?;
    let (a, b) = (all.get(index)?.clone(), all.get(index + 1)?.clone());
    Some(
        [
            &text[..a.start],
            &text[b.clone()],
            &text[a.end..b.start],
            &text[a],
            &text[b.end..],
        ]
        .concat(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILM: &str = r#"{ "title": "a ] } \" b", "direction": {"scenes": [1]},
  "scenes": [ {"id":"un","t":[1,{"x":2}]}, {"id":"deux"} ], "fin": true }"#;

    #[test]
    fn finds_the_scenes_of_the_film_and_not_those_of_a_text() {
        let at = scenes(FILM).unwrap();
        assert_eq!(at.len(), 2);
        assert_eq!(&FILM[at[1].clone()], r#"{"id":"deux"}"#);
    }

    #[test]
    fn changes_one_scene_and_no_other_letter() {
        let new = with_scene(FILM, 1, r#"{"id":"trois"}"#).unwrap();
        assert_eq!(new, FILM.replace("deux", "trois"));
        assert!(serde_json::from_str::<serde_json::Value>(&new).is_ok());
    }

    #[test]
    fn a_text_cut_short_has_no_scenes() {
        assert_eq!(scenes(r#"{"scenes": [ {"id": "#), None);
        assert_eq!(with_scene(FILM, 9, "{}"), None);
    }

    #[test]
    fn scenes_are_moved_doubled_and_removed() {
        let f = "{\"scenes\": [\n  {\"id\":\"a\",\"durationSec\": 2},\n  {\"id\":\"b\"}\n]}";
        assert_eq!(
            swapped(f, 0).unwrap(),
            "{\"scenes\": [\n  {\"id\":\"b\"},\n  {\"id\":\"a\",\"durationSec\": 2}\n]}"
        );
        assert_eq!(swapped(f, 1), None);
        assert_eq!(
            without_scene(f, 0).unwrap(),
            "{\"scenes\": [\n  {\"id\":\"b\"}\n]}"
        );
        let un = without_scene(f, 1).unwrap();
        assert_eq!(
            un,
            "{\"scenes\": [\n  {\"id\":\"a\",\"durationSec\": 2}\n]}"
        );
        assert_eq!(scenes(&without_scene(&un, 0).unwrap()).unwrap().len(), 0);
        let deux = with_scene_after(f, 0, "{}").unwrap();
        assert_eq!(scenes(&deux).unwrap().len(), 3);
        assert!(deux.contains("2},\n  {},\n  {\"id\":\"b\"}"));
    }

    #[test]
    fn one_value_changes_or_is_added() {
        assert_eq!(
            with_value(
                r#"{"t": {"durationSec": 1}, "durationSec": 2.5}"#,
                "durationSec",
                "4"
            )
            .unwrap(),
            r#"{"t": {"durationSec": 1}, "durationSec": 4}"#
        );
        assert_eq!(
            with_value(r#"{"id":"a"}"#, "durationSec", "4").unwrap(),
            r#"{ "durationSec": 4,"id":"a"}"#
        );
        assert_eq!(with_value("{}", "id", "1").unwrap(), r#"{ "id": 1}"#);
    }
}

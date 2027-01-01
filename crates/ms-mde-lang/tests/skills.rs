//! Every ```mdsl block of the skills compiles: an AI copies them as they are.
//!
//! A block can be a whole film, or a part of one (a layer, an object): a part is tried inside a scene,
//! then inside a layer scene-3d. One of these must compile without an error.

use std::path::{Path, PathBuf};

use ms_mde_lang::compile_source;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn pages(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            pages(&p, out);
        } else if p.extension().is_some_and(|x| x == "md") {
            out.push(p);
        }
    }
}

fn blocks(text: &str) -> Vec<String> {
    let text = text.replace("\r\n", "\n");
    let mut out = vec![];
    let mut rest = text.as_str();
    while let Some(at) = rest.find("```mdsl\n") {
        let after = &rest[at + 8..];
        let Some(end) = after.find("\n```") else {
            break;
        };
        out.push(after[..end].to_string());
        rest = &after[end..];
    }
    out
}

fn errors(src: &str, name: &str) -> Vec<String> {
    compile_source(src, name, None)
        .diags
        .iter()
        .filter(|d| d.is_error())
        .map(|d| d.render(Some(src)))
        .collect()
}

#[test]
fn every_mdsl_block_of_the_skills_compiles() {
    let mut files = vec![];
    for dir in [".agents/skills", "packages/atelier-depart"] {
        pages(&repo().join(dir), &mut files);
    }
    let (mut seen, mut wrong) = (0, vec![]);
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        for b in blocks(&text) {
            seen += 1;
            let tries = [
                b.clone(),
                format!("mde 5\nscene s \"S\" 4s {{\n{b}\n}}\n"),
                format!("mde 5\nscene s \"S\" 4s {{\nlayer scene-3d {{\n{b}\n}}\n}}\n"),
            ];
            // The promises of the person are written in their own file.
            let name = if b.trim_start().starts_with("promise") {
                "film.promises.mdsl"
            } else {
                "film.mdsl"
            };
            let said: Vec<Vec<String>> = tries.iter().map(|t| errors(t, name)).collect();
            if said.iter().all(|e| !e.is_empty()) {
                wrong.push(format!("{}:\n{}", f.display(), said[0].join("\n")));
            }
        }
    }
    assert!(seen >= 20, "too few blocks found: {seen}");
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

fn json_blocks(text: &str) -> Vec<String> {
    let text = text.replace("\r\n", "\n");
    let mut out = vec![];
    let mut rest = text.as_str();
    while let Some(at) = rest.find("```json\n") {
        let after = &rest[at + 8..];
        let Some(end) = after.find("\n```") else {
            break;
        };
        out.push(after[..end].to_string());
        rest = &after[end..];
    }
    out
}

#[test]
fn no_json_film_blocks_in_skills() {
    let mut files = vec![];
    pages(&repo().join(".agents/skills"), &mut files);
    let markers = [
        "\"scenes\"",
        "\"$schema\"",
        "\"direction\"",
        "\"voiceover\"",
    ];
    let mut offending = vec![];
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        for block in json_blocks(&text) {
            if markers.iter().any(|m| block.contains(m)) {
                offending.push(format!("{}:\n{block}", f.display()));
            }
        }
    }
    assert!(
        offending.is_empty(),
        "JSON film blocks are forbidden in .agents/skills:\n\n{}",
        offending.join("\n\n")
    );
}

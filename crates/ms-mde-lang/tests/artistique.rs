//! Rust et TypeScript trouvent les mêmes problèmes dans les mêmes films.
//!
//! `tests/artistique/attendus.json` garde ce que `validateMdeStrict` (TypeScript) a trouvé, film par
//! film. Après un changement de validate.ts ou d'un de ces films, refais-le :
//! `node --experimental-strip-types scripts/artistique-attendus.mjs`.

use std::path::Path;

use ms_mde_lang::artistique::{validate, NOT_YET, PORTED};
use ms_mde_lang::explain::explain;
use ms_mde_lang::{compile_file, parse_json, Severity, Value};

fn repo() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

/// Un film du dépôt est en `.mdsl`. Les mesures de `benchmark` gardent le fichier que le programme avait compilé.
fn read(path: &Path) -> Value {
    if path.extension().is_some_and(|e| e == "mdsl") {
        let out = compile_file(path).unwrap();
        assert!(out.ok(), "{} ne se compile pas", path.display());
        return out.value;
    }
    let text = std::fs::read_to_string(path).unwrap();
    parse_json(&text).unwrap_or_else(|_| panic!("{} ne se lit pas", path.display()))
}

type Found = Vec<(String, String, String)>;

fn severity(s: Severity) -> String {
    match s {
        Severity::Error => "error".into(),
        _ => "warning".into(),
    }
}

#[test]
fn rust_finds_what_typescript_finds() {
    let expected = read(&repo().join("crates/ms-mde-lang/tests/artistique/attendus.json"));
    let Some(Value::Arr(films)) = expected.get("films") else {
        panic!("attendus.json : {{ films: [ … ] }}")
    };
    assert!(
        films.len() >= 8,
        "trop peu de films comparés : {}",
        films.len()
    );
    let mut codes_seen: Vec<String> = vec![];
    for f in films {
        let file = f.get("file").and_then(Value::as_str).unwrap();
        let pages = matches!(f.get("pages"), Some(Value::Bool(true)));
        let mut want: Found = match f.get("issues") {
            Some(Value::Arr(a)) => a
                .iter()
                .map(|i| {
                    let s = |k: usize| match i {
                        Value::Arr(x) => x[k].as_str().unwrap_or_default().to_string(),
                        _ => String::new(),
                    };
                    (s(0), s(1), s(2))
                })
                .collect(),
            _ => vec![],
        };
        let film = read(&repo().join(file));
        let found = validate(&film).unwrap_or_else(|| panic!("{file} : Rust ne lit pas ce film"));
        let mut got: Found = found
            .iter()
            .filter(|c| !(pages && c.code == "ORPHAN_IMPORT"))
            .map(|c| {
                (
                    c.code.to_string(),
                    c.scene.clone().unwrap_or_default(),
                    severity(c.severity),
                )
            })
            .collect();
        want.sort();
        got.sort();
        assert_eq!(
            got, want,
            "{file} : Rust (à gauche) et TypeScript (à droite) diffèrent"
        );
        codes_seen.extend(want.into_iter().map(|w| w.0));
    }
    // Chaque règle portée est vraiment comparée au moins une fois.
    for code in PORTED {
        assert!(
            codes_seen.iter().any(|c| c == code),
            "{code} n'est trouvé dans aucun film de comparaison : ajoute un film qui le déclenche"
        );
    }
}

#[test]
fn every_rule_is_explained() {
    for code in PORTED {
        assert!(
            explain(code).is_some(),
            "{code} n'a pas d'explication dans explain.rs"
        );
    }
    for (code, why) in NOT_YET {
        assert!(
            !PORTED.contains(&code),
            "{code} est à la fois porté et pas encore porté"
        );
        assert!(!why.is_empty());
    }
}

#[test]
fn a_problem_lands_on_the_line_of_its_scene() {
    let dir = std::env::temp_dir().join("ms-mde-lang-artistique");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("film.mdsl");
    let src = "\
mde 5
title \"Deux fois la même voix\"

scene a \"Un\" 4s {
  layout hero-stat
  voiceover \"Le marché a doublé.\"
}

scene b \"Deux\" 4s {
  layout hero-stat
  voiceover \"Le marché a doublé.\"
}
";
    std::fs::write(&path, src).unwrap();
    let out = compile_file(&path).unwrap();
    assert!(out.ok(), "{:?}", out.diags);
    let dup = out
        .checks
        .iter()
        .find(|d| d.code == "DUPLICATE_VOICEOVER")
        .expect("la voix répétée est signalée");
    assert_eq!(dup.line, 9, "à la ligne de la scène « b »");
    assert!(dup.file.ends_with("film.mdsl"));
    // Le film s'écrit quand même : la vérification n'est pas une erreur du langage.
    assert!(out.diags.iter().all(|d| d.code != "DUPLICATE_VOICEOVER"));
}

#[test]
fn a_check_of_artistique_is_said_in_the_language_asked() {
    let src = "mde 5\ntitle T\n\nscene a \"A\" 4s {\n  layout hero-stat\n  voiceover \"\"\n}\n";
    let dir = std::env::temp_dir().join("ms-mde-lang-artistique-lang");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("film.mdsl");
    std::fs::write(&path, src).unwrap();
    let out = compile_file(&path).unwrap();
    let empty = out
        .checks
        .iter()
        .find(|d| d.code == "EMPTY_VOICEOVER")
        .expect("the empty voice is found");
    assert_eq!(empty.line, 4);
    let fr = empty.render_in(Some(src), ms_mde_lang::Lang::Fr);
    let en = empty.render_in(Some(src), ms_mde_lang::Lang::En);
    assert!(fr.contains("la scène « a » a une voix vide"), "{fr}");
    assert!(
        en.contains("the scene \"a\" has an empty voiceover"),
        "{en}"
    );
    assert!(!en.contains('«'), "{en}");
}

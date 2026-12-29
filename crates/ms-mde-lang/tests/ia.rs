//! Ce qui rend le langage sûr pour une IA : types, composants décrits, noms inutilisés,
//! explications, réglages repris, `match` et promesses de la personne.

use ms_mde_lang::{compile_file, compile_source, to_json, Output, Value};

fn out(text: &str) -> Output {
    compile_source(text, "film.mdsl", None)
}

fn codes(o: &Output) -> Vec<&'static str> {
    o.diags.iter().map(|d| d.code).collect()
}

fn film(text: &str) -> String {
    let o = out(text);
    assert!(
        o.diags.is_empty(),
        "{:?}",
        o.diags
            .iter()
            .map(|d| d.render(Some(text)))
            .collect::<Vec<_>>()
    );
    to_json(&o.value, false)
}

const TITRE: &str = "template titre(texte: text, taille: number 40..200 = 120, ton: neon|papier = neon) {
  layer ./titre.tsx { texte $texte, taille $taille, couleur match $ton { neon #19c8ee, papier #333333 } }
}
";

#[test]
fn a_typed_template_takes_what_it_declares() {
    let j = film(&format!(
        "mde 5\n{TITRE}scene a \"A\" 2s {{\n  include titre {{ texte \"Bonjour à tous\", ton papier }}\n}}"
    ));
    assert!(
        j.contains(r##""texte":"Bonjour à tous","taille":120,"couleur":"#333333""##),
        "{j}"
    );
}

#[test]
fn a_typed_template_refuses_what_it_does_not_declare() {
    for (args, code, part) in [
        ("texte A, taille 900", "type", "entre 40 et 200"),
        ("texte A, ton nuit", "type", "l'un de : neon, papier"),
        ("texte 3", "type", "un texte"),
        ("txte A", "parametre-inconnu", "texte"),
        ("taille 50", "parametre-manquant", "texte: text"),
    ] {
        let o = out(&format!(
            "mde 5\n{TITRE}scene a \"A\" 2s {{\n  include titre {{ {args} }}\n}}"
        ));
        // Une seule erreur : le corps du modèle n'est pas lu après une faute dans ses arguments.
        assert!(
            codes(&o).iter().filter(|c| **c != "inutilise").count() <= 2,
            "{args}: {:?}",
            codes(&o)
        );
        assert_eq!(o.diags[0].code, code, "{args}");
        let all = format!(
            "{} {}",
            o.diags[0].message,
            o.diags[0].aide.clone().unwrap_or_default()
        );
        assert!(all.contains(part), "{args}: {all}");
    }
}

#[test]
fn a_wrong_type_name_says_the_types() {
    let o = out("template t(x: texte) { }\ninclude t { x 1 }");
    assert_eq!(o.diags[0].code, "type");
    assert!(
        o.diags[0].message.contains("number"),
        "{}",
        o.diags[0].message
    );
    let o = out("template t(x: number 0..10 = 50) { }\ninclude t { }");
    assert_eq!(codes(&o), ["type"]);
}

#[test]
fn an_untyped_template_works_as_before() {
    let j = film("mde 5\ntemplate t(p, q = 2) { layer x { p $p, q $q } }\nscene s \"S\" 1s { include t { p 1 } }");
    assert!(j.contains(r#""props":{"p":1,"q":2}"#), "{j}");
}

const EXTERN: &str =
    "extern ./titre.tsx { texte: text, couleur: color = #ffffff, taille: number 40..200 = 120 }\n";

#[test]
fn an_extern_checks_every_layer_of_its_component() {
    let ok = film(&format!(
        "mde 5\n{EXTERN}scene a \"A\" 2s {{\n  layer ./titre.tsx {{ de 1s, texte Bonjour, couleur #ff4d12 }}\n  layer autre {{ nimporte quoi }}\n}}"
    ));
    assert!(ok.contains(r#""de":1"#));
    let o = out(&format!(
        "mde 5\n{EXTERN}scene a \"A\" 2s {{\n  layer ./titre.tsx {{ txte Bonjour, taille 20, couleur rouge-vif }}\n}}"
    ));
    let mut c = codes(&o);
    c.sort_unstable();
    assert_eq!(c, ["prop-inconnue", "prop-manquante", "type", "type"]);
    let unknown = o.diags.iter().find(|d| d.code == "prop-inconnue").unwrap();
    assert_eq!((unknown.line, unknown.col), (4, 23));
    assert!(unknown.aide.as_deref().unwrap_or("").contains("texte"));
}

#[test]
fn an_extern_sees_the_props_of_default_layer() {
    let j = film(&format!(
        "mde 5\n{EXTERN}default layer ./titre.tsx {{ texte Bonjour }}\nscene a \"A\" 2s {{ layer ./titre.tsx {{ de 1s }} }}"
    ));
    assert!(j.contains(r#""texte":"Bonjour""#), "{j}");
}

#[test]
fn an_extern_gives_its_defaults_to_the_component() {
    let j = film(&format!(
        "mde 5\n{EXTERN}scene a \"A\" 2s {{ layer ./titre.tsx {{ texte Bonjour, taille 60 }} }}\nscene b \"B\" 2s {{ layer ./titre.tsx {{ texte Salut }} }}"
    ));
    // Ce que le film dit l'emporte ; ce qu'il ne dit pas arrive quand même au composant.
    assert!(j.contains(r##""couleur":"#ffffff""##), "{j}");
    assert!(
        j.contains(r#""taille":60"#) && j.contains(r#""taille":120"#),
        "{j}"
    );
}

#[test]
fn an_extern_needs_types() {
    let o = out("extern ./t.tsx { texte }");
    assert_eq!(o.diags[0].code, "extern");
}

#[test]
fn names_never_read_are_reported() {
    let o = out(
        "mde 5\nlet a = 1\nlet _garde = 2\nlet lu = 3\ntemplate t() { }\nasset rue image ./r.jpg\nasset pris image ./p.jpg\ndata v ./v.json\nextern ./x.tsx { t: text }\nscene s \"S\" 1s { layer image { src $assets.pris, n $lu } }",
    );
    let found: Vec<String> = o
        .diags
        .iter()
        .map(|d| {
            assert_eq!(d.code, "inutilise");
            assert!(!d.is_error());
            d.message.clone()
        })
        .collect();
    assert_eq!(found.len(), 5, "{found:?}");
    for name in ["$a", "« t »", "« rue »", "« v »", "./x.tsx"] {
        assert!(found.iter().any(|m| m.contains(name)), "{name} : {found:?}");
    }
}

#[test]
fn a_loop_variable_and_template_parameters_are_not_unused() {
    let j = film("mde 5\ntemplate t(n) { layer x { n $n } }\nscene s \"S\" 1s { for i in 0..2 { include t { n $i } } }");
    assert!(j.contains(r#""n":1"#));
}

#[test]
fn every_error_has_its_explanation() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut missing = vec![];
    for f in ["compile.rs", "lexer.rs", "promises.rs", "expr.rs"] {
        let text = std::fs::read_to_string(dir.join(f)).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for (i, l) in lines.iter().enumerate() {
            let t = l.trim();
            // Un code est le littéral qui suit `error_at(…,`, `Severity::…,` ou une position de `diag`.
            let before = lines[i.saturating_sub(5)..i].join(" ");
            let is_code_line = t.starts_with('"') && t.ends_with("\",") && !t.contains(' ');
            if is_code_line
                && (before.contains("error_at(")
                    || before.contains("Severity::")
                    || before.contains("diag_at("))
            {
                let code = t.trim_end_matches(',').trim_matches('"');
                if ms_mde_lang::explain::explain(code).is_none()
                    && !missing.contains(&code.to_string())
                {
                    missing.push(code.to_string());
                }
            }
        }
    }
    assert!(missing.is_empty(), "sans explication : {missing:?}");
}

#[test]
fn a_diagnostic_carries_its_explanation() {
    let o = out("fps 30\nfps 24");
    let v = o.diags[0].to_value(ms_mde_lang::Lang::Fr);
    assert!(v
        .get("explain")
        .and_then(Value::as_str)
        .unwrap_or("")
        .contains("une fois"));
}

#[test]
fn a_spread_takes_a_block_and_written_keys_win() {
    let j = film("let camera = { position 0 1.6 7, regard 0 1.3 0 }\nvue { ..$camera, position 0 2 8 }\nautre { position 1 1 1, ..$camera }");
    assert!(
        j.contains(r#""vue":{"position":[0,2,8],"regard":[0,1.3,0]}"#),
        "{j}"
    );
    assert!(
        j.contains(r#""autre":{"position":[1,1,1],"regard":[0,1.3,0]}"#),
        "{j}"
    );
    assert_eq!(codes(&out("let n = 3\nvue { ..$n }")), ["spread"]);
    assert_eq!(codes(&out("vue { ..camera }")), ["spread"]);
}

#[test]
fn a_spread_in_a_layer_goes_to_the_layer_and_its_props() {
    let j = film("let base = { de 1s, texte Bonjour }\nmde 5\nscene a \"A\" 1s { layer ./t.tsx { ..$base } }");
    assert!(
        j.contains(r#""de":1"#) && j.contains(r#""props":{"texte":"Bonjour"}"#),
        "{j}"
    );
}

#[test]
fn match_chooses_one_case() {
    let j = film("let style = papier\nmatch $style {\n  neon { fond #000 }\n  papier|carton { fond #fff }\n  _ { fond #888 }\n}\ncouleur match $style { neon #0ff, _ #222 }\nn match 2 { 1 un, 2 deux }");
    assert!(
        j.contains(r##""fond":"#fff","couleur":"#222","n":"deux""##),
        "{j}"
    );
    let o = out("let s = nuit\nfond match $s { neon #000, papier #fff }");
    assert_eq!(codes(&o)[0], "match-sans-cas");
    assert!(o.diags[0].message.contains("« neon », « papier »"));
}

#[test]
fn a_key_named_match_stays_a_key() {
    let j = film("match { a 1 }\nx match");
    assert!(
        j.contains(r#""match":{"a":1}"#) && j.contains(r#""x":"match""#),
        "{j}"
    );
}

fn folder(name: &str, film: &str, promises: Option<&str>) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("mde-lang-ia-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("film.mdsl"), film).unwrap();
    if let Some(p) = promises {
        std::fs::write(d.join("film.promises.mdsl"), p).unwrap();
    }
    d.join("film.mdsl")
}

const FILM: &str = "mde 5\ndirection { format 16:9, fps 30 }\nscene ouverture \"O\" 1.5s { layer ./titre.tsx { texte A } }\nscene fin \"F\" 70s { layer image { src x } }\n";

#[test]
fn promises_are_checked_on_the_film() {
    let p = "promise \"Vertical\" { format 9:16 }\npromise \"Court\" { max-duration 60s }\npromise \"Titre\" { in-scene ouverture, min-duration 2s, uses ./titre.tsx }\npromise \"Logo\" { in-scene last, uses ./logo.tsx }\npromise \"Tenue\" { fps 30, never-uses video, captions false, min-scenes 2 }\n";
    let o = compile_file(&folder("tenir", FILM, Some(p))).unwrap();
    let broken: Vec<_> = o
        .diags
        .iter()
        .filter(|d| d.code == "promesse-non-tenue")
        .collect();
    assert_eq!(
        broken.len(),
        4,
        "{:?}",
        o.diags.iter().map(|d| d.render(None)).collect::<Vec<_>>()
    );
    assert!(!o.ok());
    assert_eq!(broken[0].file, "film.promises.mdsl");
    assert_eq!(broken[1].line, 2);
    assert!(
        broken[1].message.contains("71.5 s"),
        "{}",
        broken[1].message
    );
    assert!(broken[0]
        .aide
        .as_deref()
        .unwrap_or("")
        .contains("pas la promesse"));
}

#[test]
fn kept_promises_say_nothing() {
    let p = "promise \"Paysage\" { format 16:9 }\npromise \"Titre\" { in-scene first, uses ./titre.tsx }\n";
    let o = compile_file(&folder("tenues", FILM, Some(p))).unwrap();
    assert!(
        o.diags.is_empty(),
        "{:?}",
        o.diags.iter().map(|d| d.render(None)).collect::<Vec<_>>()
    );
}

#[test]
fn a_promise_is_written_apart_and_with_known_words() {
    assert_eq!(
        codes(&out("mde 5\npromise \"x\" { fps 30 }")),
        ["promesse-ici"]
    );
    let o = compile_file(&folder(
        "mots",
        FILM,
        Some("promise \"x\" { max-duree 3s }"),
    ))
    .unwrap();
    assert_eq!(codes(&o), ["promesse"]);
}

/// Les exemples de « Say what is accepted » se compilent sans erreur.
#[test]
fn the_typed_example_of_the_guide_compiles() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.agents/skills/mde/references/film-mdsl-safety.md");
    let text = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
    let part = text.split("## Say what is accepted").nth(1).unwrap();
    let block = part
        .split("```mdsl\n")
        .nth(1)
        .unwrap()
        .split("\n```")
        .next()
        .unwrap();
    let o = out(&format!(
        "{block}\nmde 5\nscene a \"A\" 2s {{ include carte {{ titre Bonjour }} }}"
    ));
    assert!(
        o.diags.is_empty(),
        "{:?}",
        o.diags.iter().map(|d| d.render(None)).collect::<Vec<_>>()
    );
}

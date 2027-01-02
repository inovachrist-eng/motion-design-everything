//! Ce que le langage promet, phrase par phrase de la documentation.

use ms_mde_lang::{compile_source, parse_json, to_json, Value};

fn json(text: &str) -> String {
    let out = compile_source(text, "film.mdsl", None);
    assert!(
        out.ok(),
        "{}",
        out.diags
            .iter()
            .map(|d| d.render(Some(text)))
            .collect::<Vec<_>>()
            .join("\n")
    );
    to_json(&out.value, false)
}

fn same(mde: &str, expected_json: &str) {
    let got = compile_source(mde, "film.mdsl", None);
    assert!(
        got.ok(),
        "{}",
        got.diags
            .iter()
            .map(|d| d.render(Some(mde)))
            .collect::<Vec<_>>()
            .join("\n")
    );
    let want = parse_json(expected_json).expect("JSON de référence");
    assert!(
        got.value.same(&want),
        "{}\nobtenu : {}",
        want.first_difference(&got.value, "").unwrap_or_default(),
        to_json(&got.value, false)
    );
}

fn errors(text: &str) -> Vec<(String, u32)> {
    compile_source(text, "film.mdsl", None)
        .diags
        .into_iter()
        .filter(|d| d.is_error())
        .map(|d| (d.code.to_string(), d.line))
        .collect()
}

fn warnings(text: &str) -> Vec<String> {
    compile_source(text, "film.mdsl", None)
        .diags
        .into_iter()
        .filter(|d| !d.is_error())
        .map(|d| d.code.to_string())
        .collect()
}

#[test]
fn a_film_written_in_json_is_refused_once_with_its_rule() {
    let whole = r#"{ "$schema": "mde/v5", "scenes": [ { "id": "a", "durationSec": 2 } ] }"#;
    assert_eq!(errors(whole), [("json".to_string(), 1)]);
    // Aussi au milieu d'un film : une clé suivie de deux-points.
    assert_eq!(errors("fps 30\ntitle: \"Film\""), [("json".to_string(), 2)]);
    assert_eq!(
        errors("scene a \"A\" 2s {\n  \"layers\": [{ \"use\": \"./t.tsx\" }]\n}"),
        [("json".to_string(), 2)]
    );
    // Les deux-points d'un type, d'un format ou d'un texte ne sont pas du JSON.
    let fine = "extern ./t.tsx { texte: text }\nformat 16:9\nscene a \"A : B\" 2s { layer ./t.tsx { texte \"a: b\" } }";
    assert_eq!(errors(fine), []);
    // Un guillemet autour d'une clé nommée comme un mot du langage reste permis.
    same("\"scene\" 3", r#"{ "scene": 3 }"#);
    let rule = ms_mde_lang::explain::explain("json").expect("l'explication");
    assert_eq!(errors(rule.wrong), [("json".to_string(), 1)]);
    assert_eq!(errors(rule.right), []);
}

#[test]
fn the_shortcuts_write_the_usual_film_json() {
    same(
        r#"
mde 5
title "Ma première vidéo"
asset rue image ./medias/rue.jpg
data ventes ./donnees/ventes.json

scene boule "La boule tombe" 4s {
  narrationMode silent
  cue 1.2s pop-card
  layer scene-3d {
    ground studio
    view { position 0 1.6 7, lookAt 0 1.3 0 }
    object sphere {
      material lacquer
      keyframe 0s { position 0 5 0 }
      keyframe 600ms { position 0 0 0, ease launch }
    }
    swarm points { count 2000 }
    light { position 1 2 3 }
    waypoint 0s { position 0 1 5 }
  }
  layer ./titre.tsx {
    from 0.8s
    place bottom
    texte Bonjour
  }
}
"#,
        r#"{
  "$schema": "mde/v5", "schemaVersion": "5.0.0", "title": "Ma première vidéo",
  "imports": { "assets": { "rue": { "type": "image", "src": "./medias/rue.jpg" } }, "data": { "ventes": "./donnees/ventes.json" } },
  "scenes": [{
    "id": "boule", "title": "La boule tombe", "durationSec": 4, "narrationMode": "silent",
    "cues": [{ "atSec": 1.2, "sfx": "pop-card" }],
    "layers": [
      { "use": "scene-3d", "props": {
        "sol": "studio", "vue": { "position": [0, 1.6, 7], "regard": [0, 1.3, 0] },
        "objets": [{ "forme": "sphere", "matiere": "laque", "cles": [{ "a": 0, "position": [0, 5, 0] }, { "a": 0.6, "position": [0, 0, 0], "elan": "lance" }] }],
        "nuees": [{ "genre": "points", "nombre": 2000 }],
        "lumieres": [{ "position": [1, 2, 3] }],
        "trajet": [{ "a": 0, "position": [0, 1, 5] }]
      } },
      { "use": "./titre.tsx", "de": 0.8, "place": "bas", "props": { "texte": "Bonjour" } }
    ]
  }]
}"#,
    );
}

#[test]
fn a_prop_named_like_a_layer_key_goes_in_props() {
    same(
        "scene a { layer ./carte.tsx { from 1s\n props { place Paris } } }",
        r#"{ "scenes": [{ "id": "a", "layers": [{ "use": "./carte.tsx", "de": 1, "props": { "place": "Paris" } }] }] }"#,
    );
}

#[test]
fn names_templates_loops_and_conditions() {
    same(
        r##"
let accent = #ff4d12
let duree = 3s
template titre(texte, couleur = "#ffffff") {
  layer ./titre.tsx { texte $texte, couleur $couleur }
}
for i in 0..3 {
  scene ("plan-" + $i) ($duree + $i * 0.5s) {
    include titre { texte ("Plan " + ($i + 1)) }
    if ($i == 0) { cue 0.5s }
  }
}
"##,
        r##"{ "scenes": [
          { "id": "plan-0", "durationSec": 3, "cues": [{ "atSec": 0.5 }], "layers": [{ "use": "./titre.tsx", "props": { "texte": "Plan 1", "couleur": "#ffffff" } }] },
          { "id": "plan-1", "durationSec": 3.5, "layers": [{ "use": "./titre.tsx", "props": { "texte": "Plan 2", "couleur": "#ffffff" } }] },
          { "id": "plan-2", "durationSec": 4, "layers": [{ "use": "./titre.tsx", "props": { "texte": "Plan 3", "couleur": "#ffffff" } }] }
        ] }"##,
    );
}

#[test]
fn defaults_fill_what_a_scene_does_not_say() {
    same(
        r#"
default scene {
  narrationMode silent
  transition { type cut, duration 0 }
  layer ./logo.tsx
}
default layer ./titre.tsx { couleur blanc }
scene a 2s { layer ./titre.tsx { texte A } }
scene b 2s { narrationMode voice }
"#,
        r#"{ "scenes": [
          { "id": "a", "durationSec": 2, "layers": [{ "use": "./titre.tsx", "props": { "texte": "A", "couleur": "blanc" } }, { "use": "./logo.tsx" }],
            "narrationMode": "silent", "transition": { "type": "cut", "duration": 0 } },
          { "id": "b", "durationSec": 2, "narrationMode": "voice", "transition": { "type": "cut", "duration": 0 }, "layers": [{ "use": "./logo.tsx" }] }
        ] }"#,
    );
}

#[test]
fn units_are_converted_and_checked() {
    same("scene a 1.5min { layer scene-3d { object box { size 20cm, rotate 0 (pi * 1rad / pi) 0 } } }",
        r#"{ "scenes": [{ "id": "a", "durationSec": 90, "layers": [{ "use": "scene-3d", "props": { "objets": [{ "forme": "boite", "taille": 0.2, "tourne": [0, 57.29577951308232, 0] }] } }] }] }"#);
    assert_eq!(warnings("scene a 4m"), vec!["unit"]);
    assert_eq!(
        warnings("scene a { layer scene-3d { object box { position 0 1s 0 } } }"),
        vec!["unit"]
    );
}

#[test]
fn trigonometry_is_in_degrees_like_film_json() {
    let out = json("x (sin(90))\ny (cos(180))");
    assert_eq!(out, r#"{"x":1,"y":-1}"#);
}

#[test]
fn errors_say_where_and_what_to_do() {
    // Une clé donnée deux fois.
    assert_eq!(errors("fps 30\nfps 24"), vec![("duplicate".to_string(), 2)]);
    // Un nom inconnu, avec la correction proposée.
    let out = compile_source(
        "let couleur = #fff\nscene a { layer x { c $coleur } }",
        "film.mdsl",
        None,
    );
    let d = out
        .diags
        .iter()
        .find(|d| d.code == "unknown-name")
        .expect("une erreur");
    assert_eq!(d.line, 2);
    assert!(
        d.aide.as_deref().unwrap_or_default().contains("$couleur"),
        "{:?}",
        d.aide
    );
    // Une formule du moteur écrite comme un calcul : l'aide dit de la mettre entre guillemets.
    let out = compile_source("tourne (sin(t * 3))", "film.mdsl", None);
    assert!(out
        .diags
        .iter()
        .any(|d| d.code == "calculation"
            && d.aide.as_deref().unwrap_or_default().contains("guillemets")));
    // Un raccourci au mauvais endroit.
    assert_eq!(
        errors("object sphere { taille 1 }"),
        vec![("misplaced".to_string(), 1)]
    );
    // Un bloc jamais fermé est signalé à son ouverture.
    assert_eq!(
        errors("scene a {\n  layer x {\n"),
        vec![("brace".to_string(), 2), ("brace".to_string(), 1)]
    );
    // Un modèle appelé avec un paramètre mal écrit.
    let e = errors("template t(texte) { a $texte }\ninclude t { txte 1 }");
    assert!(e.iter().any(|(c, _)| c == "unknown-parameter"), "{e:?}");
    assert!(e.iter().any(|(c, _)| c == "missing-parameter"), "{e:?}");
    // Plusieurs fautes sont toutes rapportées, pas seulement la première.
    assert_eq!(errors("a\nb 1\nc\n").len(), 2);
}

#[test]
fn quoted_words_stay_text() {
    same(
        r#"a "$pas-une-variable"
b "true"
c "4s""#,
        r#"{ "a": "$pas-une-variable", "b": "true", "c": "4s" }"#,
    );
    // Les références de film.json restent des textes.
    same(
        "src $assets.rue\nat $voice.budget#2",
        r#"{ "src": "$assets.rue", "at": "$voice.budget#2" }"#,
    );
}

#[test]
fn every_value_can_be_located_in_the_text() {
    let text = "scene a {\n  layer ./x.tsx {\n    texte Bonjour\n  }\n}\n";
    let out = compile_source(text, "film.mdsl", None);
    assert_eq!(
        out.locate("scenes[0].layers[0].props.texte"),
        Some("film.mdsl:3:5")
    );
    assert_eq!(
        out.locate("scenes[0].layers[0].props.inconnu"),
        Some("film.mdsl:2:3")
    );
    assert_eq!(out.locate("scenes[0]"), Some("film.mdsl:1:1"));
}

#[test]
fn raw_text_keeps_code_as_written() {
    let out = compile_source(
        "code `fn forme(k: f32) -> vec3f {\n  return vec3f(k);\n}`",
        "film.mdsl",
        None,
    );
    assert_eq!(
        out.value.get("code"),
        Some(&Value::Str(
            "fn forme(k: f32) -> vec3f {\n  return vec3f(k);\n}".into()
        ))
    );
}

#[test]
fn a_film_imports_only_from_its_own_folder() {
    let root = std::env::temp_dir().join(format!("mde-importe-{}", std::process::id()));
    let film = root.join("film");
    std::fs::create_dir_all(&film).unwrap();
    std::fs::write(
        film.join("commun.mdsl"),
        "let accent = #ff4d12\ntemplate fond(c) { layer background { color $c } }",
    )
    .unwrap();
    std::fs::write(root.join("dehors.mdsl"), "let x = 1").unwrap();
    std::fs::write(
        film.join("film.mdsl"),
        "import ./commun.mdsl\nscene a { include fond { c $accent } }",
    )
    .unwrap();
    let out = ms_mde_lang::compile_file(&film.join("film.mdsl")).unwrap();
    assert!(
        out.ok(),
        "{:?}",
        out.diags.iter().map(|d| d.render(None)).collect::<Vec<_>>()
    );
    assert_eq!(
        to_json(&out.value, false),
        r##"{"scenes":[{"id":"a","layers":[{"use":"fond","props":{"couleur":"#ff4d12"}}]}]}"##
    );
    std::fs::write(film.join("film.mdsl"), "import ../dehors.mdsl").unwrap();
    let out = ms_mde_lang::compile_file(&film.join("film.mdsl")).unwrap();
    assert!(out
        .diags
        .iter()
        .any(|d| d.code == "import" && d.message.contains("hors du dossier")));
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn injected_code_is_kept_exactly() {
    // Un bloc : le retrait de la fermeture est ôté, le reste est gardé tel quel.
    let text = "scene a {\n  layer scene-hdr {\n    swarm lines {\n      code ```\n        fn forme(k: f32, s: f32, t: f32) -> vec3f {\n          return vec3f(k, s, t);\n        }\n        ```\n    }\n  }\n}";
    let out = compile_source(text, "film.mdsl", None);
    assert!(
        out.ok(),
        "{:?}",
        out.diags
            .iter()
            .map(|d| d.render(Some(text)))
            .collect::<Vec<_>>()
    );
    let swarm = &out
        .value
        .get("scenes")
        .and_then(|s| match s {
            Value::Arr(a) => a.first(),
            _ => None,
        })
        .unwrap();
    let json = to_json(swarm, false);
    assert!(
        json.contains(
            r#""code":"fn forme(k: f32, s: f32, t: f32) -> vec3f {\n  return vec3f(k, s, t);\n}""#
        ),
        "{json}"
    );
    // Du JavaScript qui contient lui-même des accents graves.
    same(
        "customHtml ````\n  <script>const s = `a ${b}`; // ```</script>\n  ````",
        r#"{ "customHtml": "<script>const s = `a ${b}`; // ```</script>" }"#,
    );
    same("code ``let s = `a`;``", r#"{ "code": "let s = `a`;" }"#);
    // Une ligne moins en retrait que la fermeture est une erreur, pas un texte tronqué.
    assert_eq!(
        errors("code ```\nx\n  ```").first().map(|e| e.0.as_str()),
        Some("open-text")
    );
}

/// Les exemples `mdsl` des README se compilent : la vitrine dit vrai.
#[test]
fn the_examples_of_the_readme_compile() {
    for readme in ["../../README.md", "../../README.fr.md"] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(readme);
        // Sous Windows, git peut rendre le README avec des fins de ligne CRLF.
        let text = std::fs::read_to_string(&path)
            .expect("README")
            .replace("\r\n", "\n");
        let blocks: Vec<&str> = text
            .split("```mdsl\n")
            .skip(1)
            .map(|b| b.split("\n```").next().unwrap_or(""))
            .collect();
        assert!(!blocks.is_empty(), "{readme} n'a pas d'exemple mdsl");
        for block in blocks {
            let film = json(block);
            assert!(film.contains("\"scenes\""), "{readme} : {film}");
        }
    }
}

/// Le film de « Start here », que les IA copient, se compile sans erreur ni avertissement.
#[test]
fn the_film_of_the_guide_compiles_without_warning() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.agents/skills/mde/references/film-mdsl.md");
    let text = std::fs::read_to_string(path)
        .expect("film-mdsl.md")
        .replace("\r\n", "\n");
    let start = text.split("## Start here").nth(1).expect("Start here");
    let block = start
        .split("```mdsl\n")
        .nth(1)
        .and_then(|b| b.split("\n```").next())
        .expect("un film");
    let out = compile_source(block, "film.mdsl", None);
    assert!(
        out.diags.is_empty(),
        "{:?}",
        out.diags
            .iter()
            .map(|d| d.render(Some(block)))
            .collect::<Vec<_>>()
    );
}

/// Des mots seuls à la suite : une liste, avec un avertissement qui donne les deux écritures.
#[test]
fn words_without_quotes_are_reported() {
    let out = compile_source(
        "mde 5\nscene a \"A\" 1s {\n  layer ./t.tsx { texte Bonjour le monde, tags [a, b], position 0 1 2 }\n}",
        "film.mdsl",
        None,
    );
    let codes: Vec<&str> = out.diags.iter().map(|d| d.code).collect();
    assert_eq!(codes, ["unquoted-words"]);
    assert!(out.diags[0]
        .aide
        .as_deref()
        .unwrap_or("")
        .contains("\"Bonjour le monde\""));
}

/// Un mot français du langage d'avant : un avertissement qui donne le mot anglais.
#[test]
fn a_french_word_of_the_language_is_reported() {
    let out = compile_source(
        "mde 5\nscene a \"A\" 1s {\n  layer scene-3d { objet sphere { material lacquer } }\n}",
        "film.mdsl",
        None,
    );
    assert!(!out.ok(), "English only: a French word is an error");
    assert_eq!(out.diags[0].code, "english-only");
    assert!(out.diags[0]
        .aide
        .as_deref()
        .unwrap_or("")
        .contains("object"));
    // A setting of the engine, written in French, gives the English word too.
    let out = compile_source(
        "mde 5\nscene a \"A\" 1s {\n  layer scene-3d { object sphere { matiere laque } }\n}",
        "film.mdsl",
        None,
    );
    let said: Vec<String> = out
        .diags
        .iter()
        .map(|d| d.aide.clone().unwrap_or_default())
        .collect();
    assert!(said.iter().any(|a| a.contains("« material »")), "{said:?}");
}

#[test]
fn invalid_colors_and_word_lists_fail_at_their_line() {
    let ok = compile_source(
        r##"mde 5
let accent = #ff4d12
scene s "S" 4s {
  layer background {
    color #0f172a
    toColor "rgb(10, 20, 30)"
  }
  layer scene-3d {
    light { color $accent, position 0 2 2 }
    sun { color gold }
    object sphere { color [#7fe9e0, #2fa6c8] }
    swarm { color [rebeccapurple, #fff] }
  }
}
"##,
        "film.mdsl",
        None,
    );
    let errs: Vec<_> = ok.diags.iter().filter(|d| d.is_error()).collect();
    assert!(errs.is_empty(), "{errs:#?}");

    // Single-color setting rejects a list of words at its exact line.
    let bad_list = compile_source(
        "mde 5\nscene s \"S\" 4s {\n  layer background {\n    color dark blue\n  }\n}\n",
        "film.mdsl",
        None,
    );
    let err = bad_list
        .diags
        .iter()
        .find(|d| d.code == "invalid-color")
        .expect("expected invalid-color for background color dark blue");
    assert_eq!(err.line, 4, "{err:#?}");

    // Single-color setting rejects an arbitrary word.
    let bad_word = compile_source(
        "mde 5\nscene s \"S\" 4s {\n  layer background {\n    toColor dark\n  }\n}\n",
        "film.mdsl",
        None,
    );
    let err = bad_word
        .diags
        .iter()
        .find(|d| d.code == "invalid-color")
        .expect("expected invalid-color for toColor dark");
    assert_eq!(err.line, 4, "{err:#?}");

    // Multi-color setting rejects invalid words in a list at its line.
    let bad_swarm = compile_source(
        "mde 5\nscene s \"S\" 4s {\n  layer scene-3d {\n    swarm {\n      color dark blue\n    }\n  }\n}\n",
        "film.mdsl",
        None,
    );
    let errs: Vec<_> = bad_swarm
        .diags
        .iter()
        .filter(|d| d.code == "invalid-color")
        .collect();
    assert!(!errs.is_empty(), "{:#?}", bad_swarm.diags);
    assert_eq!(errs[0].line, 5, "{errs:#?}");
}

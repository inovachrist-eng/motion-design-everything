//! Ce que le langage promet, phrase par phrase de la documentation.

use ms_mde_lang::{compile_source, parse_json, to_json, Value};

fn json(text: &str) -> String {
    let out = compile_source(text, "film.mde", None);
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
    let got = compile_source(mde, "film.mde", None);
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
    compile_source(text, "film.mde", None)
        .diags
        .into_iter()
        .filter(|d| d.is_error())
        .map(|d| (d.code.to_string(), d.line))
        .collect()
}

fn warnings(text: &str) -> Vec<String> {
    compile_source(text, "film.mde", None)
        .diags
        .into_iter()
        .filter(|d| !d.is_error())
        .map(|d| d.code.to_string())
        .collect()
}

#[test]
fn a_json_film_is_already_a_mde_text() {
    same(
        r#"{ "$schema": "mde/v5", "scenes": [ { "id": "a", "durationSec": 2 } ] }"#,
        r#"{ "$schema": "mde/v5", "scenes": [ { "id": "a", "durationSec": 2 } ] }"#,
    );
    // Les habitudes du JSON passent : deux-points, virgules, guillemets sur les clés.
    same(
        "fps: 30,\n\"title\": \"Film\",",
        r#"{ "fps": 30, "title": "Film" }"#,
    );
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
  calque scene-3d {
    sol studio
    vue { position 0 1.6 7, regard 0 1.3 0 }
    objet sphere {
      matiere laque
      cle 0s { position 0 5 0 }
      cle 600ms { position 0 0 0, elan lance }
    }
    nuee points { nombre 2000 }
    lumiere { position 1 2 3 }
    etape 0s { position 0 1 5 }
  }
  calque ./titre.tsx {
    de 0.8s
    place bas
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
        "scene a { calque ./carte.tsx { de 1s\n props { place Paris } } }",
        r#"{ "scenes": [{ "id": "a", "layers": [{ "use": "./carte.tsx", "de": 1, "props": { "place": "Paris" } }] }] }"#,
    );
}

#[test]
fn names_templates_loops_and_conditions() {
    same(
        r##"
soit accent = #ff4d12
soit duree = 3s
modele titre(texte, couleur = "#ffffff") {
  calque ./titre.tsx { texte $texte, couleur $couleur }
}
pour i dans 0..3 {
  scene ("plan-" + $i) ($duree + $i * 0.5s) {
    inclure titre { texte ("Plan " + ($i + 1)) }
    si ($i == 0) { cue 0.5s }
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
defaut scene {
  narrationMode silent
  transition { type cut, duration 0 }
  calque ./logo.tsx
}
defaut calque ./titre.tsx { couleur blanc }
scene a 2s { calque ./titre.tsx { texte A } }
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
    same("scene a 1.5min { calque scene-3d { objet boite { taille 20cm, tourne 0 (pi * 1rad / pi) 0 } } }",
        r#"{ "scenes": [{ "id": "a", "durationSec": 90, "layers": [{ "use": "scene-3d", "props": { "objets": [{ "forme": "boite", "taille": 0.2, "tourne": [0, 57.29577951308232, 0] }] } }] }] }"#);
    assert_eq!(warnings("scene a 4m"), vec!["unite"]);
    assert_eq!(
        warnings("scene a { calque scene-3d { objet boite { position 0 1s 0 } } }"),
        vec!["unite"]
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
    assert_eq!(errors("fps 30\nfps 24"), vec![("doublon".to_string(), 2)]);
    // Un nom inconnu, avec la correction proposée.
    let out = compile_source(
        "soit couleur = #fff\nscene a { calque x { c $coleur } }",
        "film.mde",
        None,
    );
    let d = out
        .diags
        .iter()
        .find(|d| d.code == "nom-inconnu")
        .expect("une erreur");
    assert_eq!(d.line, 2);
    assert!(
        d.aide.as_deref().unwrap_or_default().contains("$couleur"),
        "{:?}",
        d.aide
    );
    // Une formule du moteur écrite comme un calcul : l'aide dit de la mettre entre guillemets.
    let out = compile_source("tourne (sin(t * 3))", "film.mde", None);
    assert!(out.diags.iter().any(
        |d| d.code == "calcul" && d.aide.as_deref().unwrap_or_default().contains("guillemets")
    ));
    // Un raccourci au mauvais endroit.
    assert_eq!(
        errors("objet sphere { taille 1 }"),
        vec![("mal-place".to_string(), 1)]
    );
    // Un bloc jamais fermé est signalé à son ouverture.
    assert_eq!(
        errors("scene a {\n  calque x {\n"),
        vec![("accolade".to_string(), 2), ("accolade".to_string(), 1)]
    );
    // Un modèle appelé avec un paramètre mal écrit.
    let e = errors("modele t(texte) { a $texte }\ninclure t { txte 1 }");
    assert!(e.iter().any(|(c, _)| c == "parametre-inconnu"), "{e:?}");
    assert!(e.iter().any(|(c, _)| c == "parametre-manquant"), "{e:?}");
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
    let text = "scene a {\n  calque ./x.tsx {\n    texte Bonjour\n  }\n}\n";
    let out = compile_source(text, "film.mde", None);
    assert_eq!(
        out.locate("scenes[0].layers[0].props.texte"),
        Some("film.mde:3:5")
    );
    assert_eq!(
        out.locate("scenes[0].layers[0].props.inconnu"),
        Some("film.mde:2:3")
    );
    assert_eq!(out.locate("scenes[0]"), Some("film.mde:1:1"));
}

#[test]
fn raw_text_keeps_code_as_written() {
    let out = compile_source(
        "code `fn forme(k: f32) -> vec3f {\n  return vec3f(k);\n}`",
        "film.mde",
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
        film.join("commun.mde"),
        "soit accent = #ff4d12\nmodele fond(c) { calque fond { couleur $c } }",
    )
    .unwrap();
    std::fs::write(root.join("dehors.mde"), "soit x = 1").unwrap();
    std::fs::write(
        film.join("film.mde"),
        "importe ./commun.mde\nscene a { inclure fond { c $accent } }",
    )
    .unwrap();
    let out = ms_mde_lang::compile_file(&film.join("film.mde")).unwrap();
    assert!(
        out.ok(),
        "{:?}",
        out.diags.iter().map(|d| d.render(None)).collect::<Vec<_>>()
    );
    assert_eq!(
        to_json(&out.value, false),
        r##"{"scenes":[{"id":"a","layers":[{"use":"fond","props":{"couleur":"#ff4d12"}}]}]}"##
    );
    std::fs::write(film.join("film.mde"), "importe ../dehors.mde").unwrap();
    let out = ms_mde_lang::compile_file(&film.join("film.mde")).unwrap();
    assert!(out
        .diags
        .iter()
        .any(|d| d.code == "importe" && d.message.contains("hors du dossier")));
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn injected_code_is_kept_exactly() {
    // Un bloc : le retrait de la fermeture est ôté, le reste est gardé tel quel.
    let text = "scene a {\n  calque scene-hdr {\n    nuee traits {\n      code ```\n        fn forme(k: f32, s: f32, t: f32) -> vec3f {\n          return vec3f(k, s, t);\n        }\n        ```\n    }\n  }\n}";
    let out = compile_source(text, "film.mde", None);
    assert!(
        out.ok(),
        "{:?}",
        out.diags
            .iter()
            .map(|d| d.render(Some(text)))
            .collect::<Vec<_>>()
    );
    let nuee = &out
        .value
        .get("scenes")
        .and_then(|s| match s {
            Value::Arr(a) => a.first(),
            _ => None,
        })
        .unwrap();
    let json = to_json(nuee, false);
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
        Some("texte-ouvert")
    );
    // Le texte relu redonne le même code, accents graves et retours à la ligne compris.
    let film =
        parse_json(r#"{ "a": "x\n  `y`\n```z\n", "b": ["l1\nl2", 1], "c": "\n\nfin" }"#).unwrap();
    let back = parse_json(&ms_mde_lang::decompile(&film)).unwrap();
    assert!(
        back.same(&film),
        "{}",
        film.first_difference(&back, "").unwrap_or_default()
    );
}

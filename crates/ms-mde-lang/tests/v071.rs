//! Tests for Motion Studio 0.7.3: English-only 3D settings (`schemas/mdsl-words.txt`),
//! `shake`, `dB` unit, `bezier(...)`/`spring` easing, and Sound 0.7.3.

use ms_mde_lang::artistique::validate::validate;
use ms_mde_lang::{compile_source, to_json, Value};

fn arr(v: &Value) -> &[Value] {
    match v {
        Value::Arr(a) => a,
        other => panic!("expected array, got {}", to_json(other, false)),
    }
}

fn compile_ok(src: &str) -> Value {
    let out = compile_source(src, "film.mdsl", None);
    assert!(
        out.ok(),
        "unexpected errors:\n{}",
        out.diags
            .iter()
            .map(|d| d.render(Some(src)))
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert!(
        out.diags.is_empty(),
        "unexpected warnings:\n{}",
        out.diags
            .iter()
            .map(|d| d.render(Some(src)))
            .collect::<Vec<_>>()
            .join("\n")
    );
    out.value
}

#[test]
fn english_3d_settings_and_shake_compile_to_canonical_engine_keys() {
    let src = r#"
mde 5
title "3D English 0.7.3"
scene s1 "Hero" 6s {
    layer scene-hdr {
        place top-left
        location studio
        ground polished
        speed 1.5
        timeMap [[0, 0], [6, 9]]
        shine 0.4
        object polygon {
            size 2m
            color #ff5500
            material metal
            rotate 45deg
            contour [[0, 0], [1, 0], [1, 1]]
            squareness 0.2
            rounding 0.1
            keyframe 2s {
                ease spring
                size 1.2m
            }
            keyframe 4s {
                ease "bezier(0.2, 0.8, 0.2, 1)"
                size 1.0m
            }
        }
        swarm points {
            count 120
            params [1.0, 2.0, 3.0]
            data [0.1, 0.2, 0.3, 0.4]
        }
        light {
            follow torso
            color #ffffff
            strength 2.5
        }
        waypoint 3s {
            focal 50
            lookAt [1m, 0m, 0m]
        }
        shake 2.3s {
            strength 0.08
            duration 0.35s
        }
    }
}
"#;
    let val = compile_ok(src);
    let layer = &arr(arr(val.get("scenes").unwrap())[0].get("layers").unwrap())[0];

    assert_eq!(layer.get("place").unwrap().as_str(), Some("haut-gauche"));

    let props = layer.get("props").unwrap();
    assert_eq!(props.get("lieu").unwrap().as_str(), Some("studio"));
    assert_eq!(props.get("sol").unwrap().as_str(), Some("poli"));
    assert_eq!(props.get("vitesse").unwrap().as_num(), Some(1.5));
    assert_eq!(arr(props.get("temps").unwrap()).len(), 2);
    assert_eq!(props.get("eclat").unwrap().as_num(), Some(0.4));

    let obj = &arr(props.get("objets").unwrap())[0];
    assert_eq!(obj.get("forme").unwrap().as_str(), Some("polygone"));
    assert_eq!(obj.get("taille").unwrap().as_num(), Some(2.0));
    assert_eq!(obj.get("couleur").unwrap().as_str(), Some("#ff5500"));
    assert_eq!(obj.get("matiere").unwrap().as_str(), Some("metal"));
    assert_eq!(obj.get("tourne").unwrap().as_num(), Some(45.0));
    assert_eq!(arr(obj.get("contour").unwrap()).len(), 3);
    assert_eq!(obj.get("carre").unwrap().as_num(), Some(0.2));
    assert_eq!(obj.get("arrondi").unwrap().as_num(), Some(0.1));

    let kf0 = &arr(obj.get("cles").unwrap())[0];
    assert_eq!(kf0.get("a").unwrap().as_num(), Some(2.0));
    assert_eq!(kf0.get("elan").unwrap().as_str(), Some("ressort"));
    assert_eq!(kf0.get("taille").unwrap().as_num(), Some(1.2));

    let kf1 = &arr(obj.get("cles").unwrap())[1];
    assert_eq!(
        kf1.get("elan").unwrap().as_str(),
        Some("bezier(0.2, 0.8, 0.2, 1)")
    );

    let swarm = &arr(props.get("nuees").unwrap())[0];
    assert_eq!(swarm.get("genre").unwrap().as_str(), Some("points"));
    assert_eq!(swarm.get("nombre").unwrap().as_num(), Some(120.0));
    assert_eq!(arr(swarm.get("params").unwrap()).len(), 3);
    assert_eq!(arr(swarm.get("donnees").unwrap()).len(), 4);

    let light = &arr(props.get("lumieres").unwrap())[0];
    assert_eq!(light.get("suit").unwrap().as_str(), Some("torso"));
    assert_eq!(light.get("couleur").unwrap().as_str(), Some("#ffffff"));
    assert_eq!(light.get("force").unwrap().as_num(), Some(2.5));

    let wp = &arr(props.get("trajet").unwrap())[0];
    assert_eq!(wp.get("a").unwrap().as_num(), Some(3.0));
    assert_eq!(wp.get("focale").unwrap().as_num(), Some(50.0));
    assert_eq!(arr(wp.get("regard").unwrap()).len(), 3);

    let shake = &arr(props.get("secousses").unwrap())[0];
    assert_eq!(shake.get("a").unwrap().as_num(), Some(2.3));
    assert_eq!(shake.get("force").unwrap().as_num(), Some(0.08));
    assert_eq!(shake.get("duree").unwrap().as_num(), Some(0.35));
}

#[test]
fn sound_071_loudness_db_rich_cues_and_music_audiotrack_coexist() {
    let src = r#"
mde 5
title "Sound 0.7.3"
direction {
    loudness -14
    audioTrack ./voix/narration.wav
    music {
        path ./medias/theme.mp3
        volume 0.15
    }
}
scene s1 "Intro" 5s {
    narrationMode silent
    cue 2.4s impact-sub-sismique {
        volume -6dB
        pitch 0.85
    }
    cue 3.2s ./sons/clang.wav {
        volume -10
        pitch 1.1
    }
}
"#;
    let val = compile_ok(src);
    let dir = val.get("direction").unwrap();
    assert_eq!(dir.get("loudness").unwrap().as_num(), Some(-14.0));
    assert_eq!(
        dir.get("audioTrack").unwrap().as_str(),
        Some("./voix/narration.wav")
    );
    assert_eq!(
        dir.get("music").unwrap().get("path").unwrap().as_str(),
        Some("./medias/theme.mp3")
    );

    let cues = arr(arr(val.get("scenes").unwrap())[0].get("cues").unwrap());
    assert_eq!(cues.len(), 2);

    assert_eq!(cues[0].get("atSec").unwrap().as_num(), Some(2.4));
    assert_eq!(
        cues[0].get("sfx").unwrap().as_str(),
        Some("impact-sub-sismique")
    );
    assert_eq!(cues[0].get("volume").unwrap().as_num(), Some(-6.0));
    assert_eq!(cues[0].get("pitch").unwrap().as_num(), Some(0.85));

    assert_eq!(cues[1].get("atSec").unwrap().as_num(), Some(3.2));
    assert_eq!(
        cues[1].get("sfx").unwrap().as_str(),
        Some("./sons/clang.wav")
    );
    assert_eq!(cues[1].get("volume").unwrap().as_num(), Some(-10.0));
    assert_eq!(cues[1].get("pitch").unwrap().as_num(), Some(1.1));

    let issues = validate(&val).unwrap_or_default();
    let audio_errors: Vec<_> = issues
        .iter()
        .filter(|i| {
            i.severity == ms_mde_lang::diag::Severity::Error
                && (i.message.contains("music") || i.message.contains("audioTrack"))
        })
        .collect();
    assert!(
        audio_errors.is_empty(),
        "unexpected audio errors: {audio_errors:?}"
    );
}

#[test]
fn direction_genre_english_only_validated() {
    let valid = "mde 5\ntitle \"Genre OK\"\ndirection {\n    genre tutorial\n}\nscene s1 \"Intro\" 3s {\n    narrationMode silent\n}\n";
    let val = compile_ok(valid);
    assert_eq!(
        val.get("direction")
            .and_then(|d| d.get("genre"))
            .and_then(|g| g.as_str()),
        Some("tutorial")
    );

    for bad in ["banana", "tuto"] {
        let src = format!(
            "mde 5\ntitle \"Genre Bad\"\ndirection {{\n    genre {bad}\n}}\nscene s1 \"Intro\" 3s {{\n    narrationMode silent\n}}\n"
        );
        let out = ms_mde_lang::compile_source(&src, "film.mdsl", None);
        let errs: Vec<_> = out.diags.iter().filter(|d| d.is_error()).collect();
        assert_eq!(errs.len(), 1, "expected 1 error for {bad}: {errs:?}");
        let err = errs[0];
        assert_eq!(err.line, 4, "expected line 4 for {bad}: {err:?}");
        let sug = err.aide.as_deref().unwrap_or("");
        assert!(
            sug.contains("tutorial") && sug.contains("product") && sug.contains("ambient"),
            "suggestion for {bad} should list valid genres: {sug:?}"
        );
    }
}

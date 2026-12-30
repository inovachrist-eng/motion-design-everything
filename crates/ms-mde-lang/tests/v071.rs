//! Tests for Motion Studio v0.7.1: bilingual 3D aliases, `shake`, `dB` unit, and Sound 0.7.1.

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
fn english_3d_aliases_and_shake_compile_to_canonical_french_keys() {
    let src = r#"
mde 5
title "3D Aliases"
scene s1 "Hero" 6s {
    layer scene-hdr {
        place haut-gauche
        setting studio
        ground stone
        speed 1.5
        timeMap [[0, 0], [6, 9]]
        glow 0.4
        lookAt [0m, 1m, 0m]
        fov 35
        object {
            shape polygone
            size 2m
            color #ff5500
            material metal
            rotate 45deg
            polygon [[0, 0], [1, 0], [1, 1]]
            profile [[0, 0], [0.5, 1]]
            square 0.2
            round 0.1
            sharpness 0.8
            keyframe 2s {
                ease doux
                scale 1.2m
            }
        }
        swarm dots {
            count 120
            data [0.1, 0.2, 0.3]
            outline [[0, 0], [2, 2]]
            lathe [[0, 0], [1, 1]]
        }
        light {
            follow camera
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

    // `place` must NOT be aliased: it stays at layer level.
    assert_eq!(layer.get("place").unwrap().as_str(), Some("haut-gauche"));

    let props = layer.get("props").unwrap();
    assert_eq!(props.get("lieu").unwrap().as_str(), Some("studio"));
    assert_eq!(props.get("sol").unwrap().as_str(), Some("stone"));
    assert_eq!(props.get("vitesse").unwrap().as_num(), Some(1.5));
    assert_eq!(arr(props.get("temps").unwrap()).len(), 2);
    assert_eq!(props.get("eclat").unwrap().as_num(), Some(0.4));
    assert_eq!(arr(props.get("regard").unwrap()).len(), 3);
    assert_eq!(props.get("focale").unwrap().as_num(), Some(35.0));

    let obj = &arr(props.get("objets").unwrap())[0];
    assert_eq!(obj.get("forme").unwrap().as_str(), Some("polygone"));
    assert_eq!(obj.get("taille").unwrap().as_num(), Some(2.0));
    assert_eq!(obj.get("couleur").unwrap().as_str(), Some("#ff5500"));
    assert_eq!(obj.get("matiere").unwrap().as_str(), Some("metal"));
    assert_eq!(obj.get("tourne").unwrap().as_num(), Some(45.0));
    assert_eq!(arr(obj.get("contour").unwrap()).len(), 3);
    assert_eq!(arr(obj.get("profil").unwrap()).len(), 2);
    assert_eq!(obj.get("carre").unwrap().as_num(), Some(0.2));
    assert_eq!(obj.get("arrondi").unwrap().as_num(), Some(0.1));
    assert_eq!(obj.get("nettete").unwrap().as_num(), Some(0.8));

    let kf = &arr(obj.get("cles").unwrap())[0];
    assert_eq!(kf.get("a").unwrap().as_num(), Some(2.0));
    assert_eq!(kf.get("elan").unwrap().as_str(), Some("doux"));
    assert_eq!(kf.get("taille").unwrap().as_num(), Some(1.2));

    let swarm = &arr(props.get("nuees").unwrap())[0];
    assert_eq!(swarm.get("nombre").unwrap().as_num(), Some(120.0));
    assert_eq!(arr(swarm.get("donnees").unwrap()).len(), 3);
    assert_eq!(arr(swarm.get("contour").unwrap()).len(), 2);
    assert_eq!(arr(swarm.get("profil").unwrap()).len(), 2);

    let light = &arr(props.get("lumieres").unwrap())[0];
    assert_eq!(light.get("suit").unwrap().as_str(), Some("camera"));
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
fn sound_v071_loudness_db_unit_and_cues() {
    let src = r#"
mde 5
title "Sound 0.7.1"
direction {
    loudness -14
    music "./music/bed.mp3"
    audioTrack "./voix/master.wav"
}
scene s1 "Hit" 4s {
    cue 2.4s ./sounds/hit.wav {
        volume -6dB
        pitch 0.85
    }
    cue 1.0s glass-break {
        volume -10
    }
}
"#;
    let val = compile_ok(src);
    let dir = val.get("direction").unwrap();
    assert_eq!(dir.get("loudness").unwrap().as_num(), Some(-14.0));

    let cues = arr(arr(val.get("scenes").unwrap())[0].get("cues").unwrap());
    assert_eq!(cues.len(), 2);

    assert_eq!(cues[0].get("atSec").unwrap().as_num(), Some(2.4));
    assert_eq!(
        cues[0].get("sfx").unwrap().as_str(),
        Some("./sounds/hit.wav")
    );
    assert_eq!(cues[0].get("volume").unwrap().as_num(), Some(-6.0));
    assert_eq!(cues[0].get("pitch").unwrap().as_num(), Some(0.85));

    assert_eq!(cues[1].get("atSec").unwrap().as_num(), Some(1.0));
    assert_eq!(cues[1].get("sfx").unwrap().as_str(), Some("glass-break"));
    assert_eq!(cues[1].get("volume").unwrap().as_num(), Some(-10.0));

    // Also verify loudness with explicit dB unit compiles to the same number.
    let src_db = r#"
mde 5
title "Loudness dB"
direction {
    loudness -14dB
}
scene s1 "One" 3s
"#;
    let val_db = compile_ok(src_db);
    assert_eq!(
        val_db
            .get("direction")
            .unwrap()
            .get("loudness")
            .unwrap()
            .as_num(),
        Some(-14.0)
    );

    // Ensure music + audioTrack coexistence is never rejected by validate().
    let json = to_json(&val, false);
    if let Some(checks) = validate(&val) {
        let forbidden = checks.iter().any(|c| {
            let m = c.message.to_lowercase();
            m.contains("music") && m.contains("audiotrack")
        });
        assert!(
            !forbidden,
            "music + audioTrack forbidden in: {json}\nchecks: {checks:?}"
        );
    }
}

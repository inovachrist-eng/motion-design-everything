//! v0.7.6 audit tests for MDSL language ergonomics and validator parity.

use ms_mde_lang::artistique::validate;
use ms_mde_lang::{compile_source, Severity, Value};

fn compile_ok(src: &str) -> Value {
    let out = compile_source(src, "film.mdsl", None);
    let errors: Vec<_> = out
        .diags
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .collect();
    assert!(
        errors.is_empty(),
        "expected no compile errors, got: {errors:?}\n---\n{src}"
    );
    out.value
}

#[test]
fn compiles_default_object_anchor_pivot_polygon_xy_holes_and_shape_shorthand() {
    let src = r#"
film "v076-audit"
format 16:9
fps 30

direction {
  bpm 120
  genre product
  soundbeds [
    { src "./medias/bed.mp3", start 0s, end 4s, fadeIn 0.2s, fadeOut 0.5s, loop false, volume 0.4 }
  ]
}

default object {
  grounded false
}

scene hero 4b {
  layer scene-hdr {
    object polygon {
      plane xy
      contour [[-1, -1], [1, -1], [1, 1], [-1, 1]]
      holes [[[-0.4, -0.4], [0.4, -0.4], [0.4, 0.4], [-0.4, 0.4]]]
      anchor center
      pivot [0, 0.5, 0]
      material lacquer
      color #3b82f6
    }
    swarm points {
      shape ./shaders/wave.wgsl
      count 1000
      size 0.03
      color #ffffff
    }
  }
}
"#;

    let spec = compile_ok(src);
    let scenes = spec
        .get("scenes")
        .and_then(|v| match v {
            Value::Arr(a) => Some(a),
            _ => None,
        })
        .expect("scenes array");
    let scene = &scenes[0];

    // 4 beats at 120 bpm = 2.0 seconds
    let dur = scene
        .get("durationSec")
        .and_then(Value::as_num)
        .unwrap_or(0.0);
    assert!(
        (dur - 2.0).abs() < 0.05,
        "expected 4b at 120 bpm to be ~2.0s, got {dur}"
    );

    let layers = scene
        .get("layers")
        .and_then(|v| match v {
            Value::Arr(a) => Some(a),
            _ => None,
        })
        .expect("layers array");
    let stage = layers
        .iter()
        .find(|l| l.get("use").and_then(Value::as_str) == Some("scene-hdr"))
        .expect("scene-hdr layer");
    let props = stage.get("props").expect("stage props");
    let obj = &props
        .get("objets")
        .and_then(|v| match v {
            Value::Arr(a) => Some(a),
            _ => None,
        })
        .expect("objets array")[0];
    assert_eq!(
        obj.get("pose"),
        Some(&Value::Bool(false)),
        "default object {{ grounded false }}"
    );
    assert_eq!(obj.get("ancre").and_then(Value::as_str), Some("centre"));
    assert_eq!(obj.get("plan").and_then(Value::as_str), Some("xy"));
    assert!(matches!(obj.get("trous"), Some(Value::Arr(_))));
    assert!(matches!(obj.get("pivot"), Some(Value::Arr(_))));

    let swarm = &props
        .get("nuees")
        .and_then(|v| match v {
            Value::Arr(a) => Some(a),
            _ => None,
        })
        .expect("nuees array")[0];
    assert_eq!(swarm.get("forme").and_then(Value::as_str), Some("code"));
    assert_eq!(
        swarm.get("code").and_then(Value::as_str),
        Some("./shaders/wave.wgsl")
    );

    let bed = &spec
        .get("direction")
        .and_then(|d| d.get("soundbeds"))
        .and_then(|v| match v {
            Value::Arr(a) => Some(a),
            _ => None,
        })
        .expect("soundbeds array")[0];
    assert_eq!(bed.get("fadeIn").and_then(Value::as_num), Some(0.2));
    assert_eq!(bed.get("fadeOut").and_then(Value::as_num), Some(0.5));
    assert_eq!(bed.get("loop"), Some(&Value::Bool(false)));
}

#[test]
fn validator_does_not_flag_long_3d_scenes_or_distinct_3d_worlds() {
    let mut src = String::from("film \"v076-rich\"\nformat 16:9\nfps 30\n");
    for i in 0..6 {
        let loc = if i % 2 == 0 { "studio" } else { "city" };
        let time = if i % 3 == 0 { "night" } else { "day" };
        let bg = if i % 2 == 0 { "#0b0f19" } else { "#18181b" };
        src.push_str(&format!(
            "\nscene s{i} 8s {{\n  layer scene-hdr {{\n    location {loc}\n    time {time}\n    background {bg}\n  }}\n}}\n"
        ));
    }

    let spec = compile_ok(&src);
    let diags = validate(&spec).unwrap_or_default();
    let codes: Vec<&str> = diags.iter().map(|d| d.code).collect();
    assert!(
        !codes.contains(&"LONG_SCENE_MISSING_CUES"),
        "scene-hdr scenes should not trigger LONG_SCENE_MISSING_CUES, got {codes:?}"
    );
    assert!(
        !codes.contains(&"VISUAL_MONOTONY"),
        "distinct 3D scenes should not trigger VISUAL_MONOTONY, got {codes:?}"
    );
}

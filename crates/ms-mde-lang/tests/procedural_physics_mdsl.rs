//! MDSL compilation tests for optional `proof`, `procedural`, `physics`,
//! `materialBsdf`, and `hdrPost` blocks on `scene-3d`.

use ms_mde_lang::{compile_source, to_json, Value};

fn as_arr(v: &Value) -> Option<&[Value]> {
    match v {
        Value::Arr(items) => Some(items.as_slice()),
        _ => None,
    }
}

fn as_bool(v: &Value) -> Option<bool> {
    match v {
        Value::Bool(b) => Some(*b),
        _ => None,
    }
}

#[test]
fn scene3d_procedural_physics_and_proof_blocks_compile_to_engine_json() {
    let mdsl = r#"
mde 5
title "Procedural Physics Proof"

scene hero "Hero" 4s {
  narrationMode silent
  layer scene-3d {
    ground studio
    proof {
      seed 42
      maxTriangles 500000
      maxSamples 128
      maxFrames 300
      samples 16
    }
    procedural {
      kind sea
      seed 2026
      resolution 32
      scale 4.0
      amplitude 0.35
    }
    physics {
      cloth true
      strand false
      fluid false
      substeps 4
      seed 9001
    }
    materialBsdf {
      preset wet_basalt
      albedo [0.11, 0.12, 0.13]
      roughness 0.18
      metallic 0.0
      ior 1.52
      clearcoat 0.4
      wetness 0.75
    }
    hdrPost {
      ev100 1.2
      toneMapper aces
      bloomIntensity 0.15
      bloomScatter 0.6
    }
    object box {
      autoUv true
    }
  }
}
"#;
    let out = compile_source(mdsl, "film.mdsl", None);
    assert!(
        out.ok(),
        "{}",
        out.diags
            .iter()
            .map(|d| d.render(Some(mdsl)))
            .collect::<Vec<_>>()
            .join("\n")
    );

    let props = out
        .value
        .get("scenes")
        .and_then(as_arr)
        .and_then(|s| s.first())
        .and_then(|s| s.get("layers"))
        .and_then(as_arr)
        .and_then(|l| l.first())
        .and_then(|l| l.get("props"))
        .expect("scene-3d props");

    let proof = props.get("proof").expect("proof block");
    assert_eq!(proof.get("seed").and_then(Value::as_num), Some(42.0));
    assert_eq!(
        proof.get("max_triangles").and_then(Value::as_num),
        Some(500000.0)
    );
    assert_eq!(
        proof.get("max_samples").and_then(Value::as_num),
        Some(128.0)
    );
    assert_eq!(proof.get("max_frames").and_then(Value::as_num), Some(300.0));
    assert_eq!(proof.get("samples").and_then(Value::as_num), Some(16.0));

    let procedural = props.get("procedural").expect("procedural block");
    assert_eq!(procedural.get("kind").and_then(Value::as_str), Some("sea"));
    assert_eq!(procedural.get("seed").and_then(Value::as_num), Some(2026.0));
    assert_eq!(
        procedural.get("resolution").and_then(Value::as_num),
        Some(32.0)
    );

    let physics = props.get("physics").expect("physics block");
    assert_eq!(physics.get("cloth").and_then(as_bool), Some(true));
    assert_eq!(physics.get("strand").and_then(as_bool), Some(false));
    assert_eq!(physics.get("fluid").and_then(as_bool), Some(false));
    assert_eq!(physics.get("substeps").and_then(Value::as_num), Some(4.0));
    assert_eq!(physics.get("seed").and_then(Value::as_num), Some(9001.0));

    let bsdf = props.get("material_bsdf").expect("material_bsdf block");
    assert_eq!(
        bsdf.get("preset").and_then(Value::as_str),
        Some("wet_basalt")
    );
    assert_eq!(bsdf.get("ior").and_then(Value::as_num), Some(1.52));
    assert_eq!(bsdf.get("wetness").and_then(Value::as_num), Some(0.75));

    let hdr = props.get("hdr_post").expect("hdr_post block");
    assert_eq!(hdr.get("ev100").and_then(Value::as_num), Some(1.2));
    assert_eq!(hdr.get("tone_mapper").and_then(Value::as_str), Some("aces"));
    assert_eq!(
        hdr.get("bloom_intensity").and_then(Value::as_num),
        Some(0.15)
    );
    assert_eq!(hdr.get("bloom_scatter").and_then(Value::as_num), Some(0.6));

    let json = to_json(&out.value, false);
    assert!(
        json.contains("\"material_bsdf\""),
        "unexpected json: {json}"
    );
    assert!(json.contains("\"hdr_post\""), "unexpected json: {json}");
    assert!(
        json.contains("\"max_triangles\""),
        "unexpected json: {json}"
    );
    assert!(json.contains("\"tone_mapper\""), "unexpected json: {json}");
}

#[test]
fn simple_2d_film_without_new_blocks_still_compiles() {
    let mdsl = r#"
mde 5
title "Simple 2D Film"

scene intro "Intro" 3s {
  narrationMode silent
  layer text {
    content "Hello Motion Studio"
    x 640
    y 360
    size 48
  }
}
"#;
    let out = compile_source(mdsl, "film.mdsl", None);
    assert!(
        out.ok(),
        "{}",
        out.diags
            .iter()
            .map(|d| d.render(Some(mdsl)))
            .collect::<Vec<_>>()
            .join("\n")
    );
    let scene = out
        .value
        .get("scenes")
        .and_then(as_arr)
        .and_then(|s| s.first())
        .expect("intro scene");
    assert_eq!(scene.get("id").and_then(Value::as_str), Some("intro"));
    let layer = scene
        .get("layers")
        .and_then(as_arr)
        .and_then(|l| l.first())
        .expect("text layer");
    assert_eq!(layer.get("use").and_then(Value::as_str), Some("text"));
    assert!(layer.get("proof").is_none());
    assert!(layer.get("procedural").is_none());
    assert!(layer.get("physics").is_none());
    assert!(layer.get("material_bsdf").is_none());
    assert!(layer.get("hdr_post").is_none());
}

//! Tests for Motion Studio 0.7.7: a setting of `direction` that no engine reads is refused at its line.

fn film(direction: &str) -> String {
    format!("mde 5\ntitle \"Direction\"\ndirection {{\n    {direction}\n}}\nscene s1 \"Intro\" 3s {{\n    narrationMode silent\n}}\n")
}

#[test]
fn an_unknown_direction_setting_is_refused_at_its_line_with_the_nearest_one() {
    let out = ms_mde_lang::compile_source(&film("images 30"), "film.mdsl", None);
    let errs: Vec<_> = out.diags.iter().filter(|d| d.is_error()).collect();
    assert_eq!(errs.len(), 1, "{errs:?}");
    assert_eq!(errs[0].code, "unknown-setting");
    assert_eq!(errs[0].line, 4);
    let out = ms_mde_lang::compile_source(&film("fsp 30"), "film.mdsl", None);
    let e = out
        .diags
        .iter()
        .find(|d| d.is_error())
        .expect("fsp refused");
    assert!(e.aide.as_deref().unwrap_or("").contains("fps"), "{e:?}");
}

#[test]
fn every_documented_direction_setting_still_compiles() {
    for ok in [
        "format 16:9",
        "theme dark-luxe",
        "fps 30",
        "bpm 128",
        "loudness -14",
        "genre product",
        "syncMode fixed",
        "voiceSource silent",
        "captions false",
        "sfx false",
        "hideFooter true",
        "soundtrack ./voix/musique.wav",
        "music { path ./medias/fond.mp3, volume 0.11 }",
        "defaultTransition { type dissolve, duration 0.4 }",
    ] {
        let out = ms_mde_lang::compile_source(&film(ok), "film.mdsl", None);
        let errs: Vec<_> = out.diags.iter().filter(|d| d.is_error()).collect();
        assert!(errs.is_empty(), "{ok}: {errs:?}");
    }
}

#[test]
fn all_077_2d_and_3d_primitives_compile_to_exact_engine_keys() {
    use ms_mde_lang::Value;

    let src = r##"
mde 5
title "0.7.7 Primitives"

scene hero "All Primitives" 5s {
  narrationMode silent
  layer scene-hdr {
    location studio
    maskBehind 4.5
    shutterAngle 180
    view {
      position 0 1.6 6
      lookAt 0 1 0
      shutterAngle 90
    }
    object sphere {
      material {
        name glass
        ior 1.52
      }
      ior 1.48
    }
  }
  layer group {
    x 100
    y 80
    scale 1.2
    rotate 5
    opacity 0.9
    staggerSec 0.08
    anim {
      x { from -40, to 0, start_sec 0, duration_sec 0.6, easing "ease-out" }
      opacity { from 0, to 1, start_sec 0, duration_sec 0.4, easing "linear" }
    }
    children [
      { kind "text", content "Nested", x 0, y 0, split "word", stagger_sec 0.05 }
    ]
  }
  layer text {
    content "Hello Motion"
    x 200
    y 240
    size 64
    color "#ffffff"
    split "char"
    staggerSec 0.04
    anim {
      y { from 30, to 0, start_sec 0, duration_sec 0.5, easing "spring" }
    }
  }
  layer shape {
    shape "path"
    x 40
    y 40
    width 320
    height 120
    cornerRadius 18
    d "M 0 0 L 120 0 L 120 60 Z"
    fill "#3b82f6"
    anim {
      scale { from 0.8, to 1, start_sec 0.1, duration_sec 0.4, easing "ease-in-out" }
    }
  }
  layer image {
    src "./assets/logo.png"
    anim {
      opacity { from 0, to 1, start_sec 0.2, duration_sec 0.5, easing "linear" }
    }
  }
}
"##;

    let out = ms_mde_lang::compile_source(src, "film.mdsl", None);
    let errs: Vec<_> = out.diags.iter().filter(|d| d.is_error()).collect();
    assert!(errs.is_empty(), "expected no errors, got: {errs:?}");

    let scenes = match out.value.get("scenes") {
        Some(Value::Arr(a)) => a,
        other => panic!("expected scenes array, got {other:?}"),
    };
    let layers = match scenes[0].get("layers") {
        Some(Value::Arr(a)) => a,
        other => panic!("expected layers array, got {other:?}"),
    };

    // scene-hdr 3D keys
    let hdr_props = layers[0].get("props").expect("scene-hdr props");
    assert_eq!(
        hdr_props.get("mask_behind").and_then(Value::as_num),
        Some(4.5)
    );
    assert_eq!(
        hdr_props.get("shutter_angle").and_then(Value::as_num),
        Some(180.0)
    );
    let view = hdr_props.get("vue").expect("scene-hdr vue");
    assert_eq!(
        view.get("shutter_angle").and_then(Value::as_num),
        Some(90.0)
    );
    let obj = match hdr_props.get("objets") {
        Some(Value::Arr(a)) => &a[0],
        other => panic!("expected objets array, got {other:?}"),
    };
    assert_eq!(obj.get("ior").and_then(Value::as_num), Some(1.48));
    assert_eq!(
        obj.get("matiere")
            .and_then(|m| m.get("ior"))
            .and_then(Value::as_num),
        Some(1.52)
    );

    // group layer keys
    assert_eq!(layers[1].get("use").and_then(Value::as_str), Some("group"));
    let group_props = layers[1].get("props").expect("group props");
    assert_eq!(
        group_props.get("stagger_sec").and_then(Value::as_num),
        Some(0.08)
    );
    assert!(group_props.get("anim").is_some(), "group anim missing");
    assert!(
        matches!(group_props.get("children"), Some(Value::Arr(c)) if c.len() == 1),
        "group children missing"
    );

    // text layer keys
    let text_props = layers[2].get("props").expect("text props");
    assert_eq!(
        text_props.get("split").and_then(Value::as_str),
        Some("char")
    );
    assert_eq!(
        text_props.get("stagger_sec").and_then(Value::as_num),
        Some(0.04)
    );
    assert!(text_props.get("anim").is_some(), "text anim missing");

    // shape layer keys
    let shape_props = layers[3].get("props").expect("shape props");
    assert_eq!(
        shape_props.get("corner_radius").and_then(Value::as_num),
        Some(18.0)
    );
    assert_eq!(
        shape_props.get("d").and_then(Value::as_str),
        Some("M 0 0 L 120 0 L 120 60 Z")
    );
    assert!(shape_props.get("anim").is_some(), "shape anim missing");

    // image layer keys
    let image_props = layers[4].get("props").expect("image props");
    assert!(image_props.get("anim").is_some(), "image anim missing");
}

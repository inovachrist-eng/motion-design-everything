//! Tests verifying 0.7.8 aqui-studio features compile cleanly from MDSL.

use ms_mde_lang::compile_text;
use std::path::Path;

#[test]
fn mdsl_compiles_style_preset_text_overlay_and_scene_layout() {
    let src = r##"
mde 5
title "Aqui Wiring"
direction {
  genre tutorial
  stylePreset editorial
}

scene intro 4s {
  title "Intro"
  voiceover "Bonjour à tous"
  stylePreset karaoke
  cutFlash {
    accentColor "#f8700e"
    startSec 0s
    durationSec 0.3s
  }
  layer text-overlay {
    kind "keyword_card"
    text "Hello"
    subtitle "World"
    from 0.5s
    to 2s
  }
  layer scene-layout {
    format "vertical"
    mode "bulle"
  }
  cue 1s pop
}
"##;
    let out = compile_text(src, Path::new("film.mdsl"));
    assert!(out.ok(), "expected compile ok, got diags: {:?}", out.diags);
    let preset = out
        .value
        .get("direction")
        .and_then(|d| d.get("stylePreset"))
        .and_then(|v| v.as_str());
    assert_eq!(preset, Some("editorial"));
}

#[test]
fn mdsl_rejects_unknown_style_preset() {
    let src = r##"
mde 5
title "Bad Preset"
direction {
  stylePreset inconnu
}
scene intro 2s {
  title "Intro"
  voiceover "Test"
}
"##;
    let out = compile_text(src, Path::new("film.mdsl"));
    assert!(
        !out.ok(),
        "expected unknown stylePreset to fail compilation"
    );
    assert!(
        out.diags.iter().any(|d| d.code == "unknown-value"),
        "expected unknown-value diagnostic, got {:?}",
        out.diags
    );
}

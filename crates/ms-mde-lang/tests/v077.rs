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

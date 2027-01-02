//! v0.7.6 audit tests for dark-mode Background Layering and normalized 4/8px spacing tokens.

use eframe::egui::Color32;
use ms_style::style::{espace, CLAIR, SOMBRE};

fn relative_luminance(c: Color32) -> f32 {
    fn ch(v: u8) -> f32 {
        let s = v as f32 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
}

#[test]
fn dark_mode_background_layering_is_strictly_monotonic() {
    let page = relative_luminance(SOMBRE.page);
    let panneau = relative_luminance(SOMBRE.panneau);
    let surface = relative_luminance(SOMBRE.surface);
    let creux = relative_luminance(SOMBRE.creux);
    let eleve = relative_luminance(SOMBRE.eleve);
    let survol = relative_luminance(SOMBRE.survol);

    assert!(
        page < panneau,
        "SOMBRE.panneau ({panneau:.4}) must be lighter than SOMBRE.page ({page:.4})"
    );
    assert!(
        panneau < surface,
        "SOMBRE.surface ({surface:.4}) must be lighter than SOMBRE.panneau ({panneau:.4})"
    );
    assert!(
        surface < creux,
        "SOMBRE.creux ({creux:.4}) must be lighter than SOMBRE.surface ({surface:.4})"
    );
    assert!(
        creux < eleve,
        "SOMBRE.eleve ({eleve:.4}) must be lighter than SOMBRE.creux ({creux:.4})"
    );
    assert!(
        eleve < survol,
        "SOMBRE.survol ({survol:.4}) must be lighter than SOMBRE.eleve ({eleve:.4})"
    );
}

#[test]
fn dark_mode_border_and_text_tokens_keep_contrast() {
    let filet = relative_luminance(SOMBRE.filet);
    let filet_fort = relative_luminance(SOMBRE.filet_fort);
    assert!(filet_fort > filet, "filet_fort must stand out above filet");

    let encre = relative_luminance(SOMBRE.encre);
    let doux = relative_luminance(SOMBRE.doux);
    let discret = relative_luminance(SOMBRE.discret);
    assert!(encre > doux && doux > discret);
    assert!(relative_luminance(CLAIR.encre) < relative_luminance(CLAIR.doux));
}

#[test]
fn spacing_tokens_follow_4px_grid_and_order() {
    for (name, val) in [
        ("U4", espace::U4),
        ("U8", espace::U8),
        ("U12", espace::U12),
        ("U16", espace::U16),
        ("U20", espace::U20),
        ("U24", espace::U24),
    ] {
        assert_eq!(
            val % 4.0,
            0.0,
            "spacing token {name}={val} must be a multiple of 4px"
        );
    }

    for (a, b) in [
        (espace::U4, espace::U8),
        (espace::U8, espace::U12),
        (espace::U12, espace::U16),
        (espace::U16, espace::U20),
        (espace::U20, espace::U24),
        (espace::RAYON_SM, espace::RAYON_MD),
        (espace::RAYON_MD, espace::RAYON_LG),
    ] {
        assert!(a < b, "expected {a} < {b}");
    }

    assert_eq!(espace::MENU_PAD, 8);
    assert_eq!(espace::MENU_GAP, 4.0);
    assert_eq!(espace::POPUP_GAP, 8.0);
}

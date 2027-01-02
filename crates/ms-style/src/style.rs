//! The look of Motion Studio: its colours, letters and icons.

use crate::mouvement::eveil;
pub use crate::presets::{
    builtin_video_styles, find_video_style, sanitize_video_style, CutTransition, MomentKind,
    StyleColors, StyleImageGrade, StyleSounds, TextMode, VideoStylePreset,
};
use eframe::egui::{
    self,
    epaint::text::{LayoutJob, TextFormat, VariationCoords},
    vec2, Color32, FontData, FontDefinitions, FontFamily, FontId, Painter, Pos2, Rect, Response,
    Role, Sense, Ui, WidgetInfo,
};
pub use ms_core::langue::{anglais, l, parle_anglais};

#[derive(Clone, Copy)]
pub struct Teintes {
    pub page: Color32,
    pub panneau: Color32,
    pub surface: Color32,
    pub eleve: Color32,
    pub creux: Color32,
    pub survol: Color32,
    pub filet: Color32,
    pub filet_fort: Color32,
    pub encre: Color32,
    pub doux: Color32,
    pub discret: Color32,
    /// What is happening now, or chosen now. Nothing else is blue.
    pub vif: Color32,
    pub avert: Color32,
    pub mal: Color32,
    pub bien: Color32,
}
pub mod espace {
    pub const U4: f32 = 4.0;
    pub const U8: f32 = 8.0;
    pub const U12: f32 = 12.0;
    pub const U16: f32 = 16.0;
    pub const U20: f32 = 20.0;
    pub const U24: f32 = 24.0;
    pub const MENU_PAD: i8 = 8;
    pub const MENU_GAP: f32 = 4.0;
    pub const MENU_ROW: f32 = 34.0;
    pub const POPUP_GAP: f32 = 8.0;
    pub const RAYON_SM: f32 = 6.0;
    pub const RAYON_MD: f32 = 10.0;
    pub const RAYON_LG: f32 = 14.0;
}
const fn c(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}
pub const SOMBRE: Teintes = Teintes {
    page: c(20, 20, 22),
    panneau: c(30, 30, 34),
    surface: c(37, 37, 43),
    eleve: c(44, 44, 52),
    creux: c(40, 40, 47),
    survol: c(50, 50, 59),
    filet: c(46, 46, 52),
    filet_fort: c(62, 62, 72),
    encre: c(244, 244, 245),
    doux: c(165, 165, 174),
    discret: c(113, 113, 122),
    vif: c(122, 167, 255),
    avert: c(245, 185, 82),
    mal: c(255, 154, 143),
    bien: c(134, 214, 160),
};
pub const CLAIR: Teintes = Teintes {
    page: c(245, 245, 246),
    panneau: c(250, 250, 251),
    surface: c(255, 255, 255),
    eleve: c(255, 255, 255),
    creux: c(236, 236, 239),
    survol: c(230, 230, 235),
    filet: c(222, 222, 226),
    filet_fort: c(200, 200, 208),
    encre: c(14, 14, 17),
    doux: c(82, 82, 91),
    discret: c(130, 130, 140),
    vif: c(37, 99, 235),
    avert: c(180, 112, 14),
    mal: c(180, 35, 24),
    bien: c(22, 110, 60),
};

pub mod icone {
    pub const ACCUEIL: &str = "\u{e0f5}";
    pub const CREATION: &str = "\u{e29b}";
    pub const IA: &str = "\u{e116}";
    pub const MODELES: &str = "\u{e0a9}";
    pub const LIRE: &str = "\u{e13c}";
    pub const PAUSE: &str = "\u{e12e}";
    pub const CODE: &str = "\u{e206}";
    pub const REGLER: &str = "\u{e29a}";
    pub const SOLEIL: &str = "\u{e178}";
    pub const LUNE: &str = "\u{e11e}";
    pub const ANNULER: &str = "\u{e2a1}";
    pub const ALERTE: &str = "\u{e193}";
    pub const PLUS_PRES: &str = "\u{e1b6}";
    pub const PLUS_LOIN: &str = "\u{e1b7}";
    pub const AVANT: &str = "\u{e15f}";
    pub const APRES: &str = "\u{e160}";
    pub const ENVOYER: &str = "\u{e04a}";
    pub const ARRETER: &str = "\u{e167}";
    pub const EQUIPE: &str = "\u{e1a4}";
    pub const MONTAGE: &str = "\u{e14e}";
    pub const FERMER: &str = "\u{e1b2}";
    pub const FAIT: &str = "\u{e06c}";
    pub const BAS: &str = "\u{e06d}";
    pub const PAPIER: &str = "\u{e0cc}";
    pub const ECRIRE: &str = "\u{e31f}";
    pub const CHERCHER: &str = "\u{e151}";
    pub const TERMINAL: &str = "\u{e181}";
    pub const OUTIL: &str = "\u{e1b1}";
    pub const PENSEE: &str = "\u{e3c6}";
    pub const CLE: &str = "\u{e4a3}";
    pub const DEHORS: &str = "\u{e0b9}";
    pub const PLUS: &str = "\u{e13d}";
    pub const RETIRER: &str = "\u{e18e}";
    pub const DOUBLER: &str = "\u{e09e}";
    pub const VERS_AVANT: &str = "\u{e048}";
    pub const VERS_APRES: &str = "\u{e049}";
    pub const MOINS: &str = "\u{e11c}";
    pub const ATELIER: &str = "\u{e4fa}";
    pub const REGLAGES: &str = "\u{e154}";
    pub const COMPOSANT: &str = "\u{e2ad}";
    pub const STYLE: &str = "\u{e1dd}";
    pub const VIDEO: &str = "\u{e1a5}";
    pub const SON: &str = "\u{e55a}";
    pub const IMAGE: &str = "\u{e0f6}";
    pub const LECON: &str = "\u{e1c2}";
    pub const SKILL: &str = "\u{e05f}";
    pub const MODELE: &str = "\u{e207}";
    pub const COMMENTER: &str = "\u{e40c}";
    pub const DOSSIER: &str = "\u{e247}";
    pub const APPORTER: &str = "\u{e19e}";
    // Drawn by scripts/icones-svg.mjs.
    pub const PASSE: &str = "\u{f100}";
    pub const MICRO: &str = "\u{f101}";
    pub const JOINDRE: &str = "\u{f102}";
    pub const GRAND: &str = "\u{f103}";
    pub const PETIT: &str = "\u{f104}";
    pub const REFAIRE: &str = "\u{f105}";
    pub const EFFORT: &str = "\u{f106}";
    pub const INSPIRATION: &str = "\u{f107}";
    pub const EXPORTER: &str = "\u{f108}";
    pub const LIEN: &str = "\u{f109}";
    pub const COPIER: &str = "\u{f10a}";
    pub const VOLUME: &str = "\u{f10b}";
    pub const MUET: &str = "\u{f10c}";
    pub const ONDE: &str = "\u{f10d}";
    pub const MISE: &str = "\u{f10e}";
    pub const RESEAU: &str = "\u{f10f}";
    pub const GAUCHE: &str = "\u{f110}";
    pub const DROITE: &str = "\u{f111}";
    pub const SORTIR: &str = "\u{f112}";
    pub const PRISE: &str = "\u{f113}";
    pub const REGARDER: &str = "\u{f114}";
    pub const CLAVIER: &str = "\u{f115}";
    pub const PELLICULE: &str = "\u{f116}";
    pub const REPRENDRE: &str = "\u{f117}";
    pub const SERVEUR: &str = "\u{f118}";
}

/// One family for all words. It can be narrowed, so a name fits in a short scene, and its figures are all as wide,
/// so the time does not tremble while it plays.
const TEXTE: &str = "instrument";
const CODE: &str = "mono";
const ICONES: &str = "icones";

pub fn prepare(ctx: &egui::Context) {
    let mut f = FontDefinitions::empty();
    for (nom, b) in [
        (TEXTE, &include_bytes!("../polices/instrument.ttf")[..]),
        (CODE, &include_bytes!("../polices/mono.ttf")[..]),
        (ICONES, &include_bytes!("../polices/icones.ttf")[..]),
    ] {
        f.font_data
            .insert(nom.into(), FontData::from_static(b).into());
        f.families
            .insert(FontFamily::Name(nom.into()), vec![nom.into(), TEXTE.into()]);
    }
    f.families
        .insert(FontFamily::Proportional, vec![TEXTE.into()]);
    f.families
        .insert(FontFamily::Monospace, vec![CODE.into(), TEXTE.into()]);
    // A film can be named in any language: the letters of the system fill what is missing.
    if let Some(b) = std::env::var_os("WINDIR")
        .and_then(|w| std::fs::read(std::path::Path::new(&w).join("Fonts/segoeui.ttf")).ok())
    {
        f.font_data
            .insert("systeme".into(), FontData::from_owned(b).into());
        for v in f.families.values_mut() {
            v.push("systeme".into());
        }
    }
    ctx.set_fonts(f);
}

pub fn habille(ctx: &egui::Context, t: &Teintes, sombre: bool) {
    ctx.set_theme(if sombre {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
    let sans = crate::mouvement::est_calme(ctx);
    ctx.all_styles_mut(|s| {
        let v = &mut s.visuals;
        v.window_fill = t.eleve;
        v.panel_fill = t.panneau;
        v.faint_bg_color = t.surface;
        v.extreme_bg_color = t.creux;
        v.override_text_color = Some(t.encre);
        v.selection.bg_fill = t.vif.gamma_multiply(0.35);
        v.text_cursor.stroke.color = t.vif;
        s.spacing.item_spacing = vec2(espace::U8, espace::U8);
        s.animation_time = if sans { 0.0 } else { 0.18 };
        s.spacing.scroll = egui::style::ScrollStyle::thin();
    });
}

fn format(famille: &'static str, taille: f32, gras: f32, teinte: Color32) -> TextFormat {
    TextFormat {
        font_id: FontId::new(taille, FontFamily::Name(famille.into())),
        color: teinte,
        coords: VariationCoords::new([(b"wght", gras)]),
        ..Default::default()
    }
}
pub fn texte(s: impl Into<String>, taille: f32, gras: f32, teinte: Color32) -> LayoutJob {
    LayoutJob::single_section(s.into(), format(TEXTE, taille, gras, teinte))
}
/// Sentences: their lines need more air than a name.
pub fn phrase(s: impl Into<String>, taille: f32, teinte: Color32) -> LayoutJob {
    let mut f = format(TEXTE, taille, 430.0, teinte);
    f.line_height = Some((taille * 1.5).round());
    LayoutJob::single_section(s.into(), f)
}
pub fn titre(s: impl Into<String>, taille: f32, teinte: Color32) -> LayoutJob {
    let mut f = format(TEXTE, taille, 640.0, teinte);
    f.extra_letter_spacing = -0.012 * taille;
    LayoutJob::single_section(s.into(), f)
}
pub fn chiffres(s: impl Into<String>, taille: f32, teinte: Color32) -> LayoutJob {
    LayoutJob::single_section(s.into(), format(TEXTE, taille, 520.0, teinte))
}
/// A name in a place of `large` points: it narrows before it is cut.
pub fn etiquette(
    p: &Painter,
    s: &str,
    taille: f32,
    gras: f32,
    teinte: Color32,
    large: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut g = p.layout_job(texte(s, taille, gras, teinte));
    if g.size().x > large {
        let serre = (100.0 * large / g.size().x).max(75.0).floor();
        let mut f = format(TEXTE, taille, gras, teinte);
        f.coords = VariationCoords::new([(b"wght", gras), (b"wdth", serre)]);
        let mut job = LayoutJob::single_section(s.into(), f);
        job.wrap = egui::text::TextWrapping::truncate_at_width(large.max(1.0));
        g = p.layout_job(job);
    }
    g
}

/// Plain machine words, as a program wrote them.
pub fn machine(s: impl Into<String>, taille: f32, teinte: Color32) -> LayoutJob {
    let mut f = format(CODE, taille, 400.0, teinte);
    f.line_height = Some((taille * 1.55).round());
    LayoutJob::single_section(s.into(), f)
}
/// Words that light passes over: something is being done.
pub fn miroite(s: &str, taille: f32, temps: f64, t: &Teintes) -> LayoutJob {
    let n = s.chars().count() as f32;
    let tete = (temps as f32 * 0.55).fract() * (n + 24.0) - 12.0;
    let mut job = LayoutJob::default();
    for (i, c) in s.chars().enumerate() {
        let pres = (1.0 - ((i as f32 - tete) / 7.0).abs()).max(0.0);
        job.append(
            c.encode_utf8(&mut [0; 4]),
            0.0,
            format(TEXTE, taille, 560.0, t.doux.lerp_to_gamma(t.encre, pres)),
        );
    }
    job
}

/// `[name](place)` read as a person would: the name of a file, or the name and the address of a page.
fn sans_liens(s: &str) -> String {
    let (mut dit, mut reste) = (String::new(), s);
    while let Some((avant, apres)) = reste.split_once('[') {
        let lien = apres
            .split_once("](")
            .and_then(|(nom, a)| a.split_once(')').map(|(ou, suite)| (nom, ou, suite)))
            .filter(|(nom, _, _)| !nom.is_empty() && !nom.contains(['[', ']']));
        dit += avant;
        let Some((nom, ou, suite)) = lien else {
            dit.push('[');
            reste = apres;
            continue;
        };
        dit += nom;
        if ou.starts_with("http") && ou != nom {
            dit += &format!(" ({ou})");
        }
        reste = suite;
    }
    dit + reste
}

/// An answer: `**bold**` and `` `code` `` are drawn, not shown.
pub fn riche(s: &str, taille: f32, t: &Teintes) -> LayoutJob {
    let mut job = LayoutJob::default();
    let (mut gras, mut machine) = (false, false);
    for (i, part) in sans_liens(s).split('`').enumerate() {
        if i > 0 {
            machine = !machine;
        }
        if machine {
            let mut f = format(CODE, taille - 1.0, 450.0, t.encre);
            f.background = t.creux;
            f.line_height = Some((taille * 1.55).round());
            job.append(part, 0.0, f);
            continue;
        }
        for (k, mots) in part.split("**").enumerate() {
            if k > 0 {
                gras = !gras;
            }
            let mut f = format(TEXTE, taille, if gras { 680.0 } else { 430.0 }, t.encre);
            f.line_height = Some((taille * 1.55).round());
            job.append(mots, 0.0, f);
        }
    }
    job
}

/// The code of a film, coloured by what each word is.
pub fn code(s: &str, t: &Teintes, large: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = large;
    let (b, mut i) = (s.as_bytes(), 0);
    while i < b.len() {
        let debut = i;
        let (gras, teinte) = if b[i] == b'"' {
            i += 1;
            while i < b.len() && b[i] != b'"' {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i = (i + 1).min(b.len());
            while !s.is_char_boundary(i) {
                i += 1;
            }
            // A name is followed by its value.
            if s[i..].trim_start().starts_with(':') {
                (600.0, t.encre)
            } else {
                (400.0, t.doux)
            }
        } else if b[i].is_ascii_alphanumeric() || b[i] == b'-' {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b"-+.".contains(&b[i])) {
                i += 1;
            }
            (400.0, t.encre)
        } else {
            while i < b.len() && b[i] != b'"' && b[i] != b'-' && !b[i].is_ascii_alphanumeric() {
                i += 1;
            }
            (400.0, t.doux)
        };
        let mut f = format(CODE, 12.5, gras, teinte);
        f.line_height = Some(20.0);
        job.append(&s[debut..i], 0.0, f);
    }
    job
}

/// Writes at a place: the left of the text, and its middle height.
pub fn ecris(p: &Painter, a: Pos2, job: LayoutJob) -> Rect {
    let g = p.layout_job(job);
    let r = Rect::from_min_size(egui::pos2(a.x, a.y - g.size().y / 2.0), g.size());
    p.galley(r.min, g, Color32::PLACEHOLDER);
    r
}
pub fn ecris_au_centre(p: &Painter, a: Pos2, job: LayoutJob) {
    let g = p.layout_job(job);
    p.galley(a - g.size() / 2.0, g, Color32::PLACEHOLDER);
}
/// A drawing larger or smaller than itself, still sharp: its shape is scaled, not a new letter made.
pub fn dessin_a(p: &Painter, centre: Pos2, quoi: &str, taille: f32, echelle: f32, teinte: Color32) {
    let g = p.layout_job(LayoutJob::single_section(
        quoi.into(),
        format(ICONES, taille, 400.0, teinte),
    ));
    let mut forme = egui::Shape::galley(centre - g.size() / 2.0, g, teinte);
    forme.transform(egui::emath::TSTransform::new(
        centre.to_vec2() * (1.0 - echelle),
        echelle,
    ));
    p.add(forme);
}
pub fn dessin(p: &Painter, centre: Pos2, quoi: &str, taille: f32, teinte: Color32) {
    ecris_au_centre(
        p,
        centre,
        LayoutJob::single_section(quoi.into(), format(ICONES, taille, 400.0, teinte)),
    );
}

/// Something to press: says its name to a screen reader, and shows where the keyboard is.
pub fn touche(ui: &Ui, rep: &Response, nom: &str, choisi: bool, t: &Teintes) {
    rep.widget_info(|| {
        if choisi {
            WidgetInfo::selected(Role::Button, ui.is_enabled(), true, nom)
        } else {
            WidgetInfo::labeled(Role::Button, ui.is_enabled(), nom)
        }
    });
    if rep.hovered() && ui.is_enabled() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if rep.has_focus() {
        ui.painter().rect_stroke(
            rep.rect.expand(1.0),
            7.0,
            (2.0, t.vif),
            egui::StrokeKind::Outside,
        );
    }
}

/// On or off. The knob slides, and the word for a screen reader is the name of what it switches.
pub fn interrupteur(ui: &mut Ui, nom: &str, oui: bool, t: &Teintes) -> Response {
    let (r, rep) = ui.allocate_exact_size(vec2(44.0, 36.0), Sense::click());
    let la = eveil(ui.ctx(), rep.id.with("la"), oui);
    let vu = eveil(ui.ctx(), rep.id.with("vu"), rep.hovered());
    let b = egui::Rect::from_center_size(r.center(), vec2(38.0, 22.0));
    let fond = t.creux.lerp_to_gamma(t.filet, 0.6 + 0.4 * vu);
    ui.painter()
        .rect_filled(b, 11.0, fond.lerp_to_gamma(t.encre, la));
    let x = b.left() + 11.0 + la * 16.0;
    ui.painter().circle_filled(
        egui::pos2(x, b.center().y),
        7.5 + 0.7 * vu,
        t.doux.lerp_to_gamma(t.page, la),
    );
    touche(ui, &rep, nom, false, t);
    rep.widget_info(|| WidgetInfo::selected(Role::Switch, ui.is_enabled(), oui, nom));
    rep
}

/// A button that is one drawing. Its name shows when the pointer waits on it.
pub fn bouton_icone(ui: &mut Ui, quoi: &str, nom: &str, choisi: bool, t: &Teintes) -> Response {
    let (r, rep) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::click());
    let actif = ui.is_enabled();
    let ctx = ui.ctx().clone();
    let vu = eveil(
        &ctx,
        rep.id.with("vu"),
        actif && (rep.hovered() || rep.has_focus()),
    );
    let tenu = eveil(&ctx, rep.id.with("tenu"), rep.is_pointer_button_down_on());
    let la = eveil(&ctx, rep.id.with("la"), choisi).max(vu);
    // The ground opens from the drawing; the button itself never moves under the pointer.
    ui.painter()
        .rect_filled(r.shrink((1.0 - la) * 5.0), 7.0, t.creux.gamma_multiply(la));
    let teinte = if actif {
        t.doux.lerp_to_gamma(t.encre, la)
    } else {
        t.doux.gamma_multiply(0.45)
    };
    dessin_a(
        ui.painter(),
        r.center(),
        quoi,
        18.0,
        1.0 + 0.1 * vu - 0.16 * tenu,
        teinte,
    );
    touche(ui, &rep, nom, choisi, t);
    rep.on_hover_text(nom)
}

/// A button that says what it does. `fort`: the one thing to do here.
pub fn bouton(ui: &mut Ui, nom: &str, fort: bool, t: &Teintes) -> Response {
    let actif = ui.is_enabled();
    let encre = if !actif {
        t.doux.gamma_multiply(0.6)
    } else if fort {
        t.page
    } else {
        t.encre
    };
    let g = ui.painter().layout_job(texte(nom, 13.5, 600.0, encre));
    let (r, rep) = ui.allocate_exact_size(vec2(g.size().x + 28.0, 36.0), Sense::click());
    let vu = eveil(ui.ctx(), rep.id.with("vu"), actif && rep.hovered());
    let tenu = eveil(
        ui.ctx(),
        rep.id.with("tenu"),
        rep.is_pointer_button_down_on(),
    );
    let fond = if fort && actif {
        t.encre.lerp_to_gamma(t.doux, vu * 0.35)
    } else {
        t.creux.lerp_to_gamma(t.filet, vu)
    };
    ui.painter().rect_filled(r.shrink(tenu * 1.5), 7.0, fond);
    ui.painter().galley(r.center() - g.size() / 2.0, g, encre);
    touche(ui, &rep, nom, false, t);
    rep
}

/// A small choice: a drawing and a word on a ground that comes with the pointer. `choisi`: its ground stays.
pub fn puce(ui: &mut Ui, quoi: &str, nom: &str, choisi: bool, t: &Teintes) -> Response {
    let g = ui.painter().layout_job(texte(nom, 13.0, 560.0, t.encre));
    let (r, rep) = ui.allocate_exact_size(
        vec2(g.size().x + if quoi.is_empty() { 22.0 } else { 42.0 }, 32.0),
        Sense::click(),
    );
    let vu = eveil(ui.ctx(), rep.id.with("vu"), rep.hovered());
    let la = eveil(ui.ctx(), rep.id.with("la"), choisi);
    let tenu = eveil(
        ui.ctx(),
        rep.id.with("tenu"),
        rep.is_pointer_button_down_on(),
    );
    ui.painter().rect_filled(
        r.shrink(tenu * 1.2),
        16.0,
        t.creux.gamma_multiply(la.max(vu * 0.8)),
    );
    let encre = t.doux.lerp_to_gamma(t.encre, la.max(vu));
    let gauche = if quoi.is_empty() {
        r.left() + 11.0
    } else {
        dessin_a(
            ui.painter(),
            egui::pos2(r.left() + 18.0, r.center().y),
            quoi,
            15.0,
            1.0 + 0.1 * vu,
            encre,
        );
        r.left() + 31.0
    };
    ui.painter().galley_with_override_text_color(
        egui::pos2(gauche, r.center().y - g.size().y / 2.0),
        g,
        encre,
    );
    touche(ui, &rep, nom, choisi, t);
    rep
}

/// A key or a chord, drawn as a small cap: `Ctrl K`. Gives back the place it took.
pub fn raccourci(p: &Painter, droite: Pos2, mots: &str, t: &Teintes) -> Rect {
    let g = p.layout_job(texte(mots, 11.0, 520.0, t.doux));
    let r = Rect::from_min_size(
        egui::pos2(droite.x - g.size().x - 12.0, droite.y - 10.0),
        vec2(g.size().x + 12.0, 20.0),
    );
    p.rect_filled(r, 5.0, t.creux);
    p.rect_stroke(r, 5.0, (1.0, t.filet), egui::StrokeKind::Inside);
    p.galley(r.center() - g.size() / 2.0, g, t.doux);
    r
}

/// The name of a group of rows, small and quiet, as in the side bar of an editor.
pub fn section(ui: &mut Ui, nom: &str, t: &Teintes) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
    ecris(
        ui.painter(),
        egui::pos2(r.left() + 10.0, r.bottom() - 9.0),
        texte(nom, 11.5, 620.0, t.doux),
    );
}

/// One line of a side bar: a drawing, a word, and on the right a key when the pointer is on it.
/// Narrow (`large` under 60), only the drawing stays and the word shows on hover.
pub fn rangee(
    ui: &mut Ui,
    quoi: &str,
    nom: &str,
    raccourci_mots: &str,
    choisi: bool,
    t: &Teintes,
) -> Response {
    let large = ui.available_width();
    let (r, rep) = ui.allocate_exact_size(vec2(large, 34.0), Sense::click());
    let actif = ui.is_enabled();
    let ctx = ui.ctx().clone();
    let vu = eveil(
        &ctx,
        rep.id.with("vu"),
        actif && (rep.hovered() || rep.has_focus()),
    );
    let la = eveil(&ctx, rep.id.with("la"), choisi);
    ui.painter()
        .rect_filled(r, 8.0, t.creux.gamma_multiply(la.max(vu * 0.7)));
    if la > 0.01 {
        // A short mark on the left says where you are, as in every editor.
        let trait_ = Rect::from_min_size(
            egui::pos2(r.left(), r.center().y - 8.0 * la),
            vec2(3.0, 16.0 * la),
        );
        ui.painter().rect_filled(trait_, 2.0, t.encre);
    }
    let teinte = if actif {
        t.doux.lerp_to_gamma(t.encre, la.max(vu))
    } else {
        t.doux.gamma_multiply(0.45)
    };
    let etroit = large < 60.0;
    let x = if etroit {
        r.center().x
    } else {
        r.left() + 22.0
    };
    dessin(
        ui.painter(),
        egui::pos2(x, r.center().y),
        quoi,
        17.0,
        teinte,
    );
    if !etroit {
        let place = large - 54.0 - if vu > 0.5 { 52.0 } else { 0.0 };
        let g = etiquette(
            ui.painter(),
            nom,
            13.5,
            if choisi { 600.0 } else { 520.0 },
            teinte,
            place,
        );
        ui.painter().galley(
            egui::pos2(r.left() + 42.0, r.center().y - g.size().y / 2.0),
            g,
            teinte,
        );
        if vu > 0.5 && !raccourci_mots.is_empty() {
            raccourci(
                ui.painter(),
                egui::pos2(r.right() - 8.0, r.center().y),
                raccourci_mots,
                t,
            );
        }
    }
    touche(ui, &rep, nom, choisi, t);
    if etroit {
        let dit = if raccourci_mots.is_empty() {
            nom.to_owned()
        } else {
            format!("{nom}   {raccourci_mots}")
        };
        rep.on_hover_text(dit)
    } else {
        rep
    }
}

/// Two to four choices side by side, one of them always taken: the modes of a screen.
/// Gives back the one pressed, if it is not the one already taken.
pub fn segment(
    ui: &mut Ui,
    choix: &[(&str, &str, &str)],
    ici: usize,
    t: &Teintes,
) -> Option<usize> {
    let mut pris = None;
    let gs: Vec<_> = choix
        .iter()
        .map(|(_, nom, _)| ui.painter().layout_job(texte(*nom, 13.0, 580.0, t.encre)))
        .collect();
    let larges: Vec<f32> = gs.iter().map(|g| g.size().x + 44.0).collect();
    let total: f32 = larges.iter().sum::<f32>() + 6.0;
    let (fond, _) = ui.allocate_exact_size(vec2(total, 36.0), Sense::hover());
    ui.painter().rect_filled(fond, 10.0, t.creux);
    let mut x = fond.left() + 3.0;
    for (i, ((quoi, nom, cle), g)) in choix.iter().zip(gs).enumerate() {
        let r = Rect::from_min_size(egui::pos2(x, fond.top() + 3.0), vec2(larges[i], 30.0));
        x += larges[i];
        let rep = ui.interact(r, ui.scope_id().with(("segment", i)), Sense::click());
        let la = eveil(ui.ctx(), rep.id.with("la"), i == ici);
        let vu = eveil(ui.ctx(), rep.id.with("vu"), rep.hovered());
        ui.painter()
            .rect_filled(r, 8.0, t.surface.gamma_multiply(la));
        let encre = t.doux.lerp_to_gamma(t.encre, la.max(vu * 0.7));
        dessin(
            ui.painter(),
            egui::pos2(r.left() + 17.0, r.center().y),
            quoi,
            14.0,
            encre,
        );
        ui.painter().galley_with_override_text_color(
            egui::pos2(r.left() + 30.0, r.center().y - g.size().y / 2.0),
            g,
            encre,
        );
        touche(ui, &rep, nom, i == ici, t);
        let rep = if cle.is_empty() {
            rep
        } else {
            rep.on_hover_text(format!("{nom}   {cle}"))
        };
        if rep.clicked() && i != ici {
            pris = Some(i);
        }
    }
    pris
}

#[cfg(test)]
mod tests {
    #[test]
    fn links_read_as_words() {
        assert_eq!(
            super::sans_liens("Vu [film.json](file:///C:/a/film.json), [a](https://b.fr) et x[1]."),
            "Vu film.json, a (https://b.fr) et x[1]."
        );
    }
}

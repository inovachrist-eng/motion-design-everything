//! Declarative text overlay compilation into native `ms-2d` vector/text layers.
//! Ported from `aqui-studio/src/ui/textes.js`.

use crate::spec::{parse_hex_color, Layer2D};
use serde::{Deserialize, Serialize};

/// The 14 (+1 alias) stroke SVG icon paths (24×24 viewBox) from `textes.js`.
pub const OVERLAY_ICONS: &[(&str, &str)] = &[
    ("boutique", "M4 10v10h16V10M3 10l2-6h14l2 6a3 3 0 0 1-6 0 3 3 0 0 1-6 0 3 3 0 0 1-6 0M10 20v-5h4v5"),
    ("panier", "M3 4h2l2.5 11h10L20 7H6M9 20h.01M17 20h.01"),
    ("téléphone", "M8 2h8a2 2 0 0 1 2 2v16a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2M11 18h2"),
    ("argent", "M3 7h18v11H3zM12 15a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5M6 10h.01M18 15h.01"),
    ("sécurité", "M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6zM9 12l2 2 4-4"),
    ("temps", "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18M12 7v5l3 2"),
    ("vidéo", "M3 6h12v12H3zM15 10l6-3v10l-6-3"),
    ("code", "M8 7l-5 5 5 5M16 7l5 5-5 5M14 4l-4 16"),
    ("commentaire", "M4 4h16v12H9l-5 4z"),
    ("idée", "M9 18h6M10 21h4M12 3a6 6 0 0 0-3.5 10.9V15h7v-1.1A6 6 0 0 0 12 3"),
    ("étoile", "M12 3l2.7 5.7 6.3.8-4.6 4.3 1.2 6.2L12 17l-5.6 3 1.2-6.2L3 9.5l6.3-.8z"),
    ("lien", "M10 14a4 4 0 0 0 6 .5l3-3a4 4 0 0 0-5.7-5.7L12 7M14 10a4 4 0 0 0-6-.5l-3 3a4 4 0 0 0 5.7 5.7L12 17"),
    ("ordinateur", "M3 4h18v12H3zM8 20h8M12 16v4"),
    ("personne", "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8M4 21a8 8 0 0 1 16 0"),
    ("monde", "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18M3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18"),
];

/// Look up an SVG path string by icon name (supports accented and ASCII aliases).
pub fn overlay_icon_path(name: &str) -> Option<&'static str> {
    let normalized = match name {
        "telephone" => "téléphone",
        "securite" => "sécurité",
        "video" => "vidéo",
        "idee" => "idée",
        "etoile" => "étoile",
        other => other,
    };
    OVERLAY_ICONS
        .iter()
        .find(|(k, _)| *k == normalized)
        .map(|(_, d)| *d)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KaraokeWord {
    pub text: String,
    pub start_sec: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlayStep {
    pub text: String,
    pub start_sec: f32,
}

/// Overlay elements ported from `aqui-studio/src/ui/textes.js`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TextOverlayKind {
    KeywordCard {
        text: String,
        #[serde(default)]
        subtitle: Option<String>,
        #[serde(default)]
        icon: Option<String>,
        x: f32,
        y: f32,
        bg_color: String,
        text_color: String,
        accent_color: String,
        font_size: f32,
        #[serde(default)]
        from: Option<f32>,
        #[serde(default)]
        to: Option<f32>,
    },
    TitleCard {
        lines: Vec<String>,
        #[serde(default)]
        subtitle: Option<String>,
        accent_color: String,
        from: f32,
        to: f32,
    },
    EditorialBlock {
        before: String,
        hero: String,
        after: String,
        text_color: String,
        accent_color: String,
        hero_size: f32,
        #[serde(default)]
        papier: bool,
        #[serde(default)]
        from: Option<f32>,
        #[serde(default)]
        to: Option<f32>,
    },
    KaraokeLine {
        words: Vec<KaraokeWord>,
        text_color: String,
        accent_color: String,
        stroke_color: String,
        #[serde(default)]
        box_highlight: bool,
        font_size: f32,
        y: f32,
        #[serde(default)]
        from: Option<f32>,
        #[serde(default)]
        to: Option<f32>,
    },
    StepList {
        steps: Vec<OverlayStep>,
        text_color: String,
        accent_color: String,
        bg_color: String,
        x: f32,
        y: f32,
        #[serde(default)]
        from: Option<f32>,
        #[serde(default)]
        to: Option<f32>,
    },
    Counter {
        value: f64,
        #[serde(default)]
        suffix: Option<String>,
        #[serde(default)]
        subtitle: Option<String>,
        #[serde(default)]
        icon: Option<String>,
        text_color: String,
        accent_color: String,
        bg_color: String,
        x: f32,
        y: f32,
        from: f32,
        to: f32,
    },
    Watermark {
        text: String,
        #[serde(default)]
        dark: bool,
    },
    CutFlash {
        accent_color: String,
        start_sec: f32,
        duration_sec: f32,
    },
}

fn smoothstep(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn ease_out_cubic(t: f32) -> f32 {
    let x = 1.0 - t.clamp(0.0, 1.0);
    1.0 - x * x * x
}

fn is_light_hex(hex: &str) -> bool {
    let [r, g, b, _] = parse_hex_color(hex);
    (r as f32 * 0.299 + g as f32 * 0.587 + b as f32 * 0.114) > 150.0
}

fn entry_alpha(t: f32, from: Option<f32>, to: Option<f32>) -> f32 {
    let enter = from.map_or(1.0, |d| smoothstep((t - d) / 0.28));
    let exit = to.map_or(1.0, |f| smoothstep((f - t) / 0.22));
    enter.min(exit)
}

fn in_window(t: f32, from: Option<f32>, to: Option<f32>) -> bool {
    if let Some(d) = from {
        if t < d {
            return false;
        }
    }
    if let Some(f) = to {
        if t > f {
            return false;
        }
    }
    true
}

#[allow(clippy::too_many_arguments)]
fn rect_layer(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    corner_radius: f32,
    fill: Option<String>,
    stroke: Option<String>,
    opacity: f32,
) -> Layer2D {
    Layer2D::Shape {
        shape: "rect".to_string(),
        x,
        y,
        width: w,
        height: h,
        radius: corner_radius,
        corner_radius,
        d: None,
        fill,
        stroke,
        stroke_width: 2.0,
        opacity,
        from: None,
        to: None,
        rotate: 0.0,
        scale: 1.0,
        points: Vec::new(),
        anim: None,
    }
}

#[allow(clippy::too_many_arguments)]
fn text_layer(
    content: String,
    x: f32,
    y: f32,
    size: f32,
    color: String,
    weight: u16,
    align: &str,
    opacity: f32,
) -> Layer2D {
    Layer2D::Text {
        content,
        x,
        y,
        size,
        color,
        weight,
        font: None,
        align: Some(align.to_string()),
        opacity,
        from: None,
        to: None,
        scale: 1.0,
        rotate: 0.0,
        max_width: None,
        split: None,
        stagger_sec: 0.0,
        anim: None,
    }
}

/// Compiles a single `TextOverlayKind` at time `t` into renderable `Layer2D` entries.
pub fn compile_overlay(overlay: &TextOverlayKind, width: u32, height: u32, t: f32) -> Vec<Layer2D> {
    let w = width as f32;
    let h = height as f32;
    let u = w.min(h) / 1080.0;

    match overlay {
        TextOverlayKind::KeywordCard {
            text,
            subtitle,
            icon,
            x,
            y,
            bg_color,
            text_color,
            accent_color,
            font_size,
            from,
            to,
        } => {
            if !in_window(t, *from, *to) {
                return Vec::new();
            }
            let alpha = entry_alpha(t, *from, *to);
            if alpha <= 0.005 {
                return Vec::new();
            }
            let icon_w = icon
                .as_deref()
                .and_then(overlay_icon_path)
                .map_or(0.0, |_| font_size * 1.15);
            let approx_text_w = (text.chars().count() as f32 * font_size * 0.56).max(120.0 * u);
            let pad_x = 38.0 * u;
            let pad_y = 20.0 * u;
            let sub_h = if subtitle.is_some() { 40.0 * u } else { 0.0 };
            let card_w = approx_text_w + icon_w + pad_x * 2.0;
            let card_h = font_size * 1.2 + sub_h + pad_y * 2.0;
            let left = x - card_w * 0.5;
            let top = y - card_h * 0.5 + (1.0 - alpha) * 28.0 * u;

            let mut layers = vec![rect_layer(
                left,
                top,
                card_w,
                card_h,
                28.0 * u,
                Some(bg_color.clone()),
                None,
                0.9 * alpha,
            )];
            if let Some(sub) = subtitle {
                layers.push(text_layer(
                    sub.clone(),
                    *x,
                    top + pad_y + 14.0 * u,
                    (font_size * 0.44).max(12.0),
                    accent_color.clone(),
                    600,
                    "center",
                    alpha,
                ));
            }
            if let Some(icon_name) = icon.as_deref() {
                if let Some(d) = overlay_icon_path(icon_name) {
                    let s = (font_size * 0.85) / 24.0;
                    layers.push(Layer2D::Shape {
                        shape: "path".to_string(),
                        x: left + pad_x,
                        y: top + pad_y + sub_h + font_size * 0.1,
                        width: 24.0,
                        height: 24.0,
                        radius: 0.0,
                        corner_radius: 0.0,
                        d: Some(d.to_string()),
                        fill: None,
                        stroke: Some(accent_color.clone()),
                        stroke_width: 2.0,
                        opacity: alpha,
                        from: None,
                        to: None,
                        rotate: 0.0,
                        scale: s,
                        points: Vec::new(),
                        anim: None,
                    });
                }
            }
            layers.push(text_layer(
                text.clone(),
                *x + icon_w * 0.5,
                top + pad_y + sub_h + font_size * 0.1,
                *font_size,
                text_color.clone(),
                800,
                "center",
                alpha,
            ));
            layers
        }
        TextOverlayKind::TitleCard {
            lines,
            subtitle,
            accent_color,
            from,
            to,
        } => {
            if !in_window(t, Some(*from), Some(*to)) || lines.is_empty() {
                return Vec::new();
            }
            let d = (to - from).max(0.1);
            let q = t - from;
            let k = ease_out_cubic(q / 0.28);
            let mut layers = vec![rect_layer(
                0.0,
                0.0,
                w,
                h,
                0.0,
                Some(accent_color.clone()),
                None,
                1.0,
            )];
            let size = (118.0 * u).max(24.0);
            let line_h = size * 1.16;
            let total_h = lines.len() as f32 * line_h;
            let y_start = (h - total_h) * 0.5;
            for (i, line) in lines.iter().enumerate() {
                layers.push(text_layer(
                    line.to_uppercase(),
                    w * 0.5,
                    y_start + i as f32 * line_h,
                    size,
                    "#ffffff".to_string(),
                    900,
                    "center",
                    k,
                ));
            }
            if let Some(sub) = subtitle {
                let sub_alpha = k * smoothstep((q - 0.15) / (d * 0.3).max(0.1));
                layers.push(text_layer(
                    sub.clone(),
                    w * 0.5,
                    y_start + total_h + size * 0.2,
                    (size * 0.36).max(14.0),
                    "#ffffff".to_string(),
                    600,
                    "center",
                    sub_alpha,
                ));
            }
            layers
        }
        TextOverlayKind::EditorialBlock {
            before,
            hero,
            after,
            text_color,
            accent_color,
            hero_size,
            papier,
            from,
            to,
        } => {
            if !in_window(t, *from, *to) {
                return Vec::new();
            }
            let alpha = entry_alpha(t, *from, *to);
            let sub_size = (hero_size * 0.42).max(16.0);
            let center_x = w * 0.5;
            let center_y = h * 0.5;
            let mut layers = Vec::new();
            if *papier {
                let band_w =
                    (hero.chars().count() as f32 * hero_size * 0.62 + 80.0 * u).min(w * 0.9);
                layers.push(rect_layer(
                    center_x - band_w * 0.5,
                    center_y - hero_size * 0.62,
                    band_w,
                    hero_size * 1.24,
                    8.0 * u,
                    Some(accent_color.clone()),
                    None,
                    alpha,
                ));
            }
            let hero_color = if *papier {
                if is_light_hex(accent_color) {
                    "#161514".to_string()
                } else {
                    "#ffffff".to_string()
                }
            } else {
                accent_color.clone()
            };
            let side_color = if *papier {
                "#161514".to_string()
            } else {
                text_color.clone()
            };
            if !before.is_empty() {
                layers.push(text_layer(
                    before.clone(),
                    center_x,
                    center_y - hero_size * 0.9,
                    sub_size,
                    side_color.clone(),
                    600,
                    "center",
                    alpha,
                ));
            }
            layers.push(text_layer(
                hero.clone(),
                center_x,
                center_y - hero_size * 0.48,
                *hero_size,
                hero_color,
                900,
                "center",
                alpha,
            ));
            if !after.is_empty() {
                layers.push(text_layer(
                    after.clone(),
                    center_x,
                    center_y + hero_size * 0.65,
                    sub_size,
                    side_color,
                    600,
                    "center",
                    alpha,
                ));
            }
            layers
        }
        TextOverlayKind::KaraokeLine {
            words,
            text_color,
            accent_color,
            stroke_color,
            box_highlight,
            font_size,
            y,
            from,
            to,
        } => {
            if !in_window(t, *from, *to) || words.is_empty() {
                return Vec::new();
            }
            let active_idx = words
                .iter()
                .rposition(|word| t >= word.start_sec)
                .unwrap_or(0);
            let gap = font_size * 0.32;
            let widths: Vec<f32> = words
                .iter()
                .map(|word| {
                    (word.text.chars().count() as f32 * font_size * 0.58).max(font_size * 0.5)
                })
                .collect();
            let total_w: f32 =
                widths.iter().sum::<f32>() + gap * (words.len().saturating_sub(1) as f32);
            let mut cur_x = (w - total_w) * 0.5;
            let mut layers = Vec::new();
            for (i, (word, word_w)) in words.iter().zip(widths.iter()).enumerate() {
                let is_active = i == active_idx;
                if is_active && *box_highlight {
                    layers.push(rect_layer(
                        cur_x - font_size * 0.14,
                        y - font_size * 0.12,
                        word_w + font_size * 0.28,
                        font_size * 1.24,
                        font_size * 0.2,
                        Some(accent_color.clone()),
                        Some(stroke_color.clone()),
                        1.0,
                    ));
                }
                let color = if is_active {
                    if *box_highlight {
                        if is_light_hex(accent_color) {
                            "#161514".to_string()
                        } else {
                            "#ffffff".to_string()
                        }
                    } else {
                        accent_color.clone()
                    }
                } else {
                    text_color.clone()
                };
                layers.push(text_layer(
                    word.text.clone(),
                    cur_x + word_w * 0.5,
                    *y,
                    *font_size,
                    color,
                    900,
                    "center",
                    1.0,
                ));
                cur_x += word_w + gap;
            }
            layers
        }
        TextOverlayKind::StepList {
            steps,
            text_color,
            accent_color,
            bg_color,
            x,
            y,
            from,
            to,
        } => {
            if !in_window(t, *from, *to) || steps.is_empty() {
                return Vec::new();
            }
            let alpha = entry_alpha(t, *from, *to);
            let row_h = (66.0 * u).max(24.0);
            let font_sz = (44.0 * u).max(14.0);
            let visible_count = steps
                .iter()
                .enumerate()
                .filter(|(i, s)| *i == 0 || t >= s.start_sec)
                .count()
                .max(1);
            let max_chars = steps
                .iter()
                .map(|s| s.text.chars().count())
                .max()
                .unwrap_or(8);
            let card_w = (max_chars as f32 * font_sz * 0.56 + 130.0 * u).max(200.0 * u);
            let card_h = visible_count as f32 * row_h + 36.0 * u;
            let mut layers = vec![rect_layer(
                *x,
                *y,
                card_w,
                card_h,
                22.0 * u,
                Some(bg_color.clone()),
                None,
                0.9 * alpha,
            )];
            for (i, step) in steps.iter().enumerate() {
                let p = if i == 0 {
                    1.0
                } else {
                    smoothstep((t - step.start_sec) / 0.3)
                };
                if p <= 0.01 {
                    continue;
                }
                let ry = y + 18.0 * u + i as f32 * row_h + (row_h - font_sz) * 0.5;
                layers.push(text_layer(
                    format!("{}", i + 1),
                    x + 28.0 * u,
                    ry,
                    font_sz,
                    accent_color.clone(),
                    800,
                    "left",
                    alpha * p,
                ));
                layers.push(text_layer(
                    step.text.clone(),
                    x + 76.0 * u + (1.0 - p) * 20.0 * u,
                    ry,
                    font_sz,
                    text_color.clone(),
                    600,
                    "left",
                    alpha * p,
                ));
            }
            layers
        }
        TextOverlayKind::Counter {
            value,
            suffix,
            subtitle,
            icon,
            text_color,
            accent_color,
            bg_color,
            x,
            y,
            from,
            to,
        } => {
            if !in_window(t, Some(*from), Some(*to)) {
                return Vec::new();
            }
            let current = value * smoothstep((t - from) / 0.8) as f64;
            let formatted = if (value.fract()).abs() > 1e-6 {
                format!("{current:.1}")
            } else {
                format!("{}", current.round() as i64)
            };
            let label = match suffix {
                Some(s) if !s.is_empty() => format!("{formatted} {s}"),
                _ => formatted,
            };
            compile_overlay(
                &TextOverlayKind::KeywordCard {
                    text: label,
                    subtitle: subtitle.clone(),
                    icon: icon.clone(),
                    x: *x,
                    y: *y,
                    bg_color: bg_color.clone(),
                    text_color: text_color.clone(),
                    accent_color: accent_color.clone(),
                    font_size: (72.0 * u).max(20.0),
                    from: Some(*from),
                    to: Some(*to),
                },
                width,
                height,
                t,
            )
        }
        TextOverlayKind::Watermark { text, dark } => {
            if text.is_empty() {
                return Vec::new();
            }
            let size = (30.0 * u).max(12.0);
            let y = if h > w { 84.0 * u } else { 40.0 * u };
            let color = if *dark {
                "#1c1b1a".to_string()
            } else {
                "#f3eee6".to_string()
            };
            vec![text_layer(
                text.clone(),
                w - 44.0 * u,
                y,
                size,
                color,
                700,
                "right",
                1.0,
            )]
        }
        TextOverlayKind::CutFlash {
            accent_color,
            start_sec,
            duration_sec,
        } => {
            let q = t - start_sec;
            let dur = duration_sec.max(0.05);
            if q < 0.0 || q > dur {
                return Vec::new();
            }
            let p = (q / dur).clamp(0.0, 1.0);
            let alpha = (std::f32::consts::PI * (p * 1.25 + 0.12).min(1.0)).sin() * 0.8;
            if alpha <= 0.01 {
                return Vec::new();
            }
            let band_x = w * (-0.4 + 1.5 * p);
            vec![rect_layer(
                band_x,
                0.0,
                w * 0.65,
                h,
                0.0,
                Some(accent_color.clone()),
                None,
                alpha,
            )]
        }
    }
}

/// Compiles a list of overlays at time `t` into a flat `Vec<Layer2D>`.
pub fn compile_overlays(
    overlays: &[TextOverlayKind],
    width: u32,
    height: u32,
    t: f32,
) -> Vec<Layer2D> {
    overlays
        .iter()
        .flat_map(|o| compile_overlay(o, width, height, t))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::render_frame;

    #[test]
    fn exposes_svg_icon_paths() {
        assert!(OVERLAY_ICONS.len() >= 14);
        assert!(overlay_icon_path("boutique").is_some());
        assert!(overlay_icon_path("telephone").is_some());
        assert!(overlay_icon_path("securite").is_some());
        assert!(overlay_icon_path("inconnu").is_none());
    }

    #[test]
    fn renders_keyword_card_to_non_empty_rgba() {
        let overlay = TextOverlayKind::KeywordCard {
            text: "Salut Rust".into(),
            subtitle: Some("Démo".into()),
            icon: Some("code".into()),
            x: 240.0,
            y: 120.0,
            bg_color: "#1c1b1a".into(),
            text_color: "#f3eee6".into(),
            accent_color: "#e88a57".into(),
            font_size: 32.0,
            from: Some(0.0),
            to: Some(2.0),
        };
        let layers = compile_overlay(&overlay, 480, 240, 0.8);
        assert!(!layers.is_empty());
        let rgba = render_frame(&layers, 480, 240, 0.8);
        let non_empty = rgba.as_chunks::<4>().0.iter().filter(|p| p[3] > 20).count();
        assert!(
            non_empty > 500,
            "KeywordCard should render non-empty pixels, got {non_empty}"
        );
    }

    #[test]
    fn renders_karaoke_line_to_non_empty_rgba() {
        let overlay = TextOverlayKind::KaraokeLine {
            words: vec![
                KaraokeWord {
                    text: "UN".into(),
                    start_sec: 0.0,
                },
                KaraokeWord {
                    text: "DEUX".into(),
                    start_sec: 0.4,
                },
                KaraokeWord {
                    text: "TROIS".into(),
                    start_sec: 0.8,
                },
            ],
            text_color: "#ffffff".into(),
            accent_color: "#ffc93c".into(),
            stroke_color: "#141312".into(),
            box_highlight: true,
            font_size: 36.0,
            y: 90.0,
            from: Some(0.0),
            to: Some(2.0),
        };
        let layers = compile_overlay(&overlay, 480, 200, 0.5);
        assert!(!layers.is_empty());
        let rgba = render_frame(&layers, 480, 200, 0.5);
        let yellow_pixels = rgba
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[0] > 200 && p[1] > 160 && p[2] < 100 && p[3] > 200)
            .count();
        assert!(
            yellow_pixels > 200,
            "KaraokeLine highlight box should render yellow pixels, got {yellow_pixels}"
        );
    }
}

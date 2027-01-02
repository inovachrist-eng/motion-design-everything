//! P1 Montage panels: Graph Editor (keyframes), Color Grading & Look,
//! Multi-track Audio Mixer, and compact Render Queue summary.

use crate::edition::{
    evaluate_keyframes, EditCommand, EditionState, Keyframe, KeyframeCurve, KeyframeTarget, TrackId,
};
use crate::moteur::{etape, Suivi};
use crate::style::{bouton, l, texte, Teintes};
use eframe::egui::{self, pos2, vec2, Pos2, Rect, Sense, Slider, Stroke, StrokeKind, Ui};
use ms_core::dis;
use ms_films::{Render, RenderStatus};

/// Mixer fader floor and ceiling in decibels.
pub const MIXER_MIN_DB: f32 = -48.0;
pub const MIXER_MAX_DB: f32 = 6.0;

/// Available curve properties in the Graph Editor.
pub const CURVE_PROPERTIES: &[&str] = &["opacity", "scale", "x", "y"];

/// Converts decibels in `[MIXER_MIN_DB, MIXER_MAX_DB]` to a linear amplitude factor.
/// Values at or below `MIXER_MIN_DB` snap to exact silence (`0.0`).
pub fn db_to_linear(db: f32) -> f32 {
    if db <= MIXER_MIN_DB {
        0.0
    } else {
        10.0_f32.powf(db.clamp(MIXER_MIN_DB, MIXER_MAX_DB) / 20.0)
    }
}

/// Samples a normalized `KeyframeCurve` over `[0.0, 1.0]` into `(u, y)` points.
pub fn sample_curve(curve: KeyframeCurve, steps: usize) -> Vec<(f32, f32)> {
    let n = steps.max(2);
    (0..=n)
        .map(|i| {
            let u = i as f32 / n as f32;
            (u, curve.apply(u))
        })
        .collect()
}

/// UI state for the Montage Graph Editor / Keyframes panel.
#[derive(Clone, Debug)]
pub struct CurveEditorState {
    pub property: String,
    pub curve: KeyframeCurve,
    pub value: f32,
}

impl Default for CurveEditorState {
    fn default() -> Self {
        Self {
            property: "opacity".to_owned(),
            curve: KeyframeCurve::EaseInOut,
            value: 1.0,
        }
    }
}

/// Built-in look presets for Color Grading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorPreset {
    Neutral,
    Cinematic,
    Warm,
    Noir,
}

impl ColorPreset {
    pub const ALL: [Self; 4] = [Self::Neutral, Self::Cinematic, Self::Warm, Self::Noir];

    pub fn label(self) -> &'static str {
        match self {
            Self::Neutral => l("Neutre", "Neutral"),
            Self::Cinematic => l("Cinéma", "Cinematic"),
            Self::Warm => l("Chaud", "Warm"),
            Self::Noir => "Noir",
        }
    }
}

/// Pure, testable color grading & look parameters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorGrade {
    /// Exposure adjustment in EV (`-2.0..=2.0`).
    pub exposure: f32,
    /// Contrast multiplier (`0.5..=1.8`).
    pub contrast: f32,
    /// Saturation multiplier (`0.0..=2.0`).
    pub saturation: f32,
    /// Color temperature shift (`-1.0..=1.0`, cool to warm).
    pub temperature: f32,
    /// Green/magenta tint shift (`-1.0..=1.0`).
    pub tint: f32,
    /// Edge vignette strength (`0.0..=1.0`).
    pub vignette: f32,
}

impl Default for ColorGrade {
    fn default() -> Self {
        Self::from_preset(ColorPreset::Neutral)
    }
}

impl ColorGrade {
    pub const EXPOSURE_RANGE: std::ops::RangeInclusive<f32> = -2.0..=2.0;
    pub const CONTRAST_RANGE: std::ops::RangeInclusive<f32> = 0.5..=1.8;
    pub const SATURATION_RANGE: std::ops::RangeInclusive<f32> = 0.0..=2.0;
    pub const TEMPERATURE_RANGE: std::ops::RangeInclusive<f32> = -1.0..=1.0;
    pub const TINT_RANGE: std::ops::RangeInclusive<f32> = -1.0..=1.0;
    pub const VIGNETTE_RANGE: std::ops::RangeInclusive<f32> = 0.0..=1.0;

    /// Returns a `ColorGrade` initialized to the requested preset.
    pub fn from_preset(preset: ColorPreset) -> Self {
        match preset {
            ColorPreset::Neutral => Self {
                exposure: 0.0,
                contrast: 1.0,
                saturation: 1.0,
                temperature: 0.0,
                tint: 0.0,
                vignette: 0.0,
            },
            ColorPreset::Cinematic => Self {
                exposure: -0.1,
                contrast: 1.18,
                saturation: 0.88,
                temperature: -0.12,
                tint: 0.04,
                vignette: 0.35,
            },
            ColorPreset::Warm => Self {
                exposure: 0.08,
                contrast: 1.06,
                saturation: 1.14,
                temperature: 0.32,
                tint: 0.06,
                vignette: 0.15,
            },
            ColorPreset::Noir => Self {
                exposure: -0.15,
                contrast: 1.45,
                saturation: 0.0,
                temperature: 0.0,
                tint: 0.0,
                vignette: 0.55,
            },
        }
    }

    /// Replaces all values with the chosen preset.
    pub fn apply_preset(&mut self, preset: ColorPreset) {
        *self = Self::from_preset(preset);
    }

    /// Clamps every parameter to its documented safe range.
    pub fn clamped(self) -> Self {
        Self {
            exposure: self
                .exposure
                .clamp(*Self::EXPOSURE_RANGE.start(), *Self::EXPOSURE_RANGE.end()),
            contrast: self
                .contrast
                .clamp(*Self::CONTRAST_RANGE.start(), *Self::CONTRAST_RANGE.end()),
            saturation: self.saturation.clamp(
                *Self::SATURATION_RANGE.start(),
                *Self::SATURATION_RANGE.end(),
            ),
            temperature: self.temperature.clamp(
                *Self::TEMPERATURE_RANGE.start(),
                *Self::TEMPERATURE_RANGE.end(),
            ),
            tint: self
                .tint
                .clamp(*Self::TINT_RANGE.start(), *Self::TINT_RANGE.end()),
            vignette: self
                .vignette
                .clamp(*Self::VIGNETTE_RANGE.start(), *Self::VIGNETTE_RANGE.end()),
        }
    }

    /// Clamps parameters in place.
    pub fn clamp(&mut self) {
        *self = self.clamped();
    }

    /// True if the current grade matches `ColorPreset::Neutral` within float epsilon.
    pub fn is_neutral(&self) -> bool {
        let n = Self::from_preset(ColorPreset::Neutral);
        (self.exposure - n.exposure).abs() < 1e-3
            && (self.contrast - n.contrast).abs() < 1e-3
            && (self.saturation - n.saturation).abs() < 1e-3
            && (self.temperature - n.temperature).abs() < 1e-3
            && (self.tint - n.tint).abs() < 1e-3
            && (self.vignette - n.vignette).abs() < 1e-3
    }

    /// Serializes the clamped grade into an MDSL `grade { ... }` snippet.
    pub fn to_mdsl_snippet(self) -> String {
        let g = self.clamped();
        format!(
            "grade {{\n  exposure {:.2}\n  contrast {:.2}\n  saturation {:.2}\n  temperature {:.2}\n  tint {:.2}\n  vignette {:.2}\n}}",
            g.exposure, g.contrast, g.saturation, g.temperature, g.tint, g.vignette
        )
    }
}

/// Logical channel identifiers for the Montage multi-track Audio Mixer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MixerTrack {
    Voice,
    Music,
    Sfx,
    Master,
}

impl MixerTrack {
    pub const ALL: [Self; 4] = [Self::Voice, Self::Music, Self::Sfx, Self::Master];

    pub fn index(self) -> usize {
        match self {
            Self::Voice => 0,
            Self::Music => 1,
            Self::Sfx => 2,
            Self::Master => 3,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Voice => l("Voix", "Voice"),
            Self::Music => l("Musique", "Music"),
            Self::Sfx => "SFX",
            Self::Master => "Master",
        }
    }
}

/// Blending modes for 2D layer compositing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BlendMode {
    #[default]
    Normal,
    Screen,
    Multiply,
    Overlay,
}

impl BlendMode {
    pub const ALL: [Self; 4] = [Self::Normal, Self::Screen, Self::Multiply, Self::Overlay];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Screen => "screen",
            Self::Multiply => "multiply",
            Self::Overlay => "overlay",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Screen => l("Écran", "Screen"),
            Self::Multiply => l("Produit", "Multiply"),
            Self::Overlay => l("Incrustation", "Overlay"),
        }
    }
}

/// Pure, testable 2D transform and effect controls for Montage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform2D {
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    pub rotate_deg: f32,
    pub opacity: f32,
    pub blur_px: f32,
    pub blend_mode: BlendMode,
}

impl Default for Transform2D {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            scale: 1.0,
            rotate_deg: 0.0,
            opacity: 1.0,
            blur_px: 0.0,
            blend_mode: BlendMode::Normal,
        }
    }
}

impl Transform2D {
    pub const X_RANGE: std::ops::RangeInclusive<f32> = -1920.0..=1920.0;
    pub const Y_RANGE: std::ops::RangeInclusive<f32> = -1080.0..=1080.0;
    pub const SCALE_RANGE: std::ops::RangeInclusive<f32> = 0.05..=4.0;
    pub const ROTATE_RANGE: std::ops::RangeInclusive<f32> = -360.0..=360.0;
    pub const OPACITY_RANGE: std::ops::RangeInclusive<f32> = 0.0..=1.0;
    pub const BLUR_RANGE: std::ops::RangeInclusive<f32> = 0.0..=64.0;

    /// Clamps every parameter to its documented safe range.
    pub fn clamped(self) -> Self {
        Self {
            x: self.x.clamp(*Self::X_RANGE.start(), *Self::X_RANGE.end()),
            y: self.y.clamp(*Self::Y_RANGE.start(), *Self::Y_RANGE.end()),
            scale: self
                .scale
                .clamp(*Self::SCALE_RANGE.start(), *Self::SCALE_RANGE.end()),
            rotate_deg: self
                .rotate_deg
                .clamp(*Self::ROTATE_RANGE.start(), *Self::ROTATE_RANGE.end()),
            opacity: self
                .opacity
                .clamp(*Self::OPACITY_RANGE.start(), *Self::OPACITY_RANGE.end()),
            blur_px: self
                .blur_px
                .clamp(*Self::BLUR_RANGE.start(), *Self::BLUR_RANGE.end()),
            blend_mode: self.blend_mode,
        }
    }

    /// Clamps parameters in place.
    pub fn clamp(&mut self) {
        *self = self.clamped();
    }

    /// Restores default transform and effect values.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// True if all values match `Transform2D::default()` within float epsilon.
    pub fn is_default(&self) -> bool {
        let d = Self::default();
        (self.x - d.x).abs() < 1e-3
            && (self.y - d.y).abs() < 1e-3
            && (self.scale - d.scale).abs() < 1e-3
            && (self.rotate_deg - d.rotate_deg).abs() < 1e-3
            && (self.opacity - d.opacity).abs() < 1e-3
            && (self.blur_px - d.blur_px).abs() < 1e-3
            && self.blend_mode == d.blend_mode
    }

    /// Serializes the clamped transform and effects as inline MDSL properties.
    pub fn to_mdsl_props(self) -> String {
        let tr = self.clamped();
        format!(
            "x {:.1} y {:.1} scale {:.2} rotate {:.1} opacity {:.2} blur {:.1} blend {}",
            tr.x,
            tr.y,
            tr.scale,
            tr.rotate_deg,
            tr.opacity,
            tr.blur_px,
            tr.blend_mode.as_str()
        )
    }
}

/// Shape primitives supported by the Montage layer mask panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MaskShape {
    #[default]
    None,
    Rect,
    Circle,
    Ellipse,
}

impl MaskShape {
    pub const ALL: [Self; 4] = [Self::None, Self::Rect, Self::Circle, Self::Ellipse];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Rect => "rect",
            Self::Circle => "circle",
            Self::Ellipse => "ellipse",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::None => l("Aucun", "None"),
            Self::Rect => l("Rectangle", "Rect"),
            Self::Circle => l("Cercle", "Circle"),
            Self::Ellipse => "Ellipse",
        }
    }
}

/// Pure, testable shape/mask specification for Montage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaskSpec {
    pub shape: MaskShape,
    pub invert: bool,
    pub feather_px: f32,
}

impl Default for MaskSpec {
    fn default() -> Self {
        Self {
            shape: MaskShape::None,
            invert: false,
            feather_px: 0.0,
        }
    }
}

impl MaskSpec {
    pub const FEATHER_RANGE: std::ops::RangeInclusive<f32> = 0.0..=120.0;

    /// Clamps mask feathering to its documented safe range.
    pub fn clamped(self) -> Self {
        Self {
            shape: self.shape,
            invert: self.invert,
            feather_px: self
                .feather_px
                .clamp(*Self::FEATHER_RANGE.start(), *Self::FEATHER_RANGE.end()),
        }
    }

    /// Clamps parameters in place.
    pub fn clamp(&mut self) {
        *self = self.clamped();
    }

    /// Restores default mask settings.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// True if all values match `MaskSpec::default()` within float epsilon.
    pub fn is_default(&self) -> bool {
        let d = Self::default();
        self.shape == d.shape
            && self.invert == d.invert
            && (self.feather_px - d.feather_px).abs() < 1e-3
    }

    /// Serializes the clamped mask into an MDSL `mask { ... }` snippet.
    pub fn to_mdsl_snippet(self) -> String {
        let m = self.clamped();
        format!(
            "mask {{\n  shape {}\n  invert {}\n  feather {:.1}px\n}}",
            m.shape.as_str(),
            m.invert,
            m.feather_px
        )
    }
}

/// Text splitting granularity for staggered text animations.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextSplit {
    #[default]
    None,
    Word,
    Char,
}

impl TextSplit {
    pub const ALL: [Self; 3] = [Self::None, Self::Word, Self::Char];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Word => "word",
            Self::Char => "char",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::None => l("Aucun", "None"),
            Self::Word => l("Mot", "Word"),
            Self::Char => l("Lettre", "Char"),
        }
    }
}

/// Built-in entrance presets for the Text Animator panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextPreset {
    #[default]
    FadeUp,
    Pop,
    Typewriter,
}

impl TextPreset {
    pub const ALL: [Self; 3] = [Self::FadeUp, Self::Pop, Self::Typewriter];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::FadeUp => "fade-up",
            Self::Pop => "pop",
            Self::Typewriter => "typewriter",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::FadeUp => l("Fondu haut", "FadeUp"),
            Self::Pop => "Pop",
            Self::Typewriter => l("Machine à écrire", "Typewriter"),
        }
    }
}

/// Pure, testable text animator specification for Montage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextAnimatorSpec {
    pub split: TextSplit,
    pub stagger_ms: u32,
    pub preset: TextPreset,
}

impl Default for TextAnimatorSpec {
    fn default() -> Self {
        Self {
            split: TextSplit::None,
            stagger_ms: 40,
            preset: TextPreset::FadeUp,
        }
    }
}

impl TextAnimatorSpec {
    pub const STAGGER_MS_RANGE: std::ops::RangeInclusive<u32> = 0..=1000;

    /// Clamps stagger timing to its documented safe range.
    pub fn clamped(self) -> Self {
        Self {
            split: self.split,
            stagger_ms: self.stagger_ms.clamp(
                *Self::STAGGER_MS_RANGE.start(),
                *Self::STAGGER_MS_RANGE.end(),
            ),
            preset: self.preset,
        }
    }

    /// Clamps parameters in place.
    pub fn clamp(&mut self) {
        *self = self.clamped();
    }

    /// Restores default text animator settings.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// True if all values match `TextAnimatorSpec::default()`.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// Serializes the clamped animator into an MDSL `text_anim { ... }` snippet.
    pub fn to_mdsl_snippet(self) -> String {
        let a = self.clamped();
        format!(
            "text_anim {{\n  split {}\n  stagger {}ms\n  preset {}\n}}",
            a.split.as_str(),
            a.stagger_ms,
            a.preset.as_str()
        )
    }
}

/// Single channel strip in the Montage Audio Mixer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MixerChannel {
    pub track: MixerTrack,
    pub gain_db: f32,
    pub mute: bool,
    pub solo: bool,
}

impl MixerChannel {
    pub fn new(track: MixerTrack) -> Self {
        Self {
            track,
            gain_db: 0.0,
            mute: false,
            solo: false,
        }
    }

    pub fn set_gain_db(&mut self, db: f32) {
        self.gain_db = db.clamp(MIXER_MIN_DB, MIXER_MAX_DB);
    }

    pub fn gain_linear(&self) -> f32 {
        db_to_linear(self.gain_db)
    }

    /// True if this channel is audible given whether any peer non-master channel is soloed.
    pub fn is_audible(&self, any_solo: bool) -> bool {
        if self.mute {
            false
        } else if self.track == MixerTrack::Master {
            true
        } else if any_solo {
            self.solo
        } else {
            true
        }
    }
}

/// Four-bus multi-track audio mixer (`Voice`, `Music`, `SFX`, `Master`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AudioMixer {
    pub channels: [MixerChannel; 4],
}

impl Default for AudioMixer {
    fn default() -> Self {
        Self {
            channels: [
                MixerChannel::new(MixerTrack::Voice),
                MixerChannel::new(MixerTrack::Music),
                MixerChannel::new(MixerTrack::Sfx),
                MixerChannel::new(MixerTrack::Master),
            ],
        }
    }
}

impl AudioMixer {
    pub fn channel(&self, track: MixerTrack) -> &MixerChannel {
        &self.channels[track.index()]
    }

    pub fn channel_mut(&mut self, track: MixerTrack) -> &mut MixerChannel {
        &mut self.channels[track.index()]
    }

    /// True if any non-Master channel currently has solo enabled.
    pub fn any_solo(&self) -> bool {
        [MixerTrack::Voice, MixerTrack::Music, MixerTrack::Sfx]
            .into_iter()
            .any(|t| self.channel(t).solo)
    }

    /// Effective audibility taking both channel mute/solo and Master mute into account.
    pub fn is_audible(&self, track: MixerTrack) -> bool {
        let master = self.channel(MixerTrack::Master);
        if master.mute {
            return false;
        }
        self.channel(track).is_audible(self.any_solo())
    }

    /// Effective linear gain after mute/solo rules and Master bus attenuation.
    pub fn effective_linear(&self, track: MixerTrack) -> f32 {
        if !self.is_audible(track) {
            return 0.0;
        }
        let ch_gain = self.channel(track).gain_linear();
        if track == MixerTrack::Master {
            ch_gain
        } else {
            ch_gain * self.channel(MixerTrack::Master).gain_linear()
        }
    }

    pub fn toggle_mute(&mut self, track: MixerTrack) {
        let ch = self.channel_mut(track);
        ch.mute = !ch.mute;
    }

    pub fn toggle_solo(&mut self, track: MixerTrack) {
        if track == MixerTrack::Master {
            return;
        }
        let ch = self.channel_mut(track);
        ch.solo = !ch.solo;
    }
}

/// Counts of active, pending, and failed renders in the queue summary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QueueCounts {
    pub active: usize,
    pub pending: usize,
    pub failed: usize,
}

/// Summarizes renders into counts and a prioritized slice of active/pending/failed items.
pub fn summarize_queue(renders: &[Render]) -> (QueueCounts, Vec<&Render>) {
    let mut counts = QueueCounts::default();
    let mut running = Vec::new();
    let mut queued = Vec::new();
    let mut failed = Vec::new();

    for r in renders {
        match r.status {
            RenderStatus::Running => {
                counts.active += 1;
                running.push(r);
            }
            RenderStatus::Queued => {
                counts.pending += 1;
                queued.push(r);
            }
            RenderStatus::Failed => {
                counts.failed += 1;
                failed.push(r);
            }
            RenderStatus::Done | RenderStatus::Cancelled => {}
        }
    }

    let mut items = Vec::with_capacity(running.len() + queued.len() + failed.len());
    items.extend(running);
    items.extend(queued);
    items.extend(failed);
    (counts, items)
}

fn section_header(ui: &mut Ui, title: &str, t: &Teintes) {
    ui.add_space(14.0);
    ui.label(texte(title, 13.0, 650.0, t.encre));
    ui.add_space(4.0);
}

fn card(ui: &mut Ui, t: &Teintes, add_contents: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(t.creux)
        .stroke((1.0, t.filet))
        .corner_radius(8.0)
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.set_width((ui.available_width() - 4.0).max(120.0));
            add_contents(ui);
        });
}

fn collapsible_card(
    ui: &mut Ui,
    id_salt: &str,
    title: &str,
    default_open: bool,
    t: &Teintes,
    add_contents: impl FnOnce(&mut Ui),
) {
    ui.add_space(10.0);
    egui::CollapsingHeader::new(texte(title, 13.0, 650.0, t.encre))
        .id_salt(id_salt)
        .default_open(default_open)
        .show(ui, |ui| {
            card(ui, t, add_contents);
        });
}

/// Draws the collapsible Transform & Effect Controls panel.
pub(crate) fn transform_panel(ui: &mut Ui, transform: &mut Transform2D, t: &Teintes) {
    collapsible_card(
        ui,
        "montage_transform_panel",
        l("Transformation & effets", "Transform & Effects"),
        false,
        t,
        |ui| {
            let slider_row =
                |ui: &mut Ui, label: &str, val: &mut f32, range: std::ops::RangeInclusive<f32>| {
                    ui.horizontal(|ui| {
                        ui.label(texte(label, 12.0, 500.0, t.doux));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add(Slider::new(val, range).max_decimals(2));
                        });
                    });
                };

            slider_row(ui, "X", &mut transform.x, Transform2D::X_RANGE);
            slider_row(ui, "Y", &mut transform.y, Transform2D::Y_RANGE);
            slider_row(
                ui,
                l("Échelle", "Scale"),
                &mut transform.scale,
                Transform2D::SCALE_RANGE,
            );
            slider_row(
                ui,
                l("Rotation (°)", "Rotate (°)"),
                &mut transform.rotate_deg,
                Transform2D::ROTATE_RANGE,
            );
            slider_row(
                ui,
                l("Opacité", "Opacity"),
                &mut transform.opacity,
                Transform2D::OPACITY_RANGE,
            );
            slider_row(
                ui,
                l("Flou (px)", "Blur (px)"),
                &mut transform.blur_px,
                Transform2D::BLUR_RANGE,
            );
            transform.clamp();

            ui.add_space(4.0);
            ui.label(texte(l("Fusion", "Blend"), 12.0, 500.0, t.doux));
            ui.horizontal_wrapped(|ui| {
                for mode in BlendMode::ALL {
                    if bouton(ui, mode.label(), transform.blend_mode == mode, t).clicked() {
                        transform.blend_mode = mode;
                    }
                }
            });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if bouton(ui, l("Copier MDSL", "Copy MDSL"), false, t).clicked() {
                    ui.ctx().copy_text(transform.to_mdsl_props());
                }
                if !transform.is_default()
                    && bouton(ui, l("Réinitialiser", "Reset"), false, t).clicked()
                {
                    transform.reset();
                }
            });
        },
    );
}

/// Draws the collapsible Shape / Mask Controls panel.
pub(crate) fn mask_panel(ui: &mut Ui, mask: &mut MaskSpec, t: &Teintes) {
    collapsible_card(
        ui,
        "montage_mask_panel",
        l("Forme & masque", "Shape & Mask"),
        false,
        t,
        |ui| {
            ui.label(texte(l("Forme", "Shape"), 12.0, 500.0, t.doux));
            ui.horizontal_wrapped(|ui| {
                for shape in MaskShape::ALL {
                    if bouton(ui, shape.label(), mask.shape == shape, t).clicked() {
                        mask.shape = shape;
                    }
                }
            });

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.checkbox(&mut mask.invert, l("Inverser", "Invert"));
            });
            ui.horizontal(|ui| {
                ui.label(texte(
                    l("Contour progressif", "Feather (px)"),
                    12.0,
                    500.0,
                    t.doux,
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add(
                        Slider::new(&mut mask.feather_px, MaskSpec::FEATHER_RANGE).max_decimals(1),
                    );
                });
            });
            mask.clamp();

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if bouton(ui, l("Copier MDSL", "Copy MDSL"), false, t).clicked() {
                    ui.ctx().copy_text(mask.to_mdsl_snippet());
                }
                if !mask.is_default() && bouton(ui, l("Réinitialiser", "Reset"), false, t).clicked()
                {
                    mask.reset();
                }
            });
        },
    );
}

/// Draws the collapsible Text Animator Controls panel.
pub(crate) fn text_animator_panel(ui: &mut Ui, anim: &mut TextAnimatorSpec, t: &Teintes) {
    collapsible_card(
        ui,
        "montage_text_animator_panel",
        l("Animateur de texte", "Text Animator"),
        false,
        t,
        |ui| {
            ui.label(texte(l("Découpage", "Split"), 12.0, 500.0, t.doux));
            ui.horizontal_wrapped(|ui| {
                for split in TextSplit::ALL {
                    if bouton(ui, split.label(), anim.split == split, t).clicked() {
                        anim.split = split;
                    }
                }
            });

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(texte(
                    l("Décalage (ms)", "Stagger (ms)"),
                    12.0,
                    500.0,
                    t.doux,
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add(Slider::new(
                        &mut anim.stagger_ms,
                        TextAnimatorSpec::STAGGER_MS_RANGE,
                    ));
                });
            });
            anim.clamp();

            ui.add_space(4.0);
            ui.label(texte(l("Préréglage", "Preset"), 12.0, 500.0, t.doux));
            ui.horizontal_wrapped(|ui| {
                for preset in TextPreset::ALL {
                    if bouton(ui, preset.label(), anim.preset == preset, t).clicked() {
                        anim.preset = preset;
                    }
                }
            });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if bouton(ui, l("Copier MDSL", "Copy MDSL"), false, t).clicked() {
                    ui.ctx().copy_text(anim.to_mdsl_snippet());
                }
                if !anim.is_default() && bouton(ui, l("Réinitialiser", "Reset"), false, t).clicked()
                {
                    anim.reset();
                }
            });
        },
    );
}

/// Draws the Keyframe / Graph Editor panel backed by `EditionState`.
pub(crate) fn graph_editor_panel(
    ui: &mut Ui,
    state: &mut CurveEditorState,
    edition: &mut EditionState,
    scene: usize,
    layer: Option<usize>,
    playhead_time: f32,
    t: &Teintes,
) {
    section_header(ui, l("Courbes & images-clés", "Graph & Keyframes"), t);
    card(ui, t, |ui| {
        let Some(layer_idx) = layer else {
            ui.label(texte(
                l(
                    "Sélectionne un calque dans le volet Plan pour éditer ses courbes.",
                    "Select a layer in the Scene tab to edit its curves.",
                ),
                12.5,
                450.0,
                t.doux,
            ));
            paint_curve_preview(ui, state.curve, &[], t);
            return;
        };

        let target = KeyframeTarget::new(scene, layer_idx, state.property.clone());
        let locked = edition.is_locked(TrackId::Layer {
            scene,
            layer: layer_idx,
        });

        ui.horizontal_wrapped(|ui| {
            for prop in CURVE_PROPERTIES {
                let active = state.property == *prop;
                if bouton(ui, prop, active, t).clicked() {
                    state.property = (*prop).to_owned();
                }
            }
        });

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if bouton(ui, "Linear", state.curve == KeyframeCurve::Linear, t).clicked() {
                state.curve = KeyframeCurve::Linear;
            }
            if bouton(ui, "EaseInOut", state.curve == KeyframeCurve::EaseInOut, t).clicked() {
                state.curve = KeyframeCurve::EaseInOut;
            }
        });

        ui.add_space(6.0);
        let keys = edition.keyframes(&target).to_vec();
        paint_curve_preview(ui, state.curve, &keys, t);

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(texte(l("Valeur", "Value"), 12.0, 500.0, t.doux));
            ui.add_enabled(
                !locked,
                Slider::new(&mut state.value, 0.0..=2.0).max_decimals(2),
            );
        });

        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.add_enabled_ui(!locked, |ui| {
                if bouton(
                    ui,
                    &dis!("+ Clé @ {:.1}s", "+ Key @ {:.1}s", playhead_time),
                    true,
                    t,
                )
                .clicked()
                {
                    let _ = edition.apply(EditCommand::AddKeyframe {
                        target: target.clone(),
                        keyframe: Keyframe::new(playhead_time.max(0.0), state.value, state.curve),
                    });
                }
                let can_remove = !keys.is_empty();
                ui.add_enabled_ui(can_remove, |ui| {
                    if bouton(ui, l("Retirer clé", "Remove key"), false, t).clicked() {
                        let _ = edition.apply(EditCommand::RemoveKeyframe {
                            target: target.clone(),
                            time: playhead_time.max(0.0),
                        });
                    }
                });
            });
            ui.label(texte(format!("KF: {}", keys.len()), 11.5, 600.0, t.doux));
        });

        if !keys.is_empty() {
            ui.add_space(4.0);
            let current = evaluate_keyframes(&keys, playhead_time).unwrap_or(0.0);
            ui.label(texte(
                dis!(
                    "Évalué @ {:.2}s → {:.2}",
                    "Evaluated @ {:.2}s → {:.2}",
                    playhead_time,
                    current
                ),
                11.5,
                450.0,
                t.doux,
            ));
        }
    });
}

fn paint_curve_preview(ui: &mut Ui, curve: KeyframeCurve, keys: &[Keyframe], t: &Teintes) {
    let height = 92.0;
    let width = ui.available_width().max(120.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let painter = ui.painter();

    painter.rect(
        rect,
        6.0,
        t.page,
        Stroke::new(1.0, t.filet),
        StrokeKind::Inside,
    );

    let inner = rect.shrink2(vec2(10.0, 10.0));
    // Subtle reference grid
    for step in [0.25_f32, 0.5, 0.75] {
        let y = inner.bottom() - step * inner.height();
        painter.line_segment(
            [pos2(inner.left(), y), pos2(inner.right(), y)],
            Stroke::new(0.5, t.filet.gamma_multiply(0.5)),
        );
    }

    // Active interpolation preview curve
    let samples = sample_curve(curve, 32);
    let pts: Vec<Pos2> = samples
        .into_iter()
        .map(|(u, v)| {
            pos2(
                inner.left() + u * inner.width(),
                inner.bottom() - v * inner.height(),
            )
        })
        .collect();
    painter.add(egui::Shape::line(pts, Stroke::new(2.0, t.vif)));

    // Keyframe markers when present
    if keys.len() >= 2 {
        let t_min = keys.first().map_or(0.0, |k| k.time);
        let t_max = keys.last().map_or(1.0, |k| k.time).max(t_min + 0.01);
        let v_min = keys.iter().map(|k| k.value).fold(f32::INFINITY, f32::min);
        let v_max = keys
            .iter()
            .map(|k| k.value)
            .fold(f32::NEG_INFINITY, f32::max)
            .max(v_min + 0.01);
        for k in keys {
            let x = inner.left() + ((k.time - t_min) / (t_max - t_min)) * inner.width();
            let y = inner.bottom() - ((k.value - v_min) / (v_max - v_min)) * inner.height();
            painter.circle_filled(pos2(x, y), 3.5, t.encre);
        }
    } else if let Some(first) = keys.first() {
        let _ = first;
        painter.circle_filled(inner.center(), 3.5, t.encre);
    }
}

/// Draws the Color Grading & Look panel with presets and MDSL export.
pub(crate) fn color_grading_panel(ui: &mut Ui, grade: &mut ColorGrade, t: &Teintes) {
    section_header(ui, l("Étalonnage & look", "Color Grading & Look"), t);
    card(ui, t, |ui| {
        ui.horizontal_wrapped(|ui| {
            for preset in ColorPreset::ALL {
                let target = ColorGrade::from_preset(preset);
                let active = *grade == target;
                if bouton(ui, preset.label(), active, t).clicked() {
                    grade.apply_preset(preset);
                }
            }
        });
        ui.add_space(6.0);

        let slider_row =
            |ui: &mut Ui, label: &str, val: &mut f32, range: std::ops::RangeInclusive<f32>| {
                ui.horizontal(|ui| {
                    ui.label(texte(label, 12.0, 500.0, t.doux));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add(Slider::new(val, range).max_decimals(2));
                    });
                });
            };

        slider_row(
            ui,
            l("Exposition", "Exposure"),
            &mut grade.exposure,
            ColorGrade::EXPOSURE_RANGE,
        );
        slider_row(
            ui,
            l("Contraste", "Contrast"),
            &mut grade.contrast,
            ColorGrade::CONTRAST_RANGE,
        );
        slider_row(
            ui,
            l("Saturation", "Saturation"),
            &mut grade.saturation,
            ColorGrade::SATURATION_RANGE,
        );
        slider_row(
            ui,
            l("Température", "Temperature"),
            &mut grade.temperature,
            ColorGrade::TEMPERATURE_RANGE,
        );
        slider_row(
            ui,
            l("Teinte", "Tint"),
            &mut grade.tint,
            ColorGrade::TINT_RANGE,
        );
        slider_row(
            ui,
            l("Vignette", "Vignette"),
            &mut grade.vignette,
            ColorGrade::VIGNETTE_RANGE,
        );
        grade.clamp();

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if bouton(ui, l("Copier MDSL", "Copy MDSL"), false, t).clicked() {
                ui.ctx().copy_text(grade.to_mdsl_snippet());
            }
            if !grade.is_neutral() && bouton(ui, l("Réinitialiser", "Reset"), false, t).clicked() {
                grade.apply_preset(ColorPreset::Neutral);
            }
        });
    });
}

/// Draws the 4-track Audio Mixer panel (`Voice`, `Music`, `SFX`, `Master`).
pub(crate) fn audio_mixer_panel(ui: &mut Ui, mixer: &mut AudioMixer, t: &Teintes) {
    section_header(ui, l("Mixeur audio", "Audio Mixer"), t);
    card(ui, t, |ui| {
        for track in MixerTrack::ALL {
            let audible = mixer.is_audible(track);
            let effective = mixer.effective_linear(track);
            let (mut gain_db, mute, solo) = {
                let ch = mixer.channel(track);
                (ch.gain_db, ch.mute, ch.solo)
            };

            ui.horizontal(|ui| {
                let color = if audible { t.encre } else { t.doux };
                ui.label(texte(track.label(), 12.0, 600.0, color));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if track != MixerTrack::Master && bouton(ui, "S", solo, t).clicked() {
                        mixer.toggle_solo(track);
                    }
                    if bouton(ui, "M", mute, t).clicked() {
                        mixer.toggle_mute(track);
                    }
                    let readout = if gain_db <= MIXER_MIN_DB {
                        "-∞".to_owned()
                    } else {
                        format!("{gain_db:+.1} dB")
                    };
                    ui.label(texte(readout, 11.0, 500.0, color));
                });
            });
            if ui
                .add(
                    Slider::new(&mut gain_db, MIXER_MIN_DB..=MIXER_MAX_DB)
                        .show_value(false)
                        .max_decimals(1),
                )
                .changed()
            {
                mixer.channel_mut(track).set_gain_db(gain_db);
            }
            // Compact effective gain meter bar
            let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 3.0), Sense::hover());
            let fill_frac = (effective / db_to_linear(MIXER_MAX_DB)).clamp(0.0, 1.0);
            ui.painter().rect_filled(bar, 1.5, t.page);
            if fill_frac > 0.0 {
                let meter =
                    Rect::from_min_size(bar.min, vec2(bar.width() * fill_frac, bar.height()));
                ui.painter().rect_filled(
                    meter,
                    1.5,
                    if audible {
                        t.vif.gamma_multiply(0.85)
                    } else {
                        t.doux.gamma_multiply(0.35)
                    },
                );
            }
            ui.add_space(4.0);
        }
    });
}

/// Draws a compact live Render Queue summary reading from `Suivi`.
pub(crate) fn queue_summary_panel(ui: &mut Ui, s: &Suivi, t: &Teintes) {
    let snapshot: Vec<Render> = {
        let etat = s.etat();
        etat.file
            .as_ref()
            .map(|q| q.renders.clone())
            .unwrap_or_default()
    };
    let (counts, items) = summarize_queue(&snapshot);
    section_header(ui, l("File de rendu", "Render Queue"), t);
    card(ui, t, |ui| {
        if items.is_empty() {
            ui.label(texte(
                l(
                    "Aucun rendu en cours ou en échec.",
                    "No active, pending, or failed renders.",
                ),
                12.0,
                450.0,
                t.doux,
            ));
            return;
        }
        ui.label(texte(
            dis!(
                "Actifs : {} · En attente : {} · Échecs : {}",
                "Active: {} · Pending: {} · Failed: {}",
                counts.active,
                counts.pending,
                counts.failed
            ),
            11.5,
            600.0,
            t.doux,
        ));
        ui.add_space(4.0);
        for r in items.into_iter().take(6) {
            let (badge, color) = match r.status {
                RenderStatus::Running => (format!("{}%", r.progress), t.vif),
                RenderStatus::Queued => (l("Attente", "Queued").to_owned(), t.doux),
                RenderStatus::Failed => (l("Échec", "Failed").to_owned(), t.mal),
                RenderStatus::Done | RenderStatus::Cancelled => ("—".to_owned(), t.doux),
            };
            ui.horizontal(|ui| {
                ui.label(texte(&r.film_title, 12.0, 550.0, t.encre));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(texte(badge, 11.0, 650.0, color));
                });
            });
            if r.status == RenderStatus::Running {
                let (bar, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 4.0), Sense::hover());
                ui.painter().rect_filled(bar, 2.0, t.page);
                let frac = (r.progress as f32 / 100.0).clamp(0.0, 1.0);
                ui.painter().rect_filled(
                    Rect::from_min_size(bar.min, vec2(bar.width() * frac, bar.height())),
                    2.0,
                    t.vif,
                );
                ui.label(texte(etape(r), 11.0, 450.0, t.doux));
            } else if r.status == RenderStatus::Failed {
                if let Some(err) = &r.error {
                    let short: String = err.chars().take(72).collect();
                    ui.label(texte(short, 11.0, 450.0, t.mal));
                }
            }
            ui.add_space(3.0);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_grade_clamping_and_presets() {
        let over = ColorGrade {
            exposure: 9.0,
            contrast: 0.1,
            saturation: 5.0,
            temperature: -3.0,
            tint: 4.0,
            vignette: -1.0,
        }
        .clamped();
        assert_eq!(over.exposure, 2.0);
        assert_eq!(over.contrast, 0.5);
        assert_eq!(over.saturation, 2.0);
        assert_eq!(over.temperature, -1.0);
        assert_eq!(over.tint, 1.0);
        assert_eq!(over.vignette, 0.0);

        assert!(ColorGrade::from_preset(ColorPreset::Neutral).is_neutral());
        let noir = ColorGrade::from_preset(ColorPreset::Noir);
        assert_eq!(noir.saturation, 0.0);
        assert!(noir.contrast > 1.2);
        let warm = ColorGrade::from_preset(ColorPreset::Warm);
        assert!(warm.temperature > 0.0);
        let cinematic = ColorGrade::from_preset(ColorPreset::Cinematic);
        assert!(cinematic.vignette > 0.0);
    }

    #[test]
    fn color_grade_to_mdsl_snippet() {
        let g = ColorGrade {
            exposure: 0.25,
            contrast: 1.2,
            saturation: 0.9,
            temperature: -0.1,
            tint: 0.05,
            vignette: 0.3,
        };
        let snippet = g.to_mdsl_snippet();
        assert!(snippet.starts_with("grade {"));
        assert!(snippet.ends_with('}'));
        assert!(snippet.contains("exposure 0.25"));
        assert!(snippet.contains("contrast 1.20"));
        assert!(snippet.contains("saturation 0.90"));
        assert!(snippet.contains("temperature -0.10"));
        assert!(snippet.contains("tint 0.05"));
        assert!(snippet.contains("vignette 0.30"));
    }

    #[test]
    fn db_to_linear_conversion() {
        assert_eq!(db_to_linear(MIXER_MIN_DB), 0.0);
        assert_eq!(db_to_linear(-60.0), 0.0);
        assert!((db_to_linear(0.0) - 1.0).abs() < 1e-5);
        assert!((db_to_linear(-6.0) - 0.501187).abs() < 1e-4);
        assert!((db_to_linear(6.0) - 1.995262).abs() < 1e-4);
        assert!((db_to_linear(12.0) - db_to_linear(MIXER_MAX_DB)).abs() < 1e-5);
    }

    #[test]
    fn mixer_mute_solo_and_master_attenuation() {
        let mut mixer = AudioMixer::default();
        assert!(mixer.is_audible(MixerTrack::Voice));
        assert!(mixer.is_audible(MixerTrack::Music));
        assert!(mixer.is_audible(MixerTrack::Sfx));

        // Solo Voice silences Music and SFX.
        mixer.toggle_solo(MixerTrack::Voice);
        assert!(mixer.is_audible(MixerTrack::Voice));
        assert!(!mixer.is_audible(MixerTrack::Music));
        assert!(!mixer.is_audible(MixerTrack::Sfx));
        assert_eq!(mixer.effective_linear(MixerTrack::Music), 0.0);

        // Mute overrides solo on the same channel.
        mixer.toggle_mute(MixerTrack::Voice);
        assert!(!mixer.is_audible(MixerTrack::Voice));
        mixer.toggle_mute(MixerTrack::Voice);
        mixer.toggle_solo(MixerTrack::Voice);

        // Master gain scales child tracks, and Master mute silences all.
        mixer.channel_mut(MixerTrack::Master).set_gain_db(-6.0);
        let expected = db_to_linear(-6.0);
        assert!((mixer.effective_linear(MixerTrack::Music) - expected).abs() < 1e-4);

        mixer.toggle_mute(MixerTrack::Master);
        assert!(!mixer.is_audible(MixerTrack::Voice));
        assert_eq!(mixer.effective_linear(MixerTrack::Voice), 0.0);
    }

    #[test]
    fn curve_sampling_endpoints_and_monotonicity() {
        let linear = sample_curve(KeyframeCurve::Linear, 8);
        assert_eq!(linear.len(), 9);
        assert_eq!(linear.first().copied(), Some((0.0, 0.0)));
        assert_eq!(linear.last().copied(), Some((1.0, 1.0)));
        assert!((linear[4].1 - 0.5).abs() < 1e-5);

        let eased = sample_curve(KeyframeCurve::EaseInOut, 8);
        assert_eq!(eased.len(), 9);
        assert_eq!(eased.first().copied(), Some((0.0, 0.0)));
        assert_eq!(eased.last().copied(), Some((1.0, 1.0)));
        assert!(eased[2].1 < 0.25);
        assert!((eased[4].1 - 0.5).abs() < 1e-5);
        assert!(eased[6].1 > 0.75);
        for pair in eased.windows(2) {
            assert!(pair[1].1 >= pair[0].1);
        }
    }

    #[test]
    fn transform_2d_clamping_reset_and_mdsl_props() {
        let mut tr = Transform2D {
            x: 5000.0,
            y: -5000.0,
            scale: 0.01,
            rotate_deg: 720.0,
            opacity: 2.5,
            blur_px: -10.0,
            blend_mode: BlendMode::Screen,
        };
        tr.clamp();
        assert_eq!(tr.x, 1920.0);
        assert_eq!(tr.y, -1080.0);
        assert_eq!(tr.scale, 0.05);
        assert_eq!(tr.rotate_deg, 360.0);
        assert_eq!(tr.opacity, 1.0);
        assert_eq!(tr.blur_px, 0.0);
        assert!(!tr.is_default());

        let props = Transform2D {
            x: 120.5,
            y: -40.0,
            scale: 1.25,
            rotate_deg: 15.0,
            opacity: 0.85,
            blur_px: 6.5,
            blend_mode: BlendMode::Overlay,
        }
        .to_mdsl_props();
        assert_eq!(
            props,
            "x 120.5 y -40.0 scale 1.25 rotate 15.0 opacity 0.85 blur 6.5 blend overlay"
        );

        tr.reset();
        assert_eq!(tr, Transform2D::default());
        assert!(tr.is_default());
    }

    #[test]
    fn mask_spec_clamping_reset_and_mdsl_snippet() {
        let mut mask = MaskSpec {
            shape: MaskShape::Circle,
            invert: true,
            feather_px: 999.0,
        };
        mask.clamp();
        assert_eq!(mask.feather_px, 120.0);
        assert!(!mask.is_default());

        let snippet = MaskSpec {
            shape: MaskShape::Ellipse,
            invert: true,
            feather_px: 12.5,
        }
        .to_mdsl_snippet();
        assert!(snippet.starts_with("mask {"));
        assert!(snippet.ends_with('}'));
        assert!(snippet.contains("shape ellipse"));
        assert!(snippet.contains("invert true"));
        assert!(snippet.contains("feather 12.5px"));

        assert_eq!(
            MaskSpec {
                shape: MaskShape::Rect,
                invert: false,
                feather_px: -4.0,
            }
            .clamped()
            .feather_px,
            0.0
        );

        mask.reset();
        assert_eq!(mask, MaskSpec::default());
        assert!(mask.is_default());
    }

    #[test]
    fn text_animator_clamping_reset_and_mdsl_snippet() {
        let mut anim = TextAnimatorSpec {
            split: TextSplit::Char,
            stagger_ms: 5000,
            preset: TextPreset::Typewriter,
        };
        anim.clamp();
        assert_eq!(anim.stagger_ms, 1000);
        assert!(!anim.is_default());

        let snippet = TextAnimatorSpec {
            split: TextSplit::Word,
            stagger_ms: 75,
            preset: TextPreset::Pop,
        }
        .to_mdsl_snippet();
        assert!(snippet.starts_with("text_anim {"));
        assert!(snippet.ends_with('}'));
        assert!(snippet.contains("split word"));
        assert!(snippet.contains("stagger 75ms"));
        assert!(snippet.contains("preset pop"));

        anim.reset();
        assert_eq!(anim, TextAnimatorSpec::default());
        assert!(anim.is_default());
    }
}

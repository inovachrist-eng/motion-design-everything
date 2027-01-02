//! Procedural 48 kHz SFX synthesizer, parametric recipes, pitch-shifting,
//! round-robin variant families, and named sound catalog ported from `aqui-studio`.

use std::f32::consts::{PI, TAU};
use std::path::Path;

use serde::{Deserialize, Serialize};

/// Canonical sample rate for all synthesized effects.
pub const SR: u32 = 48_000;

/// Alphabet mapping recipe amplitude characters (`'0'` = silence, `'z'` = max).
pub const RECIPE_ALPHABET: &str = "0123456789abcdefghijklmnopqrstuvwxyz";

/// Step size in dB between consecutive characters in `RECIPE_ALPHABET`.
pub const RECIPE_DB_STEP: f32 = 1.5;

/// Metadata for one of the 8 built-in procedural effects.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SfxInfo {
    pub id: &'static str,
    pub label: &'static str,
    /// Lead-in offset in seconds so the perceptual peak lands on the cut.
    pub advance_sec: f32,
}

/// All 8 built-in procedural effects from `effets.js`.
pub const BUILTIN_SFX: &[SfxInfo] = &[
    SfxInfo {
        id: "pop",
        label: "Pop",
        advance_sec: 0.0,
    },
    SfxInfo {
        id: "tic",
        label: "Tic-tic",
        advance_sec: 0.0,
    },
    SfxInfo {
        id: "ding",
        label: "Ding",
        advance_sec: 0.0,
    },
    SfxInfo {
        id: "declic",
        label: "Déclic",
        advance_sec: 0.0,
    },
    SfxInfo {
        id: "souffle",
        label: "Souffle",
        advance_sec: 0.24,
    },
    SfxInfo {
        id: "boum",
        label: "Boum",
        advance_sec: 0.045,
    },
    SfxInfo {
        id: "basse",
        label: "Basse",
        advance_sec: 0.01,
    },
    SfxInfo {
        id: "impact",
        label: "Gros boum",
        advance_sec: 0.02,
    },
];

/// Entry in the curated catalog of 36 named real-world sounds (`BRUITS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NamedSound {
    pub id: &'static str,
    pub description: &'static str,
    pub category: &'static str,
}

/// All 36 curated sounds from `effets.js` grouped by `banque.js` categories.
pub const NAMED_SOUNDS: &[NamedSound] = &[
    NamedSound {
        id: "k-money-register",
        description: "caisse, on encaisse de l'argent",
        category: "argent",
    },
    NamedSound {
        id: "k-money-coins-pour",
        description: "pluie de pièces",
        category: "argent",
    },
    NamedSound {
        id: "k-money-notes",
        description: "billets comptés",
        category: "argent",
    },
    NamedSound {
        id: "k-money-card-tap",
        description: "paiement par carte",
        category: "argent",
    },
    NamedSound {
        id: "k-mechanical-shutter-light",
        description: "photo",
        category: "clics",
    },
    NamedSound {
        id: "k-keyboard-typing-steady-medium",
        description: "clavier",
        category: "ecriture",
    },
    NamedSound {
        id: "k-click-mouse-medium",
        description: "clic de souris",
        category: "clics",
    },
    NamedSound {
        id: "k-notification-message-in-clear",
        description: "message reçu",
        category: "notifications",
    },
    NamedSound {
        id: "k-phone-ring-modern",
        description: "téléphone qui sonne",
        category: "telephone",
    },
    NamedSound {
        id: "k-phone-vibrate-table",
        description: "téléphone qui vibre",
        category: "telephone",
    },
    NamedSound {
        id: "k-notification-success-ding-ding",
        description: "bonne réponse",
        category: "notifications",
    },
    NamedSound {
        id: "k-notification-success-fanfare",
        description: "ta-da, réussite",
        category: "notifications",
    },
    NamedSound {
        id: "k-notification-error-clear",
        description: "erreur",
        category: "notifications",
    },
    NamedSound {
        id: "k-notification-failure-wobble",
        description: "raté, drôle",
        category: "notifications",
    },
    NamedSound {
        id: "k-digital-denied",
        description: "accès refusé",
        category: "digital",
    },
    NamedSound {
        id: "k-digital-glitch-clear",
        description: "bug",
        category: "digital",
    },
    NamedSound {
        id: "k-digital-hacker",
        description: "hacker",
        category: "digital",
    },
    NamedSound {
        id: "k-digital-power-up",
        description: "machine qui s'allume",
        category: "digital",
    },
    NamedSound {
        id: "k-digital-power-down",
        description: "machine qui s'éteint",
        category: "digital",
    },
    NamedSound {
        id: "k-celebration-applause-big",
        description: "applaudissements",
        category: "celebration",
    },
    NamedSound {
        id: "k-celebration-confetti",
        description: "confettis",
        category: "celebration",
    },
    NamedSound {
        id: "k-celebration-fireworks",
        description: "feu d'artifice",
        category: "celebration",
    },
    NamedSound {
        id: "k-time-clock",
        description: "horloge",
        category: "temps",
    },
    NamedSound {
        id: "k-time-alarm",
        description: "réveil",
        category: "temps",
    },
    NamedSound {
        id: "k-time-countdown",
        description: "compte à rebours",
        category: "temps",
    },
    NamedSound {
        id: "k-data-countup-medium",
        description: "chiffre qui monte",
        category: "data",
    },
    NamedSound {
        id: "k-data-chart-reveal",
        description: "graphique",
        category: "data",
    },
    NamedSound {
        id: "k-riser-2s-strong",
        description: "montée de suspense",
        category: "whoosh",
    },
    NamedSound {
        id: "k-cinematic-drum-big",
        description: "tambour, grande annonce",
        category: "impacts",
    },
    NamedSound {
        id: "k-cinematic-thunder-big",
        description: "tonnerre",
        category: "impacts",
    },
    NamedSound {
        id: "k-cinematic-slam-big",
        description: "porte qui claque",
        category: "impacts",
    },
    NamedSound {
        id: "k-appear-poof",
        description: "pouf, disparition",
        category: "pops",
    },
    NamedSound {
        id: "k-shimmer-medium-sparkle",
        description: "magie",
        category: "magie",
    },
    NamedSound {
        id: "k-props-doorbell",
        description: "sonnette",
        category: "objets",
    },
    NamedSound {
        id: "k-props-page-turn",
        description: "page tournée",
        category: "objets",
    },
    NamedSound {
        id: "k-props-splash",
        description: "plouf",
        category: "objets",
    },
];

/// Sound categories whose bank entries tolerate pitch-shifting naturally.
const PITCH_FLEXIBLE_CATEGORIES: &[&str] = &[
    "pops",
    "whoosh",
    "clics",
    "impacts",
    "telephone",
    "ecriture",
    "objets",
];

/// Round-robin variant family mapping from `banque.js`.
pub fn variant_family(name: &str) -> Option<&'static [&'static str]> {
    match name {
        "pop" => Some(&[
            "k-pop-medium-in",
            "k-pop-large-bubble",
            "k-pop-large-in",
            "k-pop-medium-bubble",
            "k-pop-large-out",
            "k-pop-medium-out",
        ]),
        "tic" => Some(&[
            "k-click-tap-firm",
            "k-data-tick",
            "k-click-hover-firm",
            "k-click-tap-medium",
            "k-click-snap-soft",
        ]),
        "ding" => Some(&[
            "k-tone-ding-mid",
            "k-tone-ding-high",
            "k-notification-success-bubble",
            "k-tone-ding-low",
        ]),
        "declic" => Some(&[
            "k-mechanical-shutter-light",
            "k-click-mouse-firm",
            "k-foley-card-slide",
            "k-click-button-firm",
        ]),
        "souffle" => Some(&[
            "k-whoosh-fast-medium",
            "k-swish-medium",
            "k-whoosh-medium-medium",
            "k-swish-hard",
            "k-whoosh-fast-hard",
        ]),
        "boum" => Some(&[
            "k-boom-hit-strong",
            "k-impact-heavy-firm",
            "k-boom-hit-medium",
            "k-impact-deep-firm",
        ]),
        "basse" => Some(&[
            "k-bass-808-short",
            "k-bass-sub-drop-short",
            "k-bass-808-medium",
            "k-boom-drop-medium",
        ]),
        "impact" => Some(&[
            "k-cinematic-slam-big",
            "k-cinematic-drum-big",
            "k-cinematic-metal-big",
            "k-cinematic-thunder-big",
        ]),
        _ => None,
    }
}

/// Number of variants available for a sound family (1 if not a family).
pub fn variant_count(name: &str) -> usize {
    variant_family(name).map_or(1, |f| f.len())
}

/// Picks the `index`-th round-robin variant for a family, or returns `name`.
pub fn pick_variant(name: &str, index: usize) -> &str {
    match variant_family(name) {
        Some(f) if !f.is_empty() => f[index % f.len()],
        _ => name,
    }
}

/// Returns whether a sound name tolerates pitch shifting without sounding off-key.
pub fn is_pitch_flexible(name: &str) -> bool {
    if let Some(entry) = NAMED_SOUNDS.iter().find(|s| s.id == name) {
        return PITCH_FLEXIBLE_CATEGORIES.contains(&entry.category);
    }
    true
}

/// Look up metadata for one of the 8 built-in procedural SFX.
pub fn sfx_info(name: &str) -> Option<&'static SfxInfo> {
    BUILTIN_SFX.iter().find(|s| s.id == name)
}

/// Deterministic LCG matching JavaScript `Math.imul(g, 1664525) + 1013904223 >>> 0`.
struct Lcg {
    state: u32,
}

impl Lcg {
    fn new(seed: u32) -> Self {
        Self { state: seed }
    }

    fn next(&mut self) -> f32 {
        self.state = self
            .state
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        (self.state as f32) / 2_147_483_648.0 - 1.0
    }
}

/// Sine phase accumulator oscillator.
struct SineOsc {
    phase: f32,
}

impl SineOsc {
    fn new() -> Self {
        Self { phase: 0.0 }
    }

    fn next(&mut self, freq_hz: f32) -> f32 {
        self.phase += TAU * freq_hz / SR as f32;
        self.phase.sin()
    }
}

/// State-variable bandpass noise filter matching `bande()` in `effets.js`.
struct BandNoise {
    rng: Lcg,
    band: f32,
    low: f32,
}

impl BandNoise {
    fn new(seed: u32) -> Self {
        Self {
            rng: Lcg::new(seed),
            band: 0.0,
            low: 0.0,
        }
    }

    fn next(&mut self, freq_hz: f32, q: f32) -> f32 {
        let clamped_f = freq_hz.min(SR as f32 / 6.5);
        let k = 2.0 * (PI * clamped_f / SR as f32).sin();
        let high = self.rng.next() - self.low - q * self.band;
        self.band += k * high;
        self.low += k * self.band;
        self.band
    }
}

#[inline]
fn arrivee(t: f32, d: f32) -> f32 {
    if t < d {
        (PI * 0.5 * t / d).sin().powi(2)
    } else {
        1.0
    }
}

#[inline]
fn chute(t: f32, a: f32, tau: f32) -> f32 {
    if t < a {
        1.0
    } else {
        (-(t - a) / tau).exp()
    }
}

fn build_buffer(duration_sec: f32, peak: f32, mut f: impl FnMut(f32) -> f32) -> Vec<f32> {
    let n = (duration_sec * SR as f32).round() as usize;
    let mut x = vec![0.0f32; n];
    for (i, sample) in x.iter_mut().enumerate() {
        *sample = f(i as f32 / SR as f32);
    }
    let fade_len = n.min((0.02 * SR as f32).round() as usize);
    for i in 0..fade_len {
        x[n - 1 - i] *= i as f32 / fade_len as f32;
    }
    let mut max_abs = 1e-9f32;
    for &v in &x {
        max_abs = max_abs.max(v.abs());
    }
    let gain = peak / max_abs;
    for v in &mut x {
        *v *= gain;
    }
    x
}

/// Synthesize one of the 8 built-in procedural effects at 48 kHz mono.
pub fn render_sfx(name: &str) -> Option<Vec<f32>> {
    let buf = match name {
        "pop" => {
            let mut s = SineOsc::new();
            let mut n = BandNoise::new(3);
            build_buffer(0.11, 0.5, |t| {
                s.next(520.0 + 1500.0 * (-t / 0.011).exp()) * arrivee(t, 0.001) * (-t / 0.02).exp()
                    + n.next(3200.0, 0.8) * 0.35 * (-t / 0.004).exp()
            })
        }
        "tic" => {
            let mut n = BandNoise::new(5);
            let mut a = SineOsc::new();
            let mut b = SineOsc::new();
            let c = |t: f32| {
                if t < 0.0 {
                    0.0
                } else {
                    (t / 0.0004).min(1.0) * (-t / 0.0035).exp()
                }
            };
            build_buffer(0.13, 0.4, |t| {
                let e = c(t) + 0.8 * c(t - 0.068);
                (n.next(5600.0, 0.6) * 1.4 + a.next(4700.0) + 0.4 * b.next(1900.0)) * e
            })
        }
        "boum" => {
            let mut s = SineOsc::new();
            let mut c = SineOsc::new();
            let mut g = BandNoise::new(7);
            let mut a = BandNoise::new(9);
            build_buffer(0.6, 0.85, |t| {
                let e = arrivee(t, 0.04);
                let body =
                    1.6 * s.next(48.0 + 80.0 * (-t / 0.03).exp()) * e * chute(t, 0.045, 0.09)
                        + 0.7 * c.next(96.0 + 40.0 * (-t / 0.02).exp()) * e * chute(t, 0.045, 0.06)
                        + g.next(420.0, 0.7) * 0.6 * e * chute(t, 0.045, 0.03);
                body.tanh()
                    + a.next(7000.0, 1.1)
                        * 0.32
                        * e
                        * (0.7 * chute(t, 0.045, 0.05) + 0.3 * chute(t, 0.045, 0.16))
            })
        }
        "souffle" => {
            let mut n = BandNoise::new(11);
            build_buffer(0.55, 0.42, |t| {
                let k = t / 0.55;
                let f = 500.0 + 4200.0 * (PI * (k * 1.15).min(1.0)).sin().powi(2);
                n.next(f, 0.5) * (PI * k).sin().powf(2.4)
            })
        }
        "basse" => {
            let mut s = SineOsc::new();
            build_buffer(0.55, 0.75, |t| {
                (2.4 * s.next(46.0 + 38.0 * (-t / 0.05).exp())).tanh()
                    * arrivee(t, 0.004)
                    * (-t / 0.15).exp()
            })
        }
        "impact" => {
            let mut s = SineOsc::new();
            let mut g = BandNoise::new(13);
            let mut a = BandNoise::new(17);
            build_buffer(1.9, 0.9, |t| {
                (2.0 * s.next(38.0 + 60.0 * (-t / 0.06).exp())).tanh()
                    * arrivee(t, 0.01)
                    * (-t / 0.42).exp()
                    + g.next(180.0, 0.7) * 0.5 * (-t / 0.2).exp()
                    + a.next(600.0 + 3400.0 * (-t / 0.35).exp(), 0.6)
                        * 0.5
                        * arrivee(t, 0.05)
                        * (-t / 0.3).exp()
            })
        }
        "ding" => {
            let mut a = SineOsc::new();
            let mut b = SineOsc::new();
            let mut c = SineOsc::new();
            build_buffer(0.9, 0.34, |t| {
                (a.next(1568.0) + 0.55 * b.next(2349.0) + 0.2 * c.next(4698.0))
                    * arrivee(t, 0.002)
                    * (-t / 0.2).exp()
            })
        }
        "declic" => {
            let mut n = BandNoise::new(19);
            let c = |t: f32| if t < 0.0 { 0.0 } else { (-t / 0.008).exp() };
            build_buffer(0.17, 0.42, |t| {
                n.next(3000.0, 1.0) * (c(t) + 0.75 * c(t - 0.075))
                    + n.next(900.0, 1.0) * 0.6 * c(t - 0.075)
            })
        }
        _ => return None,
    };
    Some(buf)
}

/// Result of rendering a pitch-shifted SFX with adjusted lead-in advance.
#[derive(Debug, Clone)]
pub struct RenderedSfx {
    pub samples: Vec<f32>,
    pub advance_sec: f32,
}

/// Render a built-in SFX with linear resampling pitch-shift (`pitch > 1.0` = higher).
pub fn render_sfx_pitched(name: &str, pitch: f32) -> Option<RenderedSfx> {
    let base = render_sfx(name)?;
    let base_adv = sfx_info(name).map_or(0.0, |i| i.advance_sec);
    let tone = if pitch.is_finite() && pitch > 0.0 {
        pitch
    } else {
        1.0
    };
    if (tone - 1.0).abs() < 1e-6 || base.len() < 2 {
        return Some(RenderedSfx {
            samples: base,
            advance_sec: base_adv,
        });
    }
    let out_len = (((base.len() - 1) as f32) / tone).floor() as usize;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let pos = i as f32 * tone;
        let idx = pos.floor() as usize;
        let frac = pos - idx as f32;
        let s0 = base[idx];
        let s1 = base.get(idx + 1).copied().unwrap_or(0.0);
        out.push(s0 + (s1 - s0) * frac);
    }
    Some(RenderedSfx {
        samples: out,
        advance_sec: base_adv / tone,
    })
}

/// One voice line in a parametric `SoundRecipe`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecipeLine {
    pub is_noise: bool,
    pub freqs: Vec<f32>,
    pub levels: String,
}

/// Compact parametric sound recipe ported from `effets.js`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SoundRecipe {
    pub duration_sec: f32,
    pub peak: f32,
    pub advance_sec: f32,
    pub lines: Vec<RecipeLine>,
}

fn clamp_round(val: f32, min: f32, max: f32, scale: f32) -> f32 {
    let v = if val.is_finite() {
        val.clamp(min, max)
    } else {
        min
    };
    (v * scale).round() / scale
}

fn is_valid_levels(s: &str) -> bool {
    let len = s.len();
    if !(4..=64).contains(&len) {
        return false;
    }
    let all_alpha_num = s
        .bytes()
        .all(|b| b.is_ascii_digit() || b.is_ascii_lowercase());
    let has_nonzero = s
        .bytes()
        .any(|b| (b'1'..=b'9').contains(&b) || b.is_ascii_lowercase());
    all_alpha_num && has_nonzero
}

fn level_index(c: char) -> usize {
    RECIPE_ALPHABET.find(c).unwrap_or(0)
}

/// Validates and clamps a `SoundRecipe`, returning `None` if no valid lines remain.
pub fn sanitize_recipe(recipe: &SoundRecipe) -> Option<SoundRecipe> {
    let lines: Vec<RecipeLine> = recipe
        .lines
        .iter()
        .filter(|l| !l.freqs.is_empty() && is_valid_levels(&l.levels))
        .take(14)
        .map(|l| RecipeLine {
            is_noise: l.is_noise,
            freqs: l
                .freqs
                .iter()
                .take(16)
                .map(|&f| clamp_round(f, 30.0, 17_000.0, 1.0))
                .collect(),
            levels: l.levels.clone(),
        })
        .collect();
    if lines.is_empty() {
        return None;
    }
    Some(SoundRecipe {
        duration_sec: clamp_round(recipe.duration_sec, 0.04, 2.4, 1000.0),
        peak: clamp_round(recipe.peak, 0.2, 0.9, 100.0),
        advance_sec: clamp_round(recipe.advance_sec, 0.0, 1.4, 1000.0),
        lines,
    })
}

/// Synthesizes a sanitized `SoundRecipe` at 48 kHz mono.
pub fn render_recipe(recipe: &SoundRecipe) -> Vec<f32> {
    let n = (recipe.duration_sec * SR as f32).round() as usize;
    if n == 0 {
        return Vec::new();
    }
    let mut out = vec![0.0f32; n];
    for (i, line) in recipe.lines.iter().enumerate() {
        if line.freqs.is_empty() || line.levels.is_empty() {
            continue;
        }
        let n_steps = line.levels.len();
        let env: Vec<f32> = line
            .levels
            .chars()
            .map(|c| {
                let v = level_index(c);
                if v == 0 {
                    0.0
                } else {
                    10.0f32.powf((v as f32 - 35.0) * RECIPE_DB_STEP / 20.0)
                }
            })
            .collect();
        let h_len = line.freqs.len();
        let mut b1 = BandNoise::new(31 + (i as u32) * 7);
        let mut b2 = BandNoise::new(977 + (i as u32) * 13);
        let f0 = line.freqs[0];
        let gain = (1.6 * (6000.0 / f0.max(1.0)).sqrt()).min(10.0);
        let mut phase = 0.0f32;
        let mut smooth = 0.0f32;

        for (k, sample) in out.iter_mut().enumerate() {
            let p = (k as f32 / n as f32) * n_steps as f32 - 0.5;
            let j = p.floor();
            let u = p - j;
            let j0 = (j.max(0.0) as usize).min(n_steps - 1);
            let j1 = ((j + 1.0).max(0.0) as usize).min(n_steps - 1);
            let e = env[j0] * (1.0 - u) + env[j1] * u;
            if line.is_noise {
                *sample += (b1.next(f0, 0.4) + b2.next(f0 * 1.12, 0.4)) * gain * e;
                continue;
            }
            let q = ((k as f32 / n as f32) * h_len as f32).min((h_len - 1) as f32);
            let a = q.floor() as usize;
            let frac = q - a as f32;
            let f_next = line.freqs.get(a + 1).copied().unwrap_or(line.freqs[a]);
            let f = line.freqs[a] + (f_next - line.freqs[a]) * frac;
            phase += TAU * f / SR as f32;
            smooth += (e - smooth) * 0.02;
            *sample += phase.sin() * smooth;
        }
    }
    let fade_len = n.min(480);
    for i in 0..fade_len {
        out[n - 1 - i] *= i as f32 / fade_len as f32;
    }
    let mut max_abs = 1e-9f32;
    for &v in &out {
        max_abs = max_abs.max(v.abs());
    }
    let scale = recipe.peak / max_abs;
    for v in &mut out {
        *v *= scale;
    }
    out
}

/// Automatically derives a short French descriptive name from a recipe's acoustics.
pub fn auto_name_recipe(recipe: &SoundRecipe) -> String {
    let mut best_score = i32::MIN;
    let mut best_noise = false;
    let mut best_h = 0.0f32;
    let mut best_pos = 0.0f32;
    let mut clair = false;

    for line in &recipe.lines {
        if line.freqs.is_empty() || line.levels.is_empty() {
            continue;
        }
        let vals: Vec<usize> = line.levels.chars().map(level_index).collect();
        let (max_idx, &max_val) = vals
            .iter()
            .enumerate()
            .max_by_key(|(_, &v)| v)
            .unwrap_or((0, &0));
        let h0 = line.freqs[0];
        if h0 > 6000.0 && max_val > 24 {
            clair = true;
        }
        let score = max_val as i32 + if h0 < 300.0 { -2 } else { 0 };
        if score > best_score {
            best_score = score;
            best_noise = line.is_noise;
            best_h = h0;
            best_pos = max_idx as f32 / vals.len() as f32;
        }
    }

    let d = recipe.duration_sec;
    let (noun, fem) = if best_pos > 0.55 && d > 0.35 {
        ("Montée", true)
    } else if best_h < 300.0 {
        if d > 0.9 {
            ("Impact", false)
        } else {
            ("Boum", false)
        }
    } else if !best_noise {
        if d > 0.4 {
            ("Cloche", true)
        } else if best_h > 2600.0 {
            ("Bip", false)
        } else {
            ("Pop", false)
        }
    } else if d > 0.18 {
        if best_pos > 0.2 {
            ("Souffle", false)
        } else {
            ("Claque", true)
        }
    } else {
        ("Clic", false)
    };

    let adj = if d < 0.13 {
        if fem {
            "sèche"
        } else {
            "sec"
        }
    } else if d > 0.7 {
        if fem {
            "longue"
        } else {
            "long"
        }
    } else if clair {
        if fem {
            "claire"
        } else {
            "clair"
        }
    } else if fem {
        "douce"
    } else {
        "doux"
    };

    format!("{noun} {adj}")
}

/// Computes cosine similarity `[0.0, 1.0]` between two recipes without synthesizing audio.
pub fn recipe_similarity(a: &SoundRecipe, b: &SoundRecipe) -> f32 {
    let plan = |r: &SoundRecipe| {
        let mut grid = [0.0f32; 9 * 40];
        if r.duration_sec <= 0.0 {
            return grid;
        }
        for line in &r.lines {
            if line.freqs.is_empty() || line.levels.is_empty() {
                continue;
            }
            let bytes = line.levels.as_bytes();
            for i in 0..40usize {
                let t = (i as f32 * 0.02) / r.duration_sec;
                if t >= 1.0 {
                    break;
                }
                let li = ((t * bytes.len() as f32).floor() as usize).min(bytes.len() - 1);
                let fi = ((t * line.freqs.len() as f32).floor() as usize).min(line.freqs.len() - 1);
                let v = level_index(bytes[li] as char) as i32;
                let band = (line.freqs[fi] / 60.0).max(1e-3).log2().round() as i32;
                let b_idx = band.clamp(0, 8) as usize;
                let key = b_idx * 40 + i;
                let energy = (v - 8).max(0) as f32;
                if energy > grid[key] {
                    grid[key] = energy;
                }
            }
        }
        grid
    };

    let x = plan(a);
    let y = plan(b);
    let mut dot = 0.0f32;
    let mut u = 0.0f32;
    let mut w = 0.0f32;
    for i in 0..x.len() {
        dot += x[i] * y[i];
        u += x[i] * x[i];
        w += y[i] * y[i];
    }
    dot / (u * w + 1e-9).sqrt()
}

fn to_base36(mut n: u32) -> String {
    if n == 0 {
        return "0".to_string();
    }
    const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut out = Vec::new();
    while n > 0 {
        out.push(DIGITS[(n % 36) as usize] as char);
        n /= 36;
    }
    out.into_iter().rev().collect()
}

/// Deterministic fingerprint matching `empreinteDe(t, x)` in `effets.js`.
pub fn recipe_fingerprint(prefix: &str, recipe: &SoundRecipe) -> String {
    let serialized = serde_json::to_string(recipe).unwrap_or_default();
    let mut a: u32 = 2_166_136_261;
    let mut b: u32 = 5_381;
    for ch in serialized.encode_utf16() {
        a = (a ^ ch as u32).wrapping_mul(16_777_619);
        b = b.wrapping_mul(33) ^ ch as u32;
    }
    format!("{prefix}{}{}", to_base36(a), to_base36(b))
}

/// Write a mono 48 kHz f32 SFX buffer as a 16-bit PCM WAV file.
pub fn write_sfx_wav(path: &Path, samples: &[f32]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create directory {}: {e}", parent.display()))?;
        }
    }
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: SR,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(path, spec)
        .map_err(|e| format!("failed to create WAV {}: {e}", path.display()))?;
    for &s in samples {
        let clamped = s.clamp(-1.0, 1.0);
        let q = (clamped * i16::MAX as f32).round() as i16;
        writer
            .write_sample(q)
            .map_err(|e| format!("failed to write WAV sample: {e}"))?;
    }
    writer
        .finalize()
        .map_err(|e| format!("failed to finalize WAV: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_all_eight_builtin_effects_at_48khz() {
        for info in BUILTIN_SFX {
            let samples = render_sfx(info.id).expect("effect must synthesize");
            assert!(
                !samples.is_empty(),
                "effect {} must produce samples",
                info.id
            );
            let peak = samples.iter().fold(0.0f32, |m, &s| m.max(s.abs()));
            assert!(
                peak > 0.25 && peak <= 1.0,
                "effect {} unexpected peak {peak}",
                info.id
            );
            assert!(
                samples.iter().all(|s| s.is_finite()),
                "effect {} contains NaN/inf",
                info.id
            );
        }
        assert_eq!(sfx_info("souffle").unwrap().advance_sec, 0.24);
        assert_eq!(sfx_info("boum").unwrap().advance_sec, 0.045);
        assert!(render_sfx("inexistant").is_none());
    }

    #[test]
    fn pitch_shift_scales_length_and_advance() {
        let base = render_sfx_pitched("souffle", 1.0).unwrap();
        let high = render_sfx_pitched("souffle", 1.5).unwrap();
        assert!(high.samples.len() < base.samples.len());
        assert!((high.advance_sec - base.advance_sec / 1.5).abs() < 1e-4);
    }

    #[test]
    fn recipe_sanitize_render_similarity_name_and_fingerprint() {
        let raw = SoundRecipe {
            duration_sec: 0.25,
            peak: 0.65,
            advance_sec: 0.02,
            lines: vec![RecipeLine {
                is_noise: false,
                freqs: vec![600.0, 1200.0],
                levels: "8kvzqg84".to_string(),
            }],
        };
        let clean = sanitize_recipe(&raw).expect("recipe should sanitize");
        let audio = render_recipe(&clean);
        assert_eq!(audio.len(), (0.25 * SR as f32) as usize);
        let sim = recipe_similarity(&clean, &clean);
        assert!(sim > 0.99, "self-similarity must be ~1.0, got {sim}");
        let name = auto_name_recipe(&clean);
        assert!(!name.is_empty());
        let fp = recipe_fingerprint("r", &clean);
        assert!(fp.starts_with('r'));
        assert!(fp.len() > 4);
    }

    #[test]
    fn catalog_has_36_named_sounds_and_round_robin_families() {
        assert_eq!(NAMED_SOUNDS.len(), 36);
        assert_eq!(variant_count("pop"), 6);
        assert_eq!(pick_variant("pop", 0), pick_variant("pop", 6));
        assert_ne!(pick_variant("pop", 0), pick_variant("pop", 1));
        assert!(is_pitch_flexible("k-appear-poof"));
        assert!(!is_pitch_flexible("k-notification-success-fanfare"));
    }
}

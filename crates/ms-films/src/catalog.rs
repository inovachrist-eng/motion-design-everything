//! Curated built-in studio assets catalog: fonts, physical PBR materials,
//! HDRI lighting setups, CC0 audio metadata, and Atelier thumbnail strip planning.

use serde::{Deserialize, Serialize};

/// A curated font pairing preset for motion typography.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FontPreset {
    pub id: String,
    pub family: String,
    pub weights: Vec<u16>,
    /// One of `"display"`, `"sans"`, `"serif"`, or `"mono"`.
    pub category: String,
    pub pairing_hint: String,
}

/// A physical PBR material preset usable directly in MDSL 3D scenes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PbrPreset {
    pub id: String,
    pub name: String,
    pub base_color: String,
    pub metallic: f32,
    pub roughness: f32,
    pub ior: f32,
    pub clearcoat: f32,
    pub emissive: String,
    pub mdsl_snippet: String,
}

/// An HDRI lighting mood preset usable directly in MDSL 3D scenes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HdriPreset {
    pub id: String,
    pub name: String,
    pub mood: String,
    pub key_color: String,
    pub fill_color: String,
    pub exposure: f32,
    pub mdsl_snippet: String,
}

/// Metadata entry for a curated CC0 SFX cue or WAV stem.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AudioPreset {
    pub id: String,
    pub category: String,
    pub bpm: Option<u16>,
    pub key: Option<String>,
    pub duration_sec: f32,
    pub license: String,
}

/// Complete built-in curated catalog returned by [`StudioCatalog::builtin`].
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StudioCatalog {
    pub fonts: Vec<FontPreset>,
    pub pbr: Vec<PbrPreset>,
    pub hdri: Vec<HdriPreset>,
    pub audio: Vec<AudioPreset>,
}

fn contains_ci(haystack: &str, needle: &str) -> bool {
    haystack.to_ascii_lowercase().contains(needle)
}

impl StudioCatalog {
    /// Returns the built-in curated catalog of fonts, PBR materials, HDRI setups, and CC0 audio.
    pub fn builtin() -> Self {
        Self {
            fonts: builtin_fonts(),
            pbr: builtin_pbr(),
            hdri: builtin_hdri(),
            audio: builtin_audio(),
        }
    }

    /// Returns a filtered copy keeping only items from the given kind
    /// (`"fonts"`, `"pbr"`, `"hdri"`, or `"audio"`).
    /// Case-insensitive; an empty string returns the full catalog.
    pub fn filter_kind(&self, kind: &str) -> Self {
        match kind.trim().to_ascii_lowercase().as_str() {
            "" => self.clone(),
            "fonts" => Self {
                fonts: self.fonts.clone(),
                ..Self::default()
            },
            "pbr" => Self {
                pbr: self.pbr.clone(),
                ..Self::default()
            },
            "hdri" => Self {
                hdri: self.hdri.clone(),
                ..Self::default()
            },
            "audio" => Self {
                audio: self.audio.clone(),
                ..Self::default()
            },
            _ => Self::default(),
        }
    }

    /// Returns a filtered copy containing only entries matching `query`
    /// (case-insensitive substring match across IDs, names, categories, moods, and hints).
    pub fn search(&self, query: &str) -> Self {
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return self.clone();
        }
        Self {
            fonts: self
                .fonts
                .iter()
                .filter(|f| {
                    contains_ci(&f.id, &q)
                        || contains_ci(&f.family, &q)
                        || contains_ci(&f.category, &q)
                        || contains_ci(&f.pairing_hint, &q)
                })
                .cloned()
                .collect(),
            pbr: self
                .pbr
                .iter()
                .filter(|p| {
                    contains_ci(&p.id, &q)
                        || contains_ci(&p.name, &q)
                        || contains_ci(&p.base_color, &q)
                        || contains_ci(&p.mdsl_snippet, &q)
                })
                .cloned()
                .collect(),
            hdri: self
                .hdri
                .iter()
                .filter(|h| {
                    contains_ci(&h.id, &q)
                        || contains_ci(&h.name, &q)
                        || contains_ci(&h.mood, &q)
                        || contains_ci(&h.mdsl_snippet, &q)
                })
                .cloned()
                .collect(),
            audio: self
                .audio
                .iter()
                .filter(|a| {
                    contains_ci(&a.id, &q)
                        || contains_ci(&a.category, &q)
                        || a.key.as_deref().is_some_and(|k| contains_ci(k, &q))
                        || contains_ci(&a.license, &q)
                })
                .cloned()
                .collect(),
        }
    }

    /// Returns the total number of entries across all four collections.
    pub fn len(&self) -> usize {
        self.fonts.len() + self.pbr.len() + self.hdri.len() + self.audio.len()
    }

    /// Returns `true` when all four collections are empty.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Plans evenly spaced, interior timestamps (in seconds) for a multi-frame
/// Atelier thumbnail strip, avoiding exact start/end fade frames.
///
/// Returns an empty vector if `duration_sec <= 0.0`, non-finite, or `count == 0`.
pub fn thumbnail_timestamps(duration_sec: f32, count: usize) -> Vec<f32> {
    if !duration_sec.is_finite() || duration_sec <= 0.0 || count == 0 {
        return Vec::new();
    }
    if count == 1 {
        return vec![duration_sec * 0.5];
    }
    let n = count as f32;
    (0..count)
        .map(|i| duration_sec * (i as f32 + 0.5) / n)
        .collect()
}

fn font(id: &str, family: &str, weights: &[u16], category: &str, pairing_hint: &str) -> FontPreset {
    FontPreset {
        id: id.into(),
        family: family.into(),
        weights: weights.to_vec(),
        category: category.into(),
        pairing_hint: pairing_hint.into(),
    }
}

fn builtin_fonts() -> Vec<FontPreset> {
    vec![
        font(
            "inter",
            "Inter",
            &[400, 500, 600, 700, 800],
            "sans",
            "Pair with JetBrains Mono for technical explainers or Playfair Display for editorial contrast.",
        ),
        font(
            "space-grotesk",
            "Space Grotesk",
            &[400, 500, 600, 700],
            "display",
            "Pair with Inter body text and IBM Plex Mono captions for dark studio 3D films.",
        ),
        font(
            "syne",
            "Syne",
            &[500, 600, 700, 800],
            "display",
            "Pair with DM Sans for avant-garde product reveals and kinetic posters.",
        ),
        font(
            "bricolage-grotesque",
            "Bricolage Grotesque",
            &[400, 600, 700, 800],
            "display",
            "Pair with Instrument Sans for playful yet crisp brand storytelling.",
        ),
        font(
            "bebas-neue",
            "Bebas Neue",
            &[400],
            "display",
            "Pair with Source Sans 3 for high-impact condensed title cards and trailers.",
        ),
        font(
            "plus-jakarta-sans",
            "Plus Jakarta Sans",
            &[400, 500, 600, 700, 800],
            "sans",
            "Pair with Newsreader serif accents for refined keynote presentations.",
        ),
        font(
            "dm-sans",
            "DM Sans",
            &[400, 500, 700],
            "sans",
            "Pair with Fraunces or Syne for modern startup launch films.",
        ),
        font(
            "ibm-plex-sans",
            "IBM Plex Sans",
            &[400, 500, 600, 700],
            "sans",
            "Pair with IBM Plex Mono for engineering demos and architecture walkthroughs.",
        ),
        font(
            "manrope",
            "Manrope",
            &[400, 500, 600, 700, 800],
            "sans",
            "Pair with JetBrains Mono for clean data visualizations and SaaS promos.",
        ),
        font(
            "instrument-serif",
            "Instrument Serif",
            &[400],
            "serif",
            "Pair with Inter or Instrument Sans for luxury editorial motion graphics.",
        ),
        font(
            "playfair-display",
            "Playfair Display",
            &[400, 600, 700, 800],
            "serif",
            "Pair with DM Sans for documentary chapter cards and timeless headlines.",
        ),
        font(
            "fraunces",
            "Fraunces",
            &[400, 600, 700, 800],
            "serif",
            "Pair with Plus Jakarta Sans for warm documentary and craft brand films.",
        ),
        font(
            "cormorant-garamond",
            "Cormorant Garamond",
            &[400, 500, 600, 700],
            "serif",
            "Pair with Inter light tracking for museum-grade title sequences.",
        ),
        font(
            "jetbrains-mono",
            "JetBrains Mono",
            &[400, 500, 600, 700],
            "mono",
            "Pair with Space Grotesk or Inter for terminal scenes and numeric counters.",
        ),
        font(
            "ibm-plex-mono",
            "IBM Plex Mono",
            &[400, 500, 600, 700],
            "mono",
            "Pair with IBM Plex Sans for telemetry overlays, timestamps, and code diffs.",
        ),
        font(
            "fira-code",
            "Fira Code",
            &[400, 500, 600, 700],
            "mono",
            "Pair with Manrope for developer tutorials and ligand-style code animations.",
        ),
    ]
}

#[allow(clippy::too_many_arguments)]
fn pbr(
    id: &str,
    name: &str,
    base_color: &str,
    metallic: f32,
    roughness: f32,
    ior: f32,
    clearcoat: f32,
    emissive: &str,
    mdsl_snippet: &str,
) -> PbrPreset {
    PbrPreset {
        id: id.into(),
        name: name.into(),
        base_color: base_color.into(),
        metallic,
        roughness,
        ior,
        clearcoat,
        emissive: emissive.into(),
        mdsl_snippet: mdsl_snippet.into(),
    }
}

fn builtin_pbr() -> Vec<PbrPreset> {
    vec![
        pbr(
            "brushed-aluminum",
            "Brushed Aluminum",
            "#c9ced4",
            1.0,
            0.28,
            1.5,
            0.0,
            "#000000",
            "material brushed-aluminum color #c9ced4 metallic 1.0 roughness 0.28 ior 1.5",
        ),
        pbr(
            "anodized-graphite",
            "Anodized Graphite",
            "#2a2d33",
            0.85,
            0.34,
            1.5,
            0.2,
            "#000000",
            "material anodized-graphite color #2a2d33 metallic 0.85 roughness 0.34 clearcoat 0.2",
        ),
        pbr(
            "polished-gold",
            "Polished Gold",
            "#f2c14e",
            1.0,
            0.12,
            1.5,
            0.0,
            "#000000",
            "material polished-gold color #f2c14e metallic 1.0 roughness 0.12 ior 1.5",
        ),
        pbr(
            "brushed-copper",
            "Brushed Copper",
            "#c87551",
            1.0,
            0.30,
            1.5,
            0.0,
            "#000000",
            "material brushed-copper color #c87551 metallic 1.0 roughness 0.30 ior 1.5",
        ),
        pbr(
            "matte-ceramic-white",
            "Matte Ceramic White",
            "#ebeae6",
            0.0,
            0.55,
            1.52,
            0.15,
            "#000000",
            "material matte-ceramic-white color #ebeae6 metallic 0.0 roughness 0.55 ior 1.52 clearcoat 0.15",
        ),
        pbr(
            "glossy-obsidian",
            "Glossy Obsidian",
            "#0f1115",
            0.05,
            0.08,
            1.55,
            1.0,
            "#000000",
            "material glossy-obsidian color #0f1115 metallic 0.05 roughness 0.08 ior 1.55 clearcoat 1.0",
        ),
        pbr(
            "frosted-glass",
            "Frosted Glass",
            "#dfe8f0",
            0.0,
            0.35,
            1.50,
            0.4,
            "#000000",
            "material frosted-glass color #dfe8f0 metallic 0.0 roughness 0.35 ior 1.50 clearcoat 0.4",
        ),
        pbr(
            "clear-crystal",
            "Clear Crystal",
            "#f5f9ff",
            0.0,
            0.02,
            1.54,
            1.0,
            "#000000",
            "material clear-crystal color #f5f9ff metallic 0.0 roughness 0.02 ior 1.54 clearcoat 1.0",
        ),
        pbr(
            "soft-silicone-coral",
            "Soft Silicone Coral",
            "#e86f51",
            0.0,
            0.72,
            1.42,
            0.0,
            "#000000",
            "material soft-silicone-coral color #e86f51 metallic 0.0 roughness 0.72 ior 1.42",
        ),
        pbr(
            "car-paint-cobalt",
            "Car Paint Cobalt",
            "#1d4ed8",
            0.65,
            0.22,
            1.50,
            1.0,
            "#000000",
            "material car-paint-cobalt color #1d4ed8 metallic 0.65 roughness 0.22 clearcoat 1.0",
        ),
        pbr(
            "warm-walnut",
            "Warm Walnut",
            "#5c3d2e",
            0.0,
            0.68,
            1.48,
            0.1,
            "#000000",
            "material warm-walnut color #5c3d2e metallic 0.0 roughness 0.68 ior 1.48 clearcoat 0.1",
        ),
        pbr(
            "architectural-concrete",
            "Architectural Concrete",
            "#8c8f91",
            0.0,
            0.88,
            1.46,
            0.0,
            "#000000",
            "material architectural-concrete color #8c8f91 metallic 0.0 roughness 0.88 ior 1.46",
        ),
        pbr(
            "velvet-charcoal",
            "Velvet Charcoal",
            "#23252a",
            0.0,
            0.94,
            1.40,
            0.0,
            "#000000",
            "material velvet-charcoal color #23252a metallic 0.0 roughness 0.94 ior 1.40",
        ),
        pbr(
            "emissive-cyan-neon",
            "Emissive Cyan Neon",
            "#18d8f0",
            0.0,
            0.20,
            1.49,
            0.5,
            "#22d3ee",
            "material emissive-cyan-neon color #18d8f0 roughness 0.20 clearcoat 0.5 emissive #22d3ee",
        ),
        pbr(
            "emissive-amber-filament",
            "Emissive Amber Filament",
            "#f59e0b",
            0.0,
            0.25,
            1.49,
            0.3,
            "#fbbf24",
            "material emissive-amber-filament color #f59e0b roughness 0.25 clearcoat 0.3 emissive #fbbf24",
        ),
    ]
}

fn hdri(
    id: &str,
    name: &str,
    mood: &str,
    key_color: &str,
    fill_color: &str,
    exposure: f32,
    mdsl_snippet: &str,
) -> HdriPreset {
    HdriPreset {
        id: id.into(),
        name: name.into(),
        mood: mood.into(),
        key_color: key_color.into(),
        fill_color: fill_color.into(),
        exposure,
        mdsl_snippet: mdsl_snippet.into(),
    }
}

fn builtin_hdri() -> Vec<HdriPreset> {
    vec![
        hdri(
            "studio-softbox",
            "Studio Softbox",
            "clean neutral product key",
            "#fff6eb",
            "#c7d9f2",
            1.0,
            "hdri studio-softbox exposure 1.0 key #fff6eb fill #c7d9f2",
        ),
        hdri(
            "dark-keynote",
            "Dark Keynote",
            "dramatic rim-lit dark stage",
            "#e2efff",
            "#1b2333",
            0.75,
            "hdri dark-keynote exposure 0.75 key #e2efff fill #1b2333",
        ),
        hdri(
            "golden-hour",
            "Golden Hour",
            "warm low-angle cinematic sun",
            "#ffb36b",
            "#5a6d94",
            1.15,
            "hdri golden-hour exposure 1.15 key #ffb36b fill #5a6d94",
        ),
        hdri(
            "overcast-daylight",
            "Overcast Daylight",
            "diffuse balanced exterior light",
            "#edf2f7",
            "#b9c6d6",
            1.05,
            "hdri overcast-daylight exposure 1.05 key #edf2f7 fill #b9c6d6",
        ),
        hdri(
            "cyber-neon",
            "Cyber Neon",
            "high-contrast cyan magenta night",
            "#22d3ee",
            "#d946ef",
            0.85,
            "hdri cyber-neon exposure 0.85 key #22d3ee fill #d946ef",
        ),
        hdri(
            "warm-atelier",
            "Warm Atelier",
            "soft tungsten craft workshop",
            "#ffd7a8",
            "#7a6c5e",
            0.95,
            "hdri warm-atelier exposure 0.95 key #ffd7a8 fill #7a6c5e",
        ),
        hdri(
            "arctic-noon",
            "Arctic Noon",
            "crisp blue-white polar clarity",
            "#f0f7ff",
            "#8db6e0",
            1.2,
            "hdri arctic-noon exposure 1.2 key #f0f7ff fill #8db6e0",
        ),
        hdri(
            "sunset-amber",
            "Sunset Amber",
            "deep orange horizon glow",
            "#ff7e3d",
            "#3c355c",
            0.9,
            "hdri sunset-amber exposure 0.9 key #ff7e3d fill #3c355c",
        ),
        hdri(
            "forest-canopy",
            "Forest Canopy",
            "dappled natural emerald shade",
            "#d7f0c2",
            "#3b5441",
            0.95,
            "hdri forest-canopy exposure 0.95 key #d7f0c2 fill #3b5441",
        ),
        hdri(
            "industrial-loft",
            "Industrial Loft",
            "north-facing tall window contrast",
            "#e8ecf2",
            "#4e535c",
            0.92,
            "hdri industrial-loft exposure 0.92 key #e8ecf2 fill #4e535c",
        ),
        hdri(
            "desert-dusk",
            "Desert Dusk",
            "rose twilight over sand",
            "#ffaa85",
            "#4b5278",
            0.88,
            "hdri desert-dusk exposure 0.88 key #ffaa85 fill #4b5278",
        ),
        hdri(
            "gallery-spot",
            "Gallery Spot",
            "focused museum overhead beam",
            "#fff4e0",
            "#2a2c30",
            0.82,
            "hdri gallery-spot exposure 0.82 key #fff4e0 fill #2a2c30",
        ),
    ]
}

fn audio(
    id: &str,
    category: &str,
    bpm: Option<u16>,
    key: Option<&str>,
    duration_sec: f32,
) -> AudioPreset {
    AudioPreset {
        id: id.into(),
        category: category.into(),
        bpm,
        key: key.map(str::to_owned),
        duration_sec,
        license: "CC0".into(),
    }
}

fn builtin_audio() -> Vec<AudioPreset> {
    vec![
        audio("sfx-sub-impact-01", "impact", None, None, 1.4),
        audio("sfx-cinematic-boom-02", "impact", None, None, 2.2),
        audio("sfx-soft-whoosh-01", "transition", None, None, 0.85),
        audio("sfx-crisp-swoosh-02", "transition", None, None, 0.55),
        audio("sfx-riser-tension-01", "riser", None, None, 3.6),
        audio("sfx-ui-tick-01", "ui", None, None, 0.12),
        audio("sfx-ui-chime-02", "ui", None, None, 0.65),
        audio("sfx-room-tone-warm", "ambience", None, None, 12.0),
        audio("stem-pulse-bass-110", "stem", Some(110), Some("Dm"), 16.0),
        audio("stem-ambient-pad-90", "stem", Some(90), Some("Am"), 24.0),
        audio(
            "stem-percussion-minimal-120",
            "stem",
            Some(120),
            Some("C"),
            16.0,
        ),
        audio("stem-editorial-piano-84", "stem", Some(84), Some("F"), 20.0),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn builtin_catalog_meets_minimum_counts_and_cc0_license() {
        let cat = StudioCatalog::builtin();
        assert!(
            cat.fonts.len() >= 15,
            "expected >=15 fonts, got {}",
            cat.fonts.len()
        );
        assert!(
            cat.pbr.len() >= 15,
            "expected >=15 pbr, got {}",
            cat.pbr.len()
        );
        assert!(
            cat.hdri.len() >= 12,
            "expected >=12 hdri, got {}",
            cat.hdri.len()
        );
        assert!(!cat.audio.is_empty(), "expected curated CC0 audio entries");
        assert!(cat.audio.iter().all(|a| a.license == "CC0"));

        // Verify valid font categories.
        for f in &cat.fonts {
            assert!(
                matches!(f.category.as_str(), "display" | "sans" | "serif" | "mono"),
                "unexpected font category {} for {}",
                f.category,
                f.id
            );
            assert!(!f.weights.is_empty());
        }

        // Verify ID uniqueness per collection.
        let font_ids: HashSet<_> = cat.fonts.iter().map(|x| x.id.as_str()).collect();
        let pbr_ids: HashSet<_> = cat.pbr.iter().map(|x| x.id.as_str()).collect();
        let hdri_ids: HashSet<_> = cat.hdri.iter().map(|x| x.id.as_str()).collect();
        let audio_ids: HashSet<_> = cat.audio.iter().map(|x| x.id.as_str()).collect();
        assert_eq!(font_ids.len(), cat.fonts.len());
        assert_eq!(pbr_ids.len(), cat.pbr.len());
        assert_eq!(hdri_ids.len(), cat.hdri.len());
        assert_eq!(audio_ids.len(), cat.audio.len());
    }

    #[test]
    fn search_and_kind_filtering_work() {
        let cat = StudioCatalog::builtin();

        let all = cat.search("   ");
        assert_eq!(all.len(), cat.len());

        let hits = cat.search("GOLD");
        assert!(hits.pbr.iter().any(|p| p.id == "polished-gold"));
        assert!(hits.hdri.iter().any(|h| h.id == "golden-hour"));

        let fonts_only = cat.filter_kind("FONTS");
        assert_eq!(fonts_only.fonts.len(), cat.fonts.len());
        assert!(fonts_only.pbr.is_empty());
        assert!(fonts_only.hdri.is_empty());
        assert!(fonts_only.audio.is_empty());

        let audio_only = cat.filter_kind("audio").search("stem");
        assert!(!audio_only.audio.is_empty());
        assert!(audio_only.audio.iter().all(|a| a.category == "stem"));

        let none = cat.search("zzzz-nonexistent-token-999");
        assert!(none.is_empty());
    }

    #[test]
    fn thumbnail_timestamps_handles_edge_cases_and_normal_ranges() {
        assert!(thumbnail_timestamps(0.0, 4).is_empty());
        assert!(thumbnail_timestamps(-5.0, 4).is_empty());
        assert!(thumbnail_timestamps(f32::NAN, 4).is_empty());
        assert!(thumbnail_timestamps(f32::INFINITY, 4).is_empty());
        assert!(thumbnail_timestamps(10.0, 0).is_empty());

        let single = thumbnail_timestamps(10.0, 1);
        assert_eq!(single, vec![5.0]);

        let four = thumbnail_timestamps(12.0, 4);
        assert_eq!(four.len(), 4);
        assert_eq!(four, vec![1.5, 4.5, 7.5, 10.5]);
        assert!(four.windows(2).all(|w| w[0] < w[1]));
        assert!(four.iter().all(|&t| t > 0.0 && t < 12.0));
    }
}

//! Video montage style presets ported from `aqui-studio/src/ui/styles.js`.

/// How spoken text is rendered on top of video.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextMode {
    Cartes,
    Titres,
    Editorial,
    Geant,
    Karaoke,
    Aucun,
}

impl TextMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cartes => "cartes",
            Self::Titres => "titres",
            Self::Editorial => "editorial",
            Self::Geant => "geant",
            Self::Karaoke => "karaoke",
            Self::Aucun => "aucun",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "cartes" => Some(Self::Cartes),
            "titres" => Some(Self::Titres),
            "editorial" => Some(Self::Editorial),
            "geant" => Some(Self::Geant),
            "karaoke" => Some(Self::Karaoke),
            "aucun" => Some(Self::Aucun),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Cartes => "Mots-clés en carte",
            Self::Titres => "Mots-clés simples",
            Self::Editorial => "Phrases et mot géant",
            Self::Geant => "Mots géants en haut",
            Self::Karaoke => "Karaoké",
            Self::Aucun => "Aucun texte",
        }
    }

    /// True for modes that transcribe every spoken word (`PARLE`).
    pub fn shows_all_words(self) -> bool {
        matches!(self, Self::Editorial | Self::Geant | Self::Karaoke)
    }
}

/// Visual transition applied on cuts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CutTransition {
    Nette,
    Flash,
    Zoom,
}

impl CutTransition {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Nette => "nette",
            Self::Flash => "flash",
            Self::Zoom => "zoom",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "nette" => Some(Self::Nette),
            "flash" => Some(Self::Flash),
            "zoom" => Some(Self::Zoom),
            _ => None,
        }
    }
}

/// Special visual moment treatments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MomentKind {
    NoirBlanc,
    Papier,
}

impl MomentKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NoirBlanc => "noir_blanc",
            Self::Papier => "papier",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "noir_blanc" => Some(Self::NoirBlanc),
            "papier" => Some(Self::Papier),
            _ => None,
        }
    }
}

/// Vertical placement of overlay captions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextPosition {
    Haut,
    Milieu,
    Bas,
}

impl TextPosition {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Haut => "haut",
            Self::Milieu => "milieu",
            Self::Bas => "bas",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "haut" => Some(Self::Haut),
            "milieu" => Some(Self::Milieu),
            "bas" => Some(Self::Bas),
            _ => None,
        }
    }
}

/// Karaoke highlight rendering mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HighlightStyle {
    Couleur,
    Boite,
}

impl HighlightStyle {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Couleur => "couleur",
            Self::Boite => "boite",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "couleur" => Some(Self::Couleur),
            "boite" => Some(Self::Boite),
            _ => None,
        }
    }
}

/// Font family preset supported by `styles.js`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontChoice {
    Poppins,
    Georgia,
    Impact,
    Courier,
}

impl FontChoice {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Poppins => "poppins",
            Self::Georgia => "georgia",
            Self::Impact => "impact",
            Self::Courier => "courier",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "poppins" => Some(Self::Poppins),
            "georgia" => Some(Self::Georgia),
            "impact" => Some(Self::Impact),
            "courier" => Some(Self::Courier),
            _ => None,
        }
    }
}

/// Text, accent, and background hex colors for a video style.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StyleColors {
    pub texte: String,
    pub accent: String,
    pub fond: String,
}

impl Default for StyleColors {
    fn default() -> Self {
        Self {
            texte: "#f3eee6".to_string(),
            accent: "#e88a57".to_string(),
            fond: "#1c1b1a".to_string(),
        }
    }
}

/// Image color grading multipliers for a video style.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StyleImageGrade {
    pub contraste: f32,
    pub saturation: f32,
}

impl Default for StyleImageGrade {
    fn default() -> Self {
        Self {
            contraste: 1.0,
            saturation: 1.0,
        }
    }
}

/// Sound effect cue bindings for a video style.
#[derive(Debug, Clone, PartialEq)]
pub struct StyleSounds {
    pub texte: String,
    pub coupe: String,
    pub moment: String,
    pub titre: String,
    pub partout: bool,
    pub volume: f32,
}

impl Default for StyleSounds {
    fn default() -> Self {
        Self {
            texte: "pop".to_string(),
            coupe: "aucun".to_string(),
            moment: "basse".to_string(),
            titre: "impact".to_string(),
            partout: false,
            volume: 0.6,
        }
    }
}

/// Complete video style configuration preset.
#[derive(Debug, Clone, PartialEq)]
pub struct VideoStylePreset {
    pub id: String,
    pub nom: String,
    pub phrase: String,
    pub ideal: String,
    pub auteur: String,
    pub textes: TextMode,
    pub police: FontChoice,
    pub majuscules: bool,
    pub taille: f32,
    pub contour: bool,
    pub surligne: HighlightStyle,
    pub position: TextPosition,
    pub couleurs: StyleColors,
    pub moments: Vec<MomentKind>,
    pub titre: bool,
    pub coupes: CutTransition,
    pub alterne: f32,
    pub rythme: f32,
    pub image: StyleImageGrade,
    pub sons: StyleSounds,
    pub consigne: String,
}

impl Default for VideoStylePreset {
    fn default() -> Self {
        Self {
            id: "mots_cles".to_string(),
            nom: "Mots-clés".to_string(),
            phrase: "Les mots importants arrivent quand tu les dis, avec un petit pop.".to_string(),
            ideal: "Les tutos à l'écran".to_string(),
            auteur: "Aquilas Dev".to_string(),
            textes: TextMode::Cartes,
            police: FontChoice::Poppins,
            majuscules: false,
            taille: 1.0,
            contour: false,
            surligne: HighlightStyle::Couleur,
            position: TextPosition::Bas,
            couleurs: StyleColors::default(),
            moments: Vec::new(),
            titre: false,
            coupes: CutTransition::Nette,
            alterne: 1.0,
            rythme: 4.0,
            image: StyleImageGrade::default(),
            sons: StyleSounds::default(),
            consigne: String::new(),
        }
    }
}

/// ID of the default built-in preset.
pub const DEFAULT_VIDEO_STYLE_ID: &str = "mots_cles";

/// Returns the 6 built-in video style presets from `styles.js`.
pub fn builtin_video_styles() -> Vec<VideoStylePreset> {
    vec![
        VideoStylePreset::default(),
        VideoStylePreset {
            id: "editorial".to_string(),
            nom: "Éditorial".to_string(),
            phrase:
                "Tes phrases en gros, un mot géant au milieu, et des passages sur papier froissé."
                    .to_string(),
            ideal: "Une idée, une histoire".to_string(),
            textes: TextMode::Editorial,
            couleurs: StyleColors {
                texte: "#ffffff".to_string(),
                accent: "#f8700e".to_string(),
                ..StyleColors::default()
            },
            moments: vec![MomentKind::NoirBlanc, MomentKind::Papier],
            sons: StyleSounds {
                volume: 0.55,
                ..StyleSounds::default()
            },
            ..VideoStylePreset::default()
        },
        VideoStylePreset {
            id: "podcast".to_string(),
            nom: "Podcast".to_string(),
            phrase:
                "Un pop à chaque groupe de mots, des plans courts, du noir et blanc et du rouge."
                    .to_string(),
            ideal: "Tu racontes, tu expliques".to_string(),
            textes: TextMode::Editorial,
            couleurs: StyleColors {
                texte: "#ffffff".to_string(),
                accent: "#c4201a".to_string(),
                ..StyleColors::default()
            },
            moments: vec![MomentKind::NoirBlanc, MomentKind::Papier],
            alterne: 1.14,
            rythme: 1.8,
            sons: StyleSounds {
                partout: true,
                volume: 0.45,
                ..StyleSounds::default()
            },
            ..VideoStylePreset::default()
        },
        VideoStylePreset {
            id: "annonce".to_string(),
            nom: "Annonce".to_string(),
            phrase: "Un grand titre qui défile, un boum à chaque changement de plan.".to_string(),
            ideal: "Une annonce, un résultat".to_string(),
            textes: TextMode::Titres,
            couleurs: StyleColors {
                texte: "#ffffff".to_string(),
                accent: "#f26a12".to_string(),
                ..StyleColors::default()
            },
            titre: true,
            alterne: 1.24,
            rythme: 3.0,
            sons: StyleSounds {
                texte: "tic".to_string(),
                coupe: "boum".to_string(),
                volume: 0.7,
                ..StyleSounds::default()
            },
            ..VideoStylePreset::default()
        },
        VideoStylePreset {
            id: "cinetique".to_string(),
            nom: "Cinétique".to_string(),
            phrase: "Des mots géants au-dessus de ta tête, des flashs de lumière sur les coupes."
                .to_string(),
            ideal: "Une vidéo courte et rapide".to_string(),
            textes: TextMode::Geant,
            couleurs: StyleColors {
                texte: "#ffffff".to_string(),
                accent: "#f8700e".to_string(),
                ..StyleColors::default()
            },
            coupes: CutTransition::Flash,
            alterne: 1.12,
            rythme: 3.2,
            position: TextPosition::Haut,
            sons: StyleSounds {
                texte: "aucun".to_string(),
                coupe: "souffle".to_string(),
                volume: 0.55,
                ..StyleSounds::default()
            },
            ..VideoStylePreset::default()
        },
        VideoStylePreset {
            id: "karaoke".to_string(),
            nom: "Karaoké".to_string(),
            phrase: "Chaque mot s'allume quand tu le dis. On te suit même sans le son.".to_string(),
            ideal: "Tout ce qui se regarde en silence".to_string(),
            textes: TextMode::Karaoke,
            majuscules: true,
            contour: true,
            couleurs: StyleColors {
                texte: "#ffffff".to_string(),
                accent: "#ffc93c".to_string(),
                fond: "#141312".to_string(),
            },
            alterne: 1.08,
            rythme: 5.0,
            coupes: CutTransition::Zoom,
            sons: StyleSounds {
                texte: "aucun".to_string(),
                ..StyleSounds::default()
            },
            ..VideoStylePreset::default()
        },
    ]
}

fn clean_text(raw: &str, max_chars: usize, fallback: &str) -> String {
    let mut out = String::new();
    let mut prev_space = false;
    for ch in raw.chars().take(4000) {
        let is_invisible = matches!(
            ch,
            '\u{0000}'..='\u{001f}'
                | '\u{007f}'..='\u{009f}'
                | '\u{200b}'
                | '\u{200e}'
                | '\u{200f}'
                | '\u{202a}'..='\u{202e}'
                | '\u{2066}'..='\u{2069}'
                | '\u{feff}'
        );
        if is_invisible || ch.is_whitespace() {
            if !prev_space && !out.is_empty() {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(ch);
            prev_space = false;
        }
    }
    let trimmed = out.trim();
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.chars().take(max_chars).collect()
    }
}

fn sanitize_hex(raw: &str, fallback: &str) -> String {
    let s = raw.trim();
    if let Some(hex) = s.strip_prefix('#') {
        if hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return format!("#{}", hex.to_ascii_lowercase());
        }
        if hex.len() == 3 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            let mut expanded = String::with_capacity(7);
            expanded.push('#');
            for c in hex.chars() {
                let lc = c.to_ascii_lowercase();
                expanded.push(lc);
                expanded.push(lc);
            }
            return expanded;
        }
    }
    fallback.to_string()
}

fn clamp_or(val: f32, min: f32, max: f32, default: f32) -> f32 {
    if val.is_finite() {
        val.clamp(min, max)
    } else {
        default
    }
}

/// Validates and clamps every field of a `VideoStylePreset`.
pub fn sanitize_video_style(style: VideoStylePreset) -> VideoStylePreset {
    let base = VideoStylePreset::default();
    let valid_id = !style.id.is_empty()
        && style.id.len() <= 60
        && style
            .id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    let mut moments = Vec::new();
    for m in [MomentKind::NoirBlanc, MomentKind::Papier] {
        if style.moments.contains(&m) {
            moments.push(m);
        }
    }
    VideoStylePreset {
        id: if valid_id {
            style.id
        } else {
            "perso".to_string()
        },
        nom: clean_text(&style.nom, 24, "Mon style"),
        phrase: clean_text(&style.phrase, 130, ""),
        ideal: clean_text(&style.ideal, 60, ""),
        auteur: clean_text(&style.auteur, 24, ""),
        textes: style.textes,
        police: style.police,
        majuscules: style.majuscules,
        taille: clamp_or(style.taille, 0.7, 1.4, base.taille),
        contour: style.contour,
        surligne: style.surligne,
        position: style.position,
        couleurs: StyleColors {
            texte: sanitize_hex(&style.couleurs.texte, &base.couleurs.texte),
            accent: sanitize_hex(&style.couleurs.accent, &base.couleurs.accent),
            fond: sanitize_hex(&style.couleurs.fond, &base.couleurs.fond),
        },
        moments,
        titre: style.titre,
        coupes: style.coupes,
        alterne: clamp_or(style.alterne, 1.0, 1.35, base.alterne),
        rythme: clamp_or(style.rythme, 1.2, 12.0, base.rythme),
        image: StyleImageGrade {
            contraste: clamp_or(style.image.contraste, 0.8, 1.35, base.image.contraste),
            saturation: clamp_or(style.image.saturation, 0.0, 1.6, base.image.saturation),
        },
        sons: StyleSounds {
            texte: clean_text(&style.sons.texte, 48, &base.sons.texte),
            coupe: clean_text(&style.sons.coupe, 48, &base.sons.coupe),
            moment: clean_text(&style.sons.moment, 48, &base.sons.moment),
            titre: clean_text(&style.sons.titre, 48, &base.sons.titre),
            partout: style.sons.partout,
            volume: clamp_or(style.sons.volume, 0.0, 1.0, base.sons.volume),
        },
        consigne: clean_text(&style.consigne, 600, ""),
    }
}

/// Finds a style by ID in built-in presets, then custom presets, falling back to `mots_cles`.
pub fn find_video_style(id: &str, custom: &[VideoStylePreset]) -> VideoStylePreset {
    let builtins = builtin_video_styles();
    if let Some(found) = builtins.iter().find(|s| s.id == id) {
        return found.clone();
    }
    if let Some(found) = custom.iter().find(|s| s.id == id) {
        return found.clone();
    }
    builtins.into_iter().next().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_six_builtin_presets() {
        let styles = builtin_video_styles();
        assert_eq!(styles.len(), 6);
        let ids: Vec<&str> = styles.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(
            ids,
            vec![
                "mots_cles",
                "editorial",
                "podcast",
                "annonce",
                "cinetique",
                "karaoke"
            ]
        );
        assert!(find_video_style("editorial", &[]).textes.shows_all_words());
        assert!(!find_video_style("mots_cles", &[]).textes.shows_all_words());
        assert_eq!(find_video_style("missing", &[]).id, "mots_cles");
    }

    #[test]
    fn sanitize_clamps_ranges_colors_and_bidi_chars() {
        let dirty = VideoStylePreset {
            id: "bad id!".to_string(),
            nom: "Hello\u{202e}World\n  !".to_string(),
            taille: 9.0,
            alterne: 0.2,
            rythme: 99.0,
            couleurs: StyleColors {
                texte: "#FFF".to_string(),
                accent: "not-a-color".to_string(),
                fond: "#123456".to_string(),
            },
            image: StyleImageGrade {
                contraste: 0.1,
                saturation: 3.5,
            },
            sons: StyleSounds {
                volume: -0.5,
                ..StyleSounds::default()
            },
            ..VideoStylePreset::default()
        };
        let clean = sanitize_video_style(dirty);
        assert_eq!(clean.id, "perso");
        assert_eq!(clean.nom, "Hello World !");
        assert_eq!(clean.taille, 1.4);
        assert_eq!(clean.alterne, 1.0);
        assert_eq!(clean.rythme, 12.0);
        assert_eq!(clean.couleurs.texte, "#ffffff");
        assert_eq!(clean.couleurs.accent, "#e88a57");
        assert_eq!(clean.couleurs.fond, "#123456");
        assert_eq!(clean.image.contraste, 0.8);
        assert_eq!(clean.image.saturation, 1.6);
        assert_eq!(clean.sons.volume, 0.0);
    }
}

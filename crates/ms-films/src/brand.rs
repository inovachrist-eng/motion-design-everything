//! Brand Packs: reusable visual identity presets (palette, typography, motion)
//! and MDSL `direction { ... }` generation.

use ms_core::CoreError;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Six-role colour palette for a brand pack.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BrandPalette {
    pub primary: String,
    pub secondary: String,
    pub accent: String,
    pub background: String,
    pub surface: String,
    pub text: String,
}

/// Font stack for a brand pack.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BrandTypography {
    pub heading: String,
    pub body: String,
    pub mono: String,
}

/// Motion pacing and easing personality.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum MotionProfile {
    Snappy,
    Editorial,
    Cinematic,
}

impl MotionProfile {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Snappy => "snappy",
            Self::Editorial => "editorial",
            Self::Cinematic => "cinematic",
        }
    }

    pub fn default_transition(&self) -> &'static str {
        match self {
            Self::Snappy => "cut",
            Self::Editorial => "dissolve",
            Self::Cinematic => "fade",
        }
    }

    pub fn mood(&self) -> &'static str {
        match self {
            Self::Snappy => "energetic",
            Self::Editorial => "editorial",
            Self::Cinematic => "cinematic",
        }
    }
}

/// A reusable visual identity pack stored as JSON or provided as a built-in starter.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BrandPack {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_theme")]
    pub theme: String,
    pub palette: BrandPalette,
    pub typography: BrandTypography,
    pub motion: MotionProfile,
    #[serde(default)]
    pub builtin: bool,
}

fn default_theme() -> String {
    "dark".to_string()
}

fn validate_safe_text(field: &str, value: &str) -> Result<(), CoreError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(CoreError::Validation(format!(
            "brand {field} must not be empty"
        )));
    }
    if trimmed
        .chars()
        .any(|c| c == '"' || c == '\\' || c == '\n' || c == '\r')
    {
        return Err(CoreError::Validation(format!(
            "brand {field} contains invalid characters"
        )));
    }
    Ok(())
}

fn validate_color(field: &str, value: &str) -> Result<(), CoreError> {
    let trimmed = value.trim();
    let hex = trimmed.strip_prefix('#').ok_or_else(|| {
        CoreError::Validation(format!("brand palette.{field} must be a #RRGGBB hex color"))
    })?;
    if !matches!(hex.len(), 3 | 6 | 8) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(CoreError::Validation(format!(
            "brand palette.{field} must be a valid hex color (got '{trimmed}')"
        )));
    }
    Ok(())
}

/// Strict slug validation to prevent path traversal and unsafe filenames.
///
/// Accepts lowercase ASCII letters, digits, hyphens, and underscores (1–64 chars),
/// not starting or ending with `-`. Rejects `..`, `/`, `\`, spaces, empty strings,
/// and non-ASCII characters.
pub fn validate_brand_id(id: &str) -> Result<(), CoreError> {
    if id.is_empty() {
        return Err(CoreError::Validation("brand id must not be empty".into()));
    }
    if id.len() > 64 {
        return Err(CoreError::Validation(
            "brand id must be at most 64 characters".into(),
        ));
    }
    if id.contains("..") || id.contains('/') || id.contains('\\') || id.contains(' ') {
        return Err(CoreError::Validation(format!(
            "invalid brand id '{id}': path traversal and whitespace are not allowed"
        )));
    }
    if !id
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
    {
        return Err(CoreError::Validation(format!(
            "invalid brand id '{id}': only lowercase ASCII letters, digits, '-' and '_' are allowed"
        )));
    }
    if id.starts_with('-') || id.ends_with('-') {
        return Err(CoreError::Validation(format!(
            "invalid brand id '{id}': must not start or end with '-'"
        )));
    }
    Ok(())
}

impl BrandPack {
    /// Validate all fields of this brand pack before persisting.
    pub fn validate(&self) -> Result<(), CoreError> {
        validate_brand_id(&self.id)?;
        validate_safe_text("name", &self.name)?;
        validate_safe_text("theme", &self.theme)?;
        validate_color("primary", &self.palette.primary)?;
        validate_color("secondary", &self.palette.secondary)?;
        validate_color("accent", &self.palette.accent)?;
        validate_color("background", &self.palette.background)?;
        validate_color("surface", &self.palette.surface)?;
        validate_color("text", &self.palette.text)?;
        validate_safe_text("typography.heading", &self.typography.heading)?;
        validate_safe_text("typography.body", &self.typography.body)?;
        validate_safe_text("typography.mono", &self.typography.mono)?;
        Ok(())
    }

    /// Generate a valid English MDSL `direction { ... }` block representing this pack.
    pub fn to_mdsl_direction(&self) -> String {
        let theme = self.theme.trim().replace('\\', "\\\\").replace('"', "\\\"");
        let heading = self
            .typography
            .heading
            .trim()
            .replace('\\', "\\\\")
            .replace('"', "\\\"");
        let body = self
            .typography
            .body
            .trim()
            .replace('\\', "\\\\")
            .replace('"', "\\\"");
        let mono = self
            .typography
            .mono
            .trim()
            .replace('\\', "\\\\")
            .replace('"', "\\\"");
        format!(
            "direction {{\n  theme \"{theme}\"\n  mood \"{}\"\n  motion \"{}\"\n  defaultTransition {}\n  palette {{\n    primary {}\n    secondary {}\n    accent {}\n    background {}\n    surface {}\n    text {}\n  }}\n  fonts {{\n    heading \"{heading}\"\n    body \"{body}\"\n    mono \"{mono}\"\n  }}\n}}",
            self.motion.mood(),
            self.motion.as_str(),
            self.motion.default_transition(),
            self.palette.primary.trim(),
            self.palette.secondary.trim(),
            self.palette.accent.trim(),
            self.palette.background.trim(),
            self.palette.surface.trim(),
            self.palette.text.trim(),
        )
    }
}

/// The four built-in starter Brand Packs shipped with Motion Studio.
pub fn starter_packs() -> Vec<BrandPack> {
    vec![
        BrandPack {
            id: "tech-dark".into(),
            name: "Tech Dark".into(),
            description: "High-contrast dark interface with electric blue and cyan accents.".into(),
            theme: "dark".into(),
            palette: BrandPalette {
                primary: "#3B82F6".into(),
                secondary: "#8B5CF6".into(),
                accent: "#06B6D4".into(),
                background: "#09090B".into(),
                surface: "#18181B".into(),
                text: "#F4F4F5".into(),
            },
            typography: BrandTypography {
                heading: "Inter".into(),
                body: "Inter".into(),
                mono: "JetBrains Mono".into(),
            },
            motion: MotionProfile::Snappy,
            builtin: true,
        },
        BrandPack {
            id: "editorial-light".into(),
            name: "Editorial Light".into(),
            description: "Warm paper ground with serif hierarchy and restrained amber accents."
                .into(),
            theme: "light".into(),
            palette: BrandPalette {
                primary: "#1C1917".into(),
                secondary: "#78716C".into(),
                accent: "#D97706".into(),
                background: "#FAF9F6".into(),
                surface: "#FFFFFF".into(),
                text: "#1C1917".into(),
            },
            typography: BrandTypography {
                heading: "Playfair Display".into(),
                body: "Source Serif 4".into(),
                mono: "IBM Plex Mono".into(),
            },
            motion: MotionProfile::Editorial,
            builtin: true,
        },
        BrandPack {
            id: "saas-clean".into(),
            name: "SaaS Clean".into(),
            description: "Crisp light product aesthetic tailored for software explainers.".into(),
            theme: "light".into(),
            palette: BrandPalette {
                primary: "#2563EB".into(),
                secondary: "#4F46E5".into(),
                accent: "#0EA5E9".into(),
                background: "#F8FAFC".into(),
                surface: "#FFFFFF".into(),
                text: "#0F172A".into(),
            },
            typography: BrandTypography {
                heading: "Plus Jakarta Sans".into(),
                body: "Inter".into(),
                mono: "JetBrains Mono".into(),
            },
            motion: MotionProfile::Snappy,
            builtin: true,
        },
        BrandPack {
            id: "luxury-gold".into(),
            name: "Luxury Gold".into(),
            description: "Deep obsidian canvas with brushed gold highlights and slow pacing."
                .into(),
            theme: "dark".into(),
            palette: BrandPalette {
                primary: "#D4AF37".into(),
                secondary: "#A38829".into(),
                accent: "#F5E6C8".into(),
                background: "#0A0A0A".into(),
                surface: "#171717".into(),
                text: "#F5F5F0".into(),
            },
            typography: BrandTypography {
                heading: "Cormorant Garamond".into(),
                body: "Inter".into(),
                mono: "Space Mono".into(),
            },
            motion: MotionProfile::Cinematic,
            builtin: true,
        },
    ]
}

fn is_builtin(id: &str) -> bool {
    starter_packs().iter().any(|p| p.id == id)
}

/// Persistent store for custom Brand Packs under `<data_dir>/brands/<id>.json`.
#[derive(Debug, Clone)]
pub struct BrandStore {
    dir: PathBuf,
}

impl BrandStore {
    pub fn new(data_dir: &Path) -> Self {
        Self {
            dir: data_dir.join("brands"),
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn path_for(&self, id: &str) -> Result<PathBuf, CoreError> {
        validate_brand_id(id)?;
        Ok(self.dir.join(format!("{id}.json")))
    }

    /// List built-in starter packs followed by all saved custom packs sorted by id.
    pub fn list(&self) -> Result<Vec<BrandPack>, CoreError> {
        let mut packs = starter_packs();
        let builtin_ids: Vec<String> = packs.iter().map(|p| p.id.clone()).collect();

        if self.dir.is_dir() {
            let mut custom = Vec::new();
            let entries = std::fs::read_dir(&self.dir)
                .map_err(|e| CoreError::Internal(format!("read brands dir: {e}")))?;
            for entry in entries {
                let entry =
                    entry.map_err(|e| CoreError::Internal(format!("read brand entry: {e}")))?;
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) != Some("json") {
                    continue;
                }
                let raw = std::fs::read_to_string(&path).map_err(|e| {
                    CoreError::Internal(format!("read brand {}: {e}", path.display()))
                })?;
                if let Ok(mut pack) = serde_json::from_str::<BrandPack>(&raw) {
                    if builtin_ids.contains(&pack.id) || validate_brand_id(&pack.id).is_err() {
                        continue;
                    }
                    pack.builtin = false;
                    custom.push(pack);
                }
            }
            custom.sort_by(|a, b| a.id.cmp(&b.id));
            packs.extend(custom);
        }

        Ok(packs)
    }

    /// Get a built-in or custom pack by its validated slug id.
    pub fn get(&self, id: &str) -> Result<BrandPack, CoreError> {
        validate_brand_id(id)?;
        if let Some(pack) = starter_packs().into_iter().find(|p| p.id == id) {
            return Ok(pack);
        }
        let path = self.path_for(id)?;
        let raw = std::fs::read_to_string(&path)
            .map_err(|_| CoreError::NotFound(format!("brand pack '{id}' not found")))?;
        let mut pack: BrandPack = serde_json::from_str(&raw)
            .map_err(|e| CoreError::Internal(format!("parse brand pack '{id}': {e}")))?;
        pack.builtin = false;
        Ok(pack)
    }

    /// Validate and save a custom brand pack. Refuses overwriting built-in packs.
    pub fn save(&self, mut pack: BrandPack) -> Result<BrandPack, CoreError> {
        pack.validate()?;
        if is_builtin(&pack.id) {
            return Err(CoreError::Validation(format!(
                "cannot overwrite built-in brand pack '{}'",
                pack.id
            )));
        }
        pack.builtin = false;
        std::fs::create_dir_all(&self.dir)
            .map_err(|e| CoreError::Internal(format!("create brands dir: {e}")))?;
        let path = self.path_for(&pack.id)?;
        let json = serde_json::to_string_pretty(&pack)
            .map_err(|e| CoreError::Internal(format!("serialize brand pack: {e}")))?;
        std::fs::write(&path, json)
            .map_err(|e| CoreError::Internal(format!("write brand pack: {e}")))?;
        Ok(pack)
    }

    /// Delete a custom brand pack. Refuses deleting built-in packs.
    pub fn delete(&self, id: &str) -> Result<(), CoreError> {
        validate_brand_id(id)?;
        if is_builtin(id) {
            return Err(CoreError::Validation(format!(
                "cannot delete built-in brand pack '{id}'"
            )));
        }
        let path = self.path_for(id)?;
        if !path.is_file() {
            return Err(CoreError::NotFound(format!("brand pack '{id}' not found")));
        }
        std::fs::remove_file(&path)
            .map_err(|e| CoreError::Internal(format!("delete brand pack '{id}': {e}")))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_data_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ms-brand-test-{label}-{}", ms_core::new_id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn starter_packs_are_four_valid_builtins() {
        let packs = starter_packs();
        assert_eq!(packs.len(), 4);
        let ids: Vec<&str> = packs.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(
            ids,
            vec!["tech-dark", "editorial-light", "saas-clean", "luxury-gold"]
        );
        for pack in &packs {
            assert!(pack.builtin);
            pack.validate().expect("starter pack should be valid");
        }
    }

    #[test]
    fn slug_validation_rejects_traversal_and_unsafe_ids() {
        for ok in ["my-brand", "acme_2026", "tech-dark", "a", "brand1"] {
            assert!(validate_brand_id(ok).is_ok(), "expected ok for '{ok}'");
        }
        for bad in [
            "",
            " ",
            "..",
            "../secret",
            "foo/bar",
            "foo\\bar",
            "my brand",
            "UPPER",
            "café",
            "-leading",
            "trailing-",
            "a.b",
            &"a".repeat(65),
        ] {
            assert!(validate_brand_id(bad).is_err(), "expected err for '{bad}'");
        }
    }

    #[test]
    fn custom_pack_save_load_list_and_delete() {
        let dir = temp_data_dir("crud");
        let store = BrandStore::new(&dir);

        let custom = BrandPack {
            id: "acme-brand".into(),
            name: "Acme Brand".into(),
            description: "Custom brand for Acme Corp.".into(),
            theme: "dark".into(),
            palette: BrandPalette {
                primary: "#FF5500".into(),
                secondary: "#222222".into(),
                accent: "#00D1FF".into(),
                background: "#0B0B0D".into(),
                surface: "#16161A".into(),
                text: "#FFFFFF".into(),
            },
            typography: BrandTypography {
                heading: "Space Grotesk".into(),
                body: "Inter".into(),
                mono: "JetBrains Mono".into(),
            },
            motion: MotionProfile::Cinematic,
            builtin: true, // should be forced to false on save
        };

        let saved = store.save(custom).unwrap();
        assert!(!saved.builtin);
        assert!(dir.join("brands").join("acme-brand.json").is_file());

        let loaded = store.get("acme-brand").unwrap();
        assert_eq!(loaded, saved);

        let list = store.list().unwrap();
        assert_eq!(list.len(), 5);
        assert!(list.iter().any(|p| p.id == "acme-brand" && !p.builtin));

        store.delete("acme-brand").unwrap();
        assert!(store.get("acme-brand").is_err());
        assert_eq!(store.list().unwrap().len(), 4);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn refuses_overwriting_or_deleting_builtin_packs() {
        let dir = temp_data_dir("builtin-guard");
        let store = BrandStore::new(&dir);

        let mut copy = store.get("tech-dark").unwrap();
        copy.name = "Hacked".into();
        assert!(matches!(store.save(copy), Err(CoreError::Validation(_))));
        assert!(matches!(
            store.delete("tech-dark"),
            Err(CoreError::Validation(_))
        ));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn to_mdsl_direction_compiles_cleanly_as_mdsl() {
        for pack in starter_packs() {
            let block = pack.to_mdsl_direction();
            assert!(block.starts_with("direction {"), "{block}");
            assert!(block.contains(&pack.palette.primary), "{block}");
            assert!(block.contains(&pack.palette.background), "{block}");
            assert!(block.contains(&pack.typography.heading), "{block}");
            assert!(block.contains(pack.motion.as_str()), "{block}");

            let film = format!("mde 5\ntitle \"Test\"\n{block}\n");
            let compiled = ms_mde_lang::compile_text(&film, Path::new("film.mdsl"));
            let errors: Vec<_> = compiled
                .diags
                .iter()
                .filter(|d| d.severity == ms_mde_lang::Severity::Error)
                .collect();
            assert!(
                errors.is_empty(),
                "expected valid MDSL direction for '{}', got errors: {errors:?}\n{block}",
                pack.id
            );
        }
    }
}

use crate::error::CoreError;
use chrono::Utc;
use std::path::{Component, Path, PathBuf};
use ulid::Ulid;

pub fn new_id() -> String {
    Ulid::new().to_string()
}

pub fn now_utc_iso() -> String {
    Utc::now().to_rfc3339()
}

/// `é` becomes `e`: a folder name stays readable in every terminal.
fn plain_letter(c: char) -> &'static str {
    match c {
        'à' | 'â' | 'ä' | 'á' | 'ã' | 'å' => "a",
        'ç' => "c",
        'é' | 'è' | 'ê' | 'ë' => "e",
        'î' | 'ï' | 'í' => "i",
        'ñ' => "n",
        'ô' | 'ö' | 'ó' | 'õ' => "o",
        'ù' | 'û' | 'ü' | 'ú' => "u",
        'ÿ' => "y",
        'œ' => "oe",
        'æ' => "ae",
        _ => "",
    }
}

pub fn slugify(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev_dash = false;
    for ch in input.trim().to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            prev_dash = false;
        } else if !plain_letter(ch).is_empty() {
            out.push_str(plain_letter(ch));
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    out.trim_end_matches('-').to_string()
}

#[derive(Debug, Clone, Default)]
pub struct PathGuard {
    allowed_roots: Vec<PathBuf>,
}

impl PathGuard {
    pub fn new(roots: Vec<PathBuf>) -> Result<Self, CoreError> {
        let mut canonical_roots = Vec::with_capacity(roots.len());
        for root in roots {
            let canon = root
                .canonicalize()
                .map_err(|e| CoreError::PathNotAllowed(format!("{}: {}", root.display(), e)))?;
            canonical_roots.push(canon);
        }
        Ok(Self {
            allowed_roots: canonical_roots,
        })
    }

    pub fn validate_existing(&self, candidate: &Path) -> Result<PathBuf, CoreError> {
        for comp in candidate.components() {
            if matches!(comp, Component::ParentDir) {
                return Err(CoreError::PathTraversal(candidate.display().to_string()));
            }
        }
        let canon = candidate
            .canonicalize()
            .map_err(|e| CoreError::NotFound(format!("{}: {}", candidate.display(), e)))?;

        if self
            .allowed_roots
            .iter()
            .any(|root| canon.starts_with(root))
        {
            Ok(canon)
        } else {
            Err(CoreError::PathNotAllowed(canon.display().to_string()))
        }
    }
}

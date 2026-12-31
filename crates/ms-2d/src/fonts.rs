//! Smart pure-Rust Google Fonts resolver & disk cache for `ms-2d`.
//!
//! Resolution order:
//! 1. Direct local `.ttf`/`.otf` path (if it exists on disk).
//! 2. Local disk cache (`$MDE_CACHE_DIR/fonts/<slug>-<weight>.ttf` or OS temp cache).
//! 3. Google Fonts CSS2 API download using a TTF-capable `User-Agent`, validated with `harfrust`.
//! 4. Graceful fallback to `None` (caller uses embedded `instrument.ttf` or `mono.ttf`).

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Classic Android/IE User-Agent so Google Fonts CSS2 returns direct `.ttf` URLs
/// (compatible with `harfrust` / `vello_cpu`) instead of `.woff2`.
const TTF_USER_AGENT: &str = "Mozilla/5.0 (Linux; U; Android 2.2) AppleWebKit/533.1 (KHTML, like Gecko) Version/4.0 Mobile Safari/533.1";

/// Converts a font family name into a safe lowercase slug (`"Plus Jakarta Sans"` -> `"plus-jakarta-sans"`).
pub fn font_slug(family: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in family.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    out.trim_matches('-').to_string()
}

/// Clamps font weight to Google Fonts standard 100..=900 step 100.
pub fn normalize_weight(weight: u16) -> u16 {
    let w = if weight == 0 { 400 } else { weight };
    (((w + 50) / 100) * 100).clamp(100, 900)
}

/// Returns the disk cache directory for downloaded Google Fonts.
pub fn cache_dir() -> PathBuf {
    if let Ok(custom) = std::env::var("MDE_CACHE_DIR") {
        let p = PathBuf::from(custom);
        if !p.as_os_str().is_empty() {
            return p.join("fonts");
        }
    }
    std::env::temp_dir().join("motion-studio-fonts")
}

/// Extracts the first `https://fonts.gstatic.com/...(.ttf|.otf)` URL from a Google Fonts CSS response.
pub fn extract_font_url(css: &str) -> Option<String> {
    let mut rest = css;
    while let Some(idx) = rest.find("url(") {
        let after = &rest[idx + 4..];
        let end = after.find(')')?;
        let raw = after[..end].trim().trim_matches(['\'', '"']);
        if raw.starts_with("https://fonts.gstatic.com/")
            && (raw.ends_with(".ttf") || raw.ends_with(".otf"))
        {
            return Some(raw.to_string());
        }
        rest = &after[end + 1..];
    }
    None
}

/// Builds the Google Fonts CSS2 query URL for a family and weight.
pub fn google_fonts_css_url(family: &str, weight: u16) -> String {
    let encoded: String = family.split_whitespace().collect::<Vec<_>>().join("+");
    let w = normalize_weight(weight);
    format!("https://fonts.googleapis.com/css2?family={encoded}:wght@{w}&display=swap")
}

fn is_built_in_alias(name: &str) -> bool {
    matches!(
        name.trim().to_ascii_lowercase().as_str(),
        "" | "sans" | "default" | "instrument" | "mono" | "monospace"
    )
}

fn load_local_if_exists(spec: &str) -> Option<Vec<u8>> {
    let p = Path::new(spec);
    if (spec.contains('.') || spec.contains('/') || spec.contains('\\')) && p.is_file() {
        return fs::read(p).ok();
    }
    None
}

fn download_bytes(url: &str, user_agent: &str, max_bytes: u64) -> Option<Vec<u8>> {
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(8)))
        .build()
        .new_agent();
    let resp = agent
        .get(url)
        .header("User-Agent", user_agent)
        .call()
        .ok()?;
    let body = resp
        .into_body()
        .with_config()
        .limit(max_bytes)
        .read_to_vec()
        .ok()?;
    Some(body)
}

/// Resolves raw `.ttf`/`.otf` bytes for a requested font family and weight.
/// Returns `None` for built-in aliases or if offline/unavailable.
pub fn resolve_font_bytes(family: &str, weight: u16) -> Option<Vec<u8>> {
    let trimmed = family.trim();
    if is_built_in_alias(trimmed) {
        return None;
    }
    if let Some(bytes) = load_local_if_exists(trimmed) {
        return Some(bytes);
    }

    let slug = font_slug(trimmed);
    if slug.is_empty() {
        return None;
    }
    let w = normalize_weight(weight);
    let dir = cache_dir();
    let cached = dir.join(format!("{slug}-{w}.ttf"));
    if cached.is_file() {
        if let Ok(bytes) = fs::read(&cached) {
            if !bytes.is_empty() {
                return Some(bytes);
            }
        }
    }

    // Opt-out guard for fully offline runs/tests
    if std::env::var("MDE_NO_FONT_DOWNLOAD").is_ok() {
        return None;
    }

    let css_url = google_fonts_css_url(trimmed, w);
    let css_bytes = download_bytes(&css_url, TTF_USER_AGENT, 256 * 1024)?;
    let css = String::from_utf8(css_bytes).ok()?;
    let font_url = extract_font_url(&css)?;
    let font_bytes = download_bytes(&font_url, TTF_USER_AGENT, 16 * 1024 * 1024)?;
    if font_bytes.len() < 1024 {
        return None;
    }

    // Validate header before caching
    harfrust::Font::new(font_bytes.clone(), 0)?;

    if fs::create_dir_all(&dir).is_ok() {
        let tmp = dir.join(format!("{slug}-{w}.{}.tmp", std::process::id()));
        if fs::write(&tmp, &font_bytes).is_ok() {
            let _ = fs::rename(&tmp, &cached);
        }
    }
    Some(font_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_and_weight_normalization() {
        assert_eq!(font_slug("Plus Jakarta Sans"), "plus-jakarta-sans");
        assert_eq!(font_slug("  JetBrains_Mono! "), "jetbrains-mono");
        assert_eq!(normalize_weight(0), 400);
        assert_eq!(normalize_weight(750), 800);
        assert_eq!(normalize_weight(1200), 900);
    }

    #[test]
    fn extracts_ttf_url_from_google_fonts_css() {
        let css = r#"
@font-face {
  font-family: 'Inter';
  font-style: normal;
  font-weight: 800;
  src: url(https://fonts.gstatic.com/s/inter/v18/abc.ttf) format('truetype');
}
"#;
        assert_eq!(
            extract_font_url(css).as_deref(),
            Some("https://fonts.gstatic.com/s/inter/v18/abc.ttf")
        );
        assert_eq!(
            google_fonts_css_url("Space Grotesk", 700),
            "https://fonts.googleapis.com/css2?family=Space+Grotesk:wght@700&display=swap"
        );
    }
}

//! Remote plugin catalog: fetch, cache, verify SHA-256, and safely extract `.tar.gz` plugin archives.
//!
//! Extracted plugins are registered with MCP servers disabled by default (same trust model as local folders).

use ms_core::langue::l;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

/// Max files extracted from a single plugin archive.
pub const MAX_FICHIERS: usize = 5_000;
/// Max total extracted bytes from a single plugin archive (100 MB).
pub const MAX_OCTETS: u64 = 100 * 1024 * 1024;
/// Max downloaded archive bytes (50 MB).
pub const MAX_ARCHIVE: u64 = 50 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogueEntree {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub archive_url: String,
    pub sha256: String,
    #[serde(default)]
    pub skills_count: usize,
    #[serde(default)]
    pub mcp_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Catalogue {
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub entries: Vec<CatalogueEntree>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceCatalogue {
    pub url: Option<String>,
}

impl SourceCatalogue {
    /// Resolves the configured catalog URL: `MDE_PLUGIN_CATALOGUE_URL` overrides the saved setting.
    pub fn effective(saved: Option<&str>) -> Option<String> {
        std::env::var("MDE_PLUGIN_CATALOGUE_URL")
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .or_else(|| {
                saved
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
            })
    }
}

fn cache_path(data_dir: &Path) -> PathBuf {
    data_dir.join("catalogue-plugins.json")
}

pub fn parse_catalogue(json: &str) -> Result<Catalogue, String> {
    let cat: Catalogue = serde_json::from_str(json).map_err(|e| {
        format!(
            "{}: {e}",
            l("Catalogue illisible", "Catalog could not be read")
        )
    })?;
    Ok(cat)
}

pub fn charge_cache(data_dir: &Path) -> Option<Catalogue> {
    let raw = std::fs::read_to_string(cache_path(data_dir)).ok()?;
    parse_catalogue(&raw).ok()
}

pub fn sauve_cache(data_dir: &Path, cat: &Catalogue) -> Result<(), String> {
    std::fs::create_dir_all(data_dir).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(cat).map_err(|e| e.to_string())?;
    let path = cache_path(data_dir);
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
    std::fs::rename(tmp, path).map_err(|e| e.to_string())
}

/// Only `https://`: in plain `http://` anyone on the network could change the list, and with it the
/// fingerprint that the archive is checked against.
pub fn adresse_sure(url: &str) -> bool {
    let url = url.trim();
    url.len() > "https://".len()
        && url[..8].eq_ignore_ascii_case("https://")
        && !url.contains(char::is_whitespace)
}

pub fn cherche_catalogue(url: &str) -> Result<Catalogue, String> {
    let url = url.trim();
    if !adresse_sure(url) {
        return Err(l(
            "L’adresse du catalogue doit commencer par https://.",
            "The catalog URL must start with https://.",
        )
        .into());
    }
    let resp = ureq::get(url).call().map_err(|e| {
        format!(
            "{}: {e}",
            l("Catalogue inaccessible", "Catalog unreachable")
        )
    })?;
    let mut body = String::new();
    resp.into_body()
        .into_reader()
        .take(4 * 1024 * 1024)
        .read_to_string(&mut body)
        .map_err(|e| e.to_string())?;
    parse_catalogue(&body)
}

pub fn telecharge_octets(url: &str) -> Result<Vec<u8>, String> {
    let url = url.trim();
    if !adresse_sure(url) {
        return Err(l(
            "L’adresse de l’archive doit commencer par https://.",
            "The archive URL must start with https://.",
        )
        .into());
    }
    let resp = ureq::get(url)
        .call()
        .map_err(|e| format!("{}: {e}", l("Téléchargement impossible", "Download failed")))?;
    let mut out = Vec::new();
    resp.into_body()
        .into_reader()
        .take(MAX_ARCHIVE + 1)
        .read_to_end(&mut out)
        .map_err(|e| e.to_string())?;
    if out.len() as u64 > MAX_ARCHIVE {
        return Err(l(
            "Archive trop lourde (50 Mo maximum).",
            "Archive too large (50 MB maximum).",
        )
        .into());
    }
    Ok(out)
}

fn hex_sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut s = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && matches!(
            Path::new(id).components().collect::<Vec<_>>()[..],
            [Component::Normal(_)]
        )
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn safe_rel_path(raw: &Path) -> Result<PathBuf, String> {
    if raw.is_absolute() {
        return Err(l(
            "Chemin absolu interdit dans l’archive.",
            "Absolute path rejected in archive.",
        )
        .into());
    }
    let mut out = PathBuf::new();
    for c in raw.components() {
        match c {
            Component::Normal(p) => out.push(p),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(l(
                    "Chemin hors du dossier interdit dans l’archive.",
                    "Path traversal rejected in archive.",
                )
                .into());
            }
        }
    }
    Ok(out)
}

/// Verifies SHA-256 hex digest (case-insensitive), rejects symlinks and path traversal,
/// enforces file count and extracted size limits, and extracts into `plugins_dir.join(id)`.
pub fn installe_archive_tar_gz(
    bytes: &[u8],
    expected_sha256: &str,
    id: &str,
    plugins_dir: &Path,
) -> Result<PathBuf, String> {
    if !valid_id(id) {
        return Err(l("Identifiant de plugin invalide.", "Invalid plugin id.").into());
    }
    let expected = expected_sha256.trim().to_ascii_lowercase();
    let actual = hex_sha256(bytes);
    if expected.len() != 64 || actual != expected {
        return Err(l(
            "Empreinte SHA-256 invalide : archive refusée.",
            "SHA-256 mismatch: archive rejected.",
        )
        .into());
    }
    let dest = plugins_dir.join(id);
    if dest.exists() {
        return Err(l(
            "Ce plugin est déjà installé. Retire-le d’abord pour le mettre à jour.",
            "This plugin is already installed. Remove it first to update it.",
        )
        .into());
    }
    std::fs::create_dir_all(plugins_dir).map_err(|e| e.to_string())?;
    let staging = plugins_dir.join(format!(".tmp-{id}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging).map_err(|e| e.to_string())?;

    let result = (|| -> Result<(), String> {
        let gz = flate2::read::GzDecoder::new(std::io::Cursor::new(bytes));
        let mut archive = tar::Archive::new(gz);
        let entries = archive.entries().map_err(|e| e.to_string())?;
        let mut files = 0usize;
        let mut total_bytes = 0u64;

        for entry in entries {
            let mut entry = entry.map_err(|e| e.to_string())?;
            let kind = entry.header().entry_type();
            if kind.is_symlink() || kind.is_hard_link() {
                return Err(l(
                    "Lien symbolique interdit dans l’archive.",
                    "Symlink rejected in archive.",
                )
                .into());
            }
            let rel = safe_rel_path(&entry.path().map_err(|e| e.to_string())?)?;
            if rel.as_os_str().is_empty() {
                continue;
            }
            let out_path = staging.join(&rel);
            if kind.is_dir() {
                std::fs::create_dir_all(&out_path).map_err(|e| e.to_string())?;
                continue;
            }
            if !kind.is_file() {
                continue;
            }
            files += 1;
            if files > MAX_FICHIERS {
                return Err(l(
                    "Trop de fichiers dans l’archive (5 000 maximum).",
                    "Too many files in archive (5,000 maximum).",
                )
                .into());
            }
            if let Some(parent) = out_path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let mut out = std::fs::File::create(&out_path).map_err(|e| e.to_string())?;
            let mut buf = [0u8; 8192];
            loop {
                let n = entry.read(&mut buf).map_err(|e| e.to_string())?;
                if n == 0 {
                    break;
                }
                total_bytes = total_bytes.saturating_add(n as u64);
                if total_bytes > MAX_OCTETS {
                    return Err(l(
                        "Contenu extrait trop lourd (100 Mo maximum).",
                        "Extracted content too large (100 MB maximum).",
                    )
                    .into());
                }
                use std::io::Write;
                out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    })();

    if let Err(e) = result {
        let _ = std::fs::remove_dir_all(&staging);
        return Err(e);
    }

    // If the archive wrapped everything inside a single top-level directory, unwrap it if needed.
    let mut top = std::fs::read_dir(&staging)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect::<Vec<_>>();
    let source = if !staging.join(".claude-plugin/plugin.json").is_file()
        && top.len() == 1
        && top[0].is_dir()
        && top[0].join(".claude-plugin/plugin.json").is_file()
    {
        top.pop().unwrap()
    } else {
        staging.clone()
    };

    std::fs::rename(&source, &dest).map_err(|e| {
        let _ = std::fs::remove_dir_all(&staging);
        e.to_string()
    })?;
    if source != staging {
        let _ = std::fs::remove_dir_all(&staging);
    }
    Ok(dest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{write::GzEncoder, Compression};

    fn make_tar_gz(build: impl FnOnce(&mut tar::Builder<GzEncoder<Vec<u8>>>)) -> Vec<u8> {
        let enc = GzEncoder::new(Vec::new(), Compression::default());
        let mut tar = tar::Builder::new(enc);
        build(&mut tar);
        tar.into_inner().unwrap().finish().unwrap()
    }

    fn append_file(tar: &mut tar::Builder<GzEncoder<Vec<u8>>>, path: &str, data: &[u8]) {
        let mut h = tar::Header::new_gnu();
        h.set_size(data.len() as u64);
        h.set_mode(0o644);
        h.set_cksum();
        tar.append_data(&mut h, path, data).unwrap();
    }

    #[test]
    fn only_https_addresses_are_followed() {
        for bon in [
            "https://exemple.org/catalogue.json",
            "HTTPS://exemple.org/a.tar.gz",
            "  https://a.b/c  ",
        ] {
            assert!(adresse_sure(bon), "{bon:?}");
        }
        for mal in [
            "http://exemple.org/catalogue.json",
            "ftp://a/b",
            "https://",
            "https://a b",
            "file:///etc/passwd",
            "",
        ] {
            assert!(!adresse_sure(mal), "{mal:?}");
        }
        assert!(cherche_catalogue("http://exemple.org/c.json").is_err());
        assert!(telecharge_octets("http://exemple.org/a.tar.gz").is_err());
    }

    #[test]
    fn parses_catalog_json() {
        let json = r#"{
            "version": 1,
            "entries": [{
                "id": "demo-pack",
                "name": "Demo Pack",
                "description": "Adds demo skills",
                "version": "1.0.0",
                "author": "Motion",
                "tags": ["motion"],
                "archive_url": "https://example.com/demo.tar.gz",
                "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "skills_count": 2,
                "mcp_count": 1
            }]
        }"#;
        let cat = parse_catalogue(json).unwrap();
        assert_eq!(cat.version, 1);
        assert_eq!(cat.entries.len(), 1);
        assert_eq!(cat.entries[0].id, "demo-pack");
    }

    #[test]
    fn installs_valid_tar_gz_and_rejects_bad_hash() {
        let archive = make_tar_gz(|tar| {
            append_file(
                tar,
                ".claude-plugin/plugin.json",
                br#"{"name":"Demo","description":"d"}"#,
            );
            append_file(tar, "skills/s1/SKILL.md", b"---\nname: s1\n---\n");
        });
        let good = hex_sha256(&archive);
        let dir = std::env::temp_dir().join(format!("ms-cat-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);

        assert!(installe_archive_tar_gz(&archive, &"0".repeat(64), "demo", &dir).is_err());
        let installed =
            installe_archive_tar_gz(&archive, &good.to_ascii_uppercase(), "demo", &dir).unwrap();
        assert!(installed.join(".claude-plugin/plugin.json").is_file());
        assert!(installed.join("skills/s1/SKILL.md").is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn append_raw_path(tar: &mut tar::Builder<GzEncoder<Vec<u8>>>, path: &str, data: &[u8]) {
        let mut h = tar::Header::new_gnu();
        let name = &mut h.as_old_mut().name;
        let bytes = path.as_bytes();
        name[..bytes.len()].copy_from_slice(bytes);
        h.set_size(data.len() as u64);
        h.set_mode(0o644);
        h.set_cksum();
        tar.append(&h, data).unwrap();
    }

    #[test]
    fn rejects_path_traversal_and_invalid_id() {
        let bad = make_tar_gz(|tar| {
            append_raw_path(tar, "../evil.txt", b"nope");
        });
        let hash = hex_sha256(&bad);
        let dir = std::env::temp_dir().join(format!("ms-cat-trav-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(installe_archive_tar_gz(&bad, &hash, "demo", &dir).is_err());
        assert!(installe_archive_tar_gz(&bad, &hash, "../demo", &dir).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

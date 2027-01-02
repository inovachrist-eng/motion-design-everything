//! Remote plugin catalog: fetch, cache, verify Ed25519 signature and SHA-256, and safely extract `.tar.gz` plugin archives.
//!
//! Extracted plugins are registered with MCP servers disabled by default (same trust model as local folders).

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use ed25519_dalek::{Signature, VerifyingKey};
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
/// Max downloaded catalog JSON bytes (4 MB).
pub const MAX_CATALOGUE: u64 = 4 * 1024 * 1024;
/// Max downloaded detached `.sig` bytes (4 KB).
pub const MAX_SIGNATURE: u64 = 4 * 1024;

/// Env var holding the Ed25519 public key (32 bytes, standard base64) used to verify remote plugin catalogs.
pub const ENV_CLE_PUBLIQUE: &str = "MDE_PLUGIN_CATALOGUE_PUBKEY";
/// Env var holding a path to a file containing the Ed25519 public key (comments starting with `#` ignored).
pub const ENV_CLE_PUBLIQUE_FICHIER: &str = "MDE_PLUGIN_CATALOGUE_PUBKEY_FILE";

/// Reason a detached Ed25519 signature check was refused (mirrors `ms_maj::cle::Refus`).
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum RefusSignature {
    /// No public key is configured.
    SansCle,
    /// The catalog carries no detached `.sig` signature.
    SansSignature,
    /// The signature is not 64 bytes in valid base64.
    Illisible,
    /// Signed by another key, or the catalog bytes changed after signing.
    Fausse,
}

impl RefusSignature {
    /// User-facing localized error message.
    pub fn message(self) -> &'static str {
        match self {
            Self::SansCle => l(
                "Aucune clé publique n’est configurée pour vérifier le catalogue.",
                "No public key is configured to verify the catalog.",
            ),
            Self::SansSignature => l(
                "Catalogue refusé : signature Ed25519 (.sig) manquante.",
                "Catalog rejected: missing Ed25519 (.sig) signature.",
            ),
            Self::Illisible => l(
                "Catalogue refusé : signature Ed25519 illisible.",
                "Catalog rejected: malformed Ed25519 signature.",
            ),
            Self::Fausse => l(
                "Catalogue refusé : signature Ed25519 invalide (fichier modifié ou mauvaise clé).",
                "Catalog rejected: invalid Ed25519 signature (tampered file or wrong key).",
            ),
        }
    }
}

/// Parses the first non-empty, non-comment (`#`) line as a 32-byte Ed25519 public key in standard base64
/// (same convention as `ms_maj::cle::depuis`).
pub fn cle_depuis(texte: &str) -> Option<VerifyingKey> {
    let ligne = texte
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#'))?;
    let b: [u8; 32] = B64.decode(ligne).ok()?.try_into().ok()?;
    VerifyingKey::from_bytes(&b).ok()
}

/// Resolves an optional configured Ed25519 public key from `MDE_PLUGIN_CATALOGUE_PUBKEY`
/// or `MDE_PLUGIN_CATALOGUE_PUBKEY_FILE`. Returns `Err` if configured but unreadable or invalid.
pub fn cle_publique_configuree() -> Result<Option<VerifyingKey>, String> {
    if let Ok(val) = std::env::var(ENV_CLE_PUBLIQUE) {
        let val = val.trim();
        if !val.is_empty() {
            return cle_depuis(val).map(Some).ok_or_else(|| {
                l(
                    "Clé publique de catalogue invalide (MDE_PLUGIN_CATALOGUE_PUBKEY).",
                    "Invalid catalog public key (MDE_PLUGIN_CATALOGUE_PUBKEY).",
                )
                .into()
            });
        }
    }
    if let Ok(path) = std::env::var(ENV_CLE_PUBLIQUE_FICHIER) {
        let path = path.trim();
        if !path.is_empty() {
            let content = std::fs::read_to_string(path).map_err(|e| {
                format!(
                    "{}: {e}",
                    l(
                        "Impossible de lire la clé publique du catalogue",
                        "Could not read catalog public key file",
                    )
                )
            })?;
            return cle_depuis(&content).map(Some).ok_or_else(|| {
                l(
                    "Clé publique de catalogue invalide (MDE_PLUGIN_CATALOGUE_PUBKEY_FILE).",
                    "Invalid catalog public key (MDE_PLUGIN_CATALOGUE_PUBKEY_FILE).",
                )
                .into()
            });
        }
    }
    Ok(None)
}

/// Verifies a detached base64 Ed25519 signature over the exact raw catalog bytes (mirrors `ms_maj::cle::verifie`).
pub fn verifie_signature(
    cle: Option<&VerifyingKey>,
    octets: &[u8],
    signature: Option<&str>,
) -> Result<(), RefusSignature> {
    let cle = cle.ok_or(RefusSignature::SansCle)?;
    let signature = signature
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or(RefusSignature::SansSignature)?;
    let b: [u8; 64] = B64
        .decode(signature)
        .ok()
        .and_then(|b| b.try_into().ok())
        .ok_or(RefusSignature::Illisible)?;
    cle.verify_strict(octets, &Signature::from_bytes(&b))
        .map_err(|_| RefusSignature::Fausse)
}

/// Builds the detached `.sig` URL next to a catalog URL, preserving any query string or fragment.
pub fn url_signature(catalog_url: &str) -> String {
    let url = catalog_url.trim();
    if let Some(pos) = url.find(['?', '#']) {
        let (base, suffix) = url.split_at(pos);
        format!("{base}.sig{suffix}")
    } else {
        format!("{url}.sig")
    }
}

/// Parses catalog JSON bytes, requiring a valid detached Ed25519 signature whenever `cle` is `Some`.
pub fn parse_catalogue_verifie(
    octets: &[u8],
    signature: Option<&str>,
    cle: Option<&VerifyingKey>,
) -> Result<Catalogue, String> {
    if let Some(cle) = cle {
        verifie_signature(Some(cle), octets, signature).map_err(|r| r.message().to_owned())?;
    }
    let json = std::str::from_utf8(octets).map_err(|e| {
        format!(
            "{}: {e}",
            l("Catalogue illisible", "Catalog could not be read")
        )
    })?;
    parse_catalogue(json)
}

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
    let cle = cle_publique_configuree()?;
    cherche_catalogue_avec_cle(url, cle.as_ref())
}

/// Fetches a remote HTTPS catalog and, when `cle` is `Some`, fetches `<url>.sig` and requires a valid
/// detached Ed25519 signature over the exact catalog bytes.
pub fn cherche_catalogue_avec_cle(
    url: &str,
    cle: Option<&VerifyingKey>,
) -> Result<Catalogue, String> {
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
    let mut body = Vec::new();
    resp.into_body()
        .into_reader()
        .take(MAX_CATALOGUE + 1)
        .read_to_end(&mut body)
        .map_err(|e| e.to_string())?;
    if body.len() as u64 > MAX_CATALOGUE {
        return Err(l(
            "Catalogue trop lourd (4 Mo maximum).",
            "Catalog too large (4 MB maximum).",
        )
        .into());
    }
    let signature = if cle.is_some() {
        let sig_url = url_signature(url);
        if !adresse_sure(&sig_url) {
            return Err(l(
                "L’adresse de la signature doit commencer par https://.",
                "The signature URL must start with https://.",
            )
            .into());
        }
        let resp = ureq::get(&sig_url)
            .call()
            .map_err(|e| format!("{} ({e})", RefusSignature::SansSignature.message()))?;
        let mut sig_bytes = Vec::new();
        resp.into_body()
            .into_reader()
            .take(MAX_SIGNATURE + 1)
            .read_to_end(&mut sig_bytes)
            .map_err(|e| e.to_string())?;
        if sig_bytes.len() as u64 > MAX_SIGNATURE {
            return Err(RefusSignature::Illisible.message().into());
        }
        let sig = std::str::from_utf8(&sig_bytes)
            .map_err(|_| RefusSignature::Illisible.message().to_owned())?;
        Some(sig.to_owned())
    } else {
        None
    };
    parse_catalogue_verifie(&body, signature.as_deref(), cle)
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

    const SAMPLE_CATALOG: &[u8] = br#"{
        "version": 1,
        "entries": [{
            "id": "signed-pack",
            "name": "Signed Pack",
            "archive_url": "https://example.com/signed.tar.gz",
            "sha256": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
        }]
    }"#;

    fn test_keypair(seed: u8) -> (ed25519_dalek::SigningKey, VerifyingKey) {
        let signing = ed25519_dalek::SigningKey::from_bytes(&[seed; 32]);
        let verifying = signing.verifying_key();
        (signing, verifying)
    }

    fn sign_b64(signing: &ed25519_dalek::SigningKey, bytes: &[u8]) -> String {
        use ed25519_dalek::Signer;
        let sig: Signature = signing.sign(bytes);
        B64.encode(sig.to_bytes())
    }

    #[test]
    fn key_parser_ignores_comments_and_whitespace() {
        let (_, vk) = test_keypair(7);
        let b64 = B64.encode(vk.to_bytes());
        let with_comments = format!("# Plugin catalog key\n\n  {b64}  \n");
        assert_eq!(cle_depuis(&with_comments), Some(vk));
        assert!(cle_depuis("# only a comment\n\n").is_none());
        assert!(cle_depuis("not-base64!!!").is_none());
        assert!(cle_depuis(&B64.encode([0u8; 16])).is_none());
    }

    #[test]
    fn url_signature_preserves_query_and_fragment() {
        assert_eq!(
            url_signature("https://example.com/catalog.json"),
            "https://example.com/catalog.json.sig"
        );
        assert_eq!(
            url_signature("https://example.com/catalog.json?v=2"),
            "https://example.com/catalog.json.sig?v=2"
        );
        assert_eq!(
            url_signature("https://example.com/catalog.json#latest"),
            "https://example.com/catalog.json.sig#latest"
        );
    }

    #[test]
    fn valid_signed_catalog_is_accepted() {
        let (sk, vk) = test_keypair(1);
        let sig = format!("  {}\n", sign_b64(&sk, SAMPLE_CATALOG));
        assert_eq!(
            verifie_signature(Some(&vk), SAMPLE_CATALOG, Some(&sig)),
            Ok(())
        );
        let cat = parse_catalogue_verifie(SAMPLE_CATALOG, Some(&sig), Some(&vk)).unwrap();
        assert_eq!(cat.version, 1);
        assert_eq!(cat.entries.len(), 1);
        assert_eq!(cat.entries[0].id, "signed-pack");
    }

    #[test]
    fn tampered_catalog_is_rejected() {
        let (sk, vk) = test_keypair(2);
        let sig = sign_b64(&sk, SAMPLE_CATALOG);
        let mut tampered = SAMPLE_CATALOG.to_vec();
        let pos = tampered.iter().position(|b| *b == b'b').unwrap();
        tampered[pos] = b'c';
        assert_eq!(
            verifie_signature(Some(&vk), &tampered, Some(&sig)),
            Err(RefusSignature::Fausse)
        );
        assert!(parse_catalogue_verifie(&tampered, Some(&sig), Some(&vk)).is_err());
    }

    #[test]
    fn missing_signature_is_rejected() {
        let (_, vk) = test_keypair(3);
        assert_eq!(
            verifie_signature(Some(&vk), SAMPLE_CATALOG, None),
            Err(RefusSignature::SansSignature)
        );
        assert_eq!(
            verifie_signature(Some(&vk), SAMPLE_CATALOG, Some("   \n")),
            Err(RefusSignature::SansSignature)
        );
        assert!(parse_catalogue_verifie(SAMPLE_CATALOG, None, Some(&vk)).is_err());
    }

    #[test]
    fn wrong_key_is_rejected() {
        let (sk, _) = test_keypair(4);
        let (_, other_vk) = test_keypair(5);
        let sig = sign_b64(&sk, SAMPLE_CATALOG);
        assert_eq!(
            verifie_signature(Some(&other_vk), SAMPLE_CATALOG, Some(&sig)),
            Err(RefusSignature::Fausse)
        );
        assert!(parse_catalogue_verifie(SAMPLE_CATALOG, Some(&sig), Some(&other_vk)).is_err());
    }

    #[test]
    fn malformed_base64_signature_is_rejected() {
        let (_, vk) = test_keypair(6);
        assert_eq!(
            verifie_signature(Some(&vk), SAMPLE_CATALOG, Some("pas-du-base64!!!")),
            Err(RefusSignature::Illisible)
        );
        assert_eq!(
            verifie_signature(Some(&vk), SAMPLE_CATALOG, Some(&B64.encode([0u8; 32]))),
            Err(RefusSignature::Illisible)
        );
        assert_eq!(
            verifie_signature(None, SAMPLE_CATALOG, Some("AAAA")),
            Err(RefusSignature::SansCle)
        );
        assert!(parse_catalogue_verifie(SAMPLE_CATALOG, Some("invalid!"), Some(&vk)).is_err());
    }

    #[test]
    fn unkeyed_parse_keeps_local_mode_working() {
        let cat = parse_catalogue_verifie(SAMPLE_CATALOG, None, None).unwrap();
        assert_eq!(cat.entries[0].id, "signed-pack");
    }
}

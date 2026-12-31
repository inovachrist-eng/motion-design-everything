//! v0.7.6 audit tests for remote plugin catalog parsing, caching, SHA-256 checks, and safe tar.gz extraction.

use flate2::write::GzEncoder;
use flate2::Compression;
use ms_agents::catalogue::{
    charge_cache, installe_archive_tar_gz, parse_catalogue, sauve_cache, Catalogue, CatalogueEntree,
};
use sha2::{Digest, Sha256};
use std::io::Write;
use std::path::PathBuf;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ms-v076-cat-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn make_tar_gz(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut tar_buf = Vec::new();
    {
        let mut builder = tar::Builder::new(&mut tar_buf);
        for (path, content) in entries {
            let mut header = tar::Header::new_gnu();
            let name = &mut header.as_old_mut().name;
            let bytes = path.as_bytes();
            name[..bytes.len()].copy_from_slice(bytes);
            header.set_size(content.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            builder
                .append(&header, std::io::Cursor::new(*content))
                .unwrap();
        }
        builder.finish().unwrap();
    }
    let mut gz = GzEncoder::new(Vec::new(), Compression::default());
    gz.write_all(&tar_buf).unwrap();
    gz.finish().unwrap()
}

#[test]
fn catalogue_json_parses_and_cache_roundtrips() {
    let raw = r#"{
        "version": 1,
        "entries": [
            {
                "id": "demo-plugin",
                "name": "Demo Plugin",
                "description": "Test plugin",
                "version": "1.0.0",
                "author": "Motion Studio",
                "tags": ["test", "ui"],
                "archive_url": "https://example.com/demo-plugin.tar.gz",
                "sha256": "deadbeef",
                "skills_count": 2,
                "mcp_count": 1
            }
        ]
    }"#;

    let cat: Catalogue = parse_catalogue(raw).expect("catalogue JSON should parse");
    assert_eq!(cat.entries.len(), 1);
    let e: &CatalogueEntree = &cat.entries[0];
    assert_eq!(e.id, "demo-plugin");
    assert_eq!(e.skills_count, 2);
    assert_eq!(e.mcp_count, 1);

    let dir = temp_dir("cache");
    sauve_cache(&dir, &cat).expect("cache should save");
    let loaded = charge_cache(&dir).expect("cache should load");
    assert_eq!(loaded.entries.len(), 1);
    assert_eq!(loaded.entries[0].id, "demo-plugin");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn installe_archive_verifies_sha256_and_blocks_traversal() {
    let dir = temp_dir("extract");
    let plugins_dir = dir.join("plugins");

    let valid_gz = make_tar_gz(&[
        (
            ".claude-plugin/plugin.json",
            br#"{"name":"sample","version":"0.1.0"}"#,
        ),
        ("skills/hello/SKILL.md", b"# Hello"),
    ]);
    let digest = sha256_hex(&valid_gz);

    // Tampered SHA-256 must fail.
    let bad = installe_archive_tar_gz(
        &valid_gz,
        "0000000000000000000000000000000000000000000000000000000000000000",
        "sample",
        &plugins_dir,
    );
    assert!(bad.is_err(), "tampered SHA-256 must be rejected");

    // Valid SHA-256 extracts cleanly.
    let installed = installe_archive_tar_gz(&valid_gz, &digest, "sample", &plugins_dir)
        .expect("valid archive should install");
    assert!(installed.join(".claude-plugin/plugin.json").exists());
    assert!(installed.join("skills/hello/SKILL.md").exists());

    // Path traversal entry must be rejected.
    let evil_gz = make_tar_gz(&[("../escape.txt", b"evil")]);
    let evil_digest = sha256_hex(&evil_gz);
    let escaped = installe_archive_tar_gz(&evil_gz, &evil_digest, "evil", &plugins_dir);
    assert!(escaped.is_err(), "path traversal entry must be rejected");
    assert!(!plugins_dir.join("escape.txt").exists());

    let _ = std::fs::remove_dir_all(&dir);
}

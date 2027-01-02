//! Resilient update checks and staged integrity verification (inspired by `aqui-studio/src/maj.js`).
//!
//! Adds offline fallback, in-flight deduplication, engine `socle`/ABI compatibility checks,
//! clear error classification (network / rate-limit / signature), and SHA-256 verification of
//! `.nouveau` before any swap on restart.

use crate::manifeste::Manifeste;
use crate::offre::{self, Maniere, Nouvelle, Offre, Pourquoi};
use crate::place;
use crate::reglage::Canal;
use sha2::{Digest, Sha256};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// Outcome of a resilient update check that never panics or breaks offline usage.
#[derive(Debug, Clone)]
pub enum UpdateCheckOutcome {
    UpToDate,
    Available(Nouvelle),
    FullInstallerRequired { version: String, notes: String },
    OfflineFallback { reason: String },
}

/// High-level classification of an update check error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateErrorKind {
    Offline,
    RateLimited,
    SignatureInvalid,
    Other,
}

/// Classifies an error string returned by the network/signature layer.
pub fn classify_update_error(err: &str) -> UpdateErrorKind {
    let lower = err.to_lowercase();
    if lower.contains("signature") || lower.contains("non sign") || lower.contains("fausse") {
        UpdateErrorKind::SignatureInvalid
    } else if lower.contains("429")
        || lower.contains("rate limit")
        || lower.contains("trop de demandes")
        || lower.contains("quota")
    {
        UpdateErrorKind::RateLimited
    } else if lower.contains("dns")
        || lower.contains("connect")
        || lower.contains("timeout")
        || lower.contains("network")
        || lower.contains("réseau")
        || lower.contains("internet")
        || lower.contains("injoignable")
        || lower.contains("offline")
        || lower.contains("hors-ligne")
    {
        UpdateErrorKind::Offline
    } else {
        UpdateErrorKind::Other
    }
}

static CHECK_IN_FLIGHT: AtomicBool = AtomicBool::new(false);
static LAST_OUTCOME: Mutex<Option<UpdateCheckOutcome>> = Mutex::new(None);

/// Checks if a release's `socle` (engine ABI/base identifier), when declared, matches the running `socle`.
pub fn socle_compatible(current_socle: Option<&str>, target_socle: Option<&str>) -> bool {
    match (current_socle, target_socle) {
        (Some(cur), Some(tgt)) if !cur.trim().is_empty() && !tgt.trim().is_empty() => {
            cur.trim() == tgt.trim()
        }
        _ => true,
    }
}

/// Performs a resilient update check:
/// - Respects `MDE_SANS_MISE_A_JOUR` (clean offline fallback without network calls).
/// - Deduplicates concurrent calls via an atomic in-flight guard.
/// - Checks optional `socle`/ABI compatibility (`FullInstallerRequired` on mismatch).
/// - Classifies network, rate-limit, and signature failures into `OfflineFallback`.
pub fn check_update_resilient(
    ici: &str,
    dossier: Option<&Path>,
    canal: Canal,
    source_url: Option<&str>,
    current_socle: Option<&str>,
) -> UpdateCheckOutcome {
    if std::env::var_os("MDE_SANS_MISE_A_JOUR").is_some() {
        return UpdateCheckOutcome::OfflineFallback {
            reason: "update checks disabled by MDE_SANS_MISE_A_JOUR".to_owned(),
        };
    }

    if CHECK_IN_FLIGHT
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        if let Ok(guard) = LAST_OUTCOME.lock() {
            if let Some(ref cached) = *guard {
                return cached.clone();
            }
        }
        return UpdateCheckOutcome::OfflineFallback {
            reason: "update check already in progress".to_owned(),
        };
    }

    let outcome = run_check_inner(ici, dossier, canal, source_url, current_socle);
    if let Ok(mut guard) = LAST_OUTCOME.lock() {
        *guard = Some(outcome.clone());
    }
    CHECK_IN_FLIGHT.store(false, Ordering::SeqCst);
    outcome
}

/// Extracts an optional `socle:<value>` tag declared in release notes.
fn extract_socle_from_notes(notes: &str) -> Option<String> {
    for line in notes.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed
            .strip_prefix("socle:")
            .or_else(|| trimmed.strip_prefix("socle="))
        {
            let val = rest.trim();
            if !val.is_empty() {
                return Some(val.to_owned());
            }
        }
    }
    None
}

fn run_check_inner(
    ici: &str,
    dossier: Option<&Path>,
    canal: Canal,
    source_url: Option<&str>,
    current_socle: Option<&str>,
) -> UpdateCheckOutcome {
    match offre::cherche_avec_source(ici, dossier, canal, source_url) {
        Ok(Offre::AJour) => UpdateCheckOutcome::UpToDate,
        Ok(Offre::Nouvelle(nouvelle)) => {
            if let Maniere::Page(Pourquoi::SignatureFausse) = nouvelle.maniere {
                return UpdateCheckOutcome::OfflineFallback {
                    reason: format!(
                        "signature verification failed for version {}",
                        nouvelle.version
                    ),
                };
            }
            let target_socle = extract_socle_from_notes(&nouvelle.notes);
            if !socle_compatible(current_socle, target_socle.as_deref()) {
                return UpdateCheckOutcome::FullInstallerRequired {
                    version: nouvelle.version,
                    notes: nouvelle.notes,
                };
            }
            UpdateCheckOutcome::Available(nouvelle)
        }
        Err(err) => {
            let reason = match classify_update_error(&err) {
                UpdateErrorKind::Offline => format!("offline mode: {err}"),
                UpdateErrorKind::RateLimited => format!("rate limited by update server: {err}"),
                UpdateErrorKind::SignatureInvalid => format!("signature rejected: {err}"),
                UpdateErrorKind::Other => format!("update check unavailable: {err}"),
            };
            UpdateCheckOutcome::OfflineFallback { reason }
        }
    }
}

/// Checks whether a staged directory (typically `.nouveau`) matches the given [`Manifeste`]:
/// 1. Requires a signature/manifest marker (`signe.json` or `installation.txt`).
/// 2. Verifies every file listed in `manifest.fichiers` exists, has the expected byte size,
///    and matches its lowercase SHA-256 hex digest.
pub fn verify_staged_integrity(staging_dir: &Path, manifest: &Manifeste) -> Result<(), String> {
    if !staging_dir.is_dir() {
        return Err(format!(
            "staging directory does not exist: {}",
            staging_dir.display()
        ));
    }

    let has_signe = staging_dir.join("signe.json").is_file();
    let has_liste = staging_dir.join(place::LISTE).is_file();
    if !has_signe && !has_liste {
        return Err(format!(
            "staging directory lacks manifest/signature marker (signe.json or {})",
            place::LISTE
        ));
    }

    for entry in &manifest.fichiers {
        let full = staging_dir.join(&entry.chemin);
        let meta = std::fs::metadata(&full)
            .map_err(|e| format!("missing staged file '{}': {e}", entry.chemin))?;
        if !meta.is_file() {
            return Err(format!("staged entry is not a file: '{}'", entry.chemin));
        }
        if meta.len() != entry.taille {
            return Err(format!(
                "size mismatch for '{}': expected {} bytes, got {} bytes",
                entry.chemin,
                entry.taille,
                meta.len()
            ));
        }
        let bytes = std::fs::read(&full)
            .map_err(|e| format!("failed to read staged file '{}': {e}", entry.chemin))?;
        let actual = hex::encode(Sha256::digest(&bytes));
        if !actual.eq_ignore_ascii_case(&entry.sha256) {
            return Err(format!(
                "SHA-256 mismatch for '{}': expected {}, got {actual}",
                entry.chemin, entry.sha256
            ));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifeste::{Fichier, FORMAT};

    fn make_manifest(files: Vec<Fichier>) -> Manifeste {
        Manifeste {
            format: FORMAT,
            version: "0.7.8".into(),
            plateforme: "windows-x64".into(),
            paquet: "MotionStudio-windows-x64.pack".into(),
            taille_paquet: 100,
            fichiers: files,
        }
    }

    #[test]
    fn classify_update_error_identifies_categories() {
        assert_eq!(
            classify_update_error("signature fausse"),
            UpdateErrorKind::SignatureInvalid
        );
        assert_eq!(
            classify_update_error("HTTP 429 rate limit exceeded"),
            UpdateErrorKind::RateLimited
        );
        assert_eq!(
            classify_update_error("failed to connect: timeout"),
            UpdateErrorKind::Offline
        );
        assert_eq!(
            classify_update_error("unexpected JSON"),
            UpdateErrorKind::Other
        );
    }

    #[test]
    fn socle_compatible_checks_mismatch() {
        assert!(socle_compatible(None, None));
        assert!(socle_compatible(Some("v1"), None));
        assert!(socle_compatible(Some("v1"), Some("v1")));
        assert!(!socle_compatible(Some("v1"), Some("v2")));
    }

    #[test]
    fn verify_staged_integrity_accepts_valid_and_rejects_tampered() {
        let tmp = std::env::temp_dir().join(format!("ms-maj-resilient-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let payload = b"hello motion studio";
        let sha = hex::encode(Sha256::digest(payload));
        std::fs::write(tmp.join("app.bin"), payload).unwrap();

        let manifest = make_manifest(vec![Fichier {
            chemin: "app.bin".into(),
            taille: payload.len() as u64,
            sha256: sha,
            lance: false,
            debut: 0,
            serre: 10,
        }]);

        // Missing signe.json / installation.txt must fail.
        assert!(verify_staged_integrity(&tmp, &manifest).is_err());

        // Adding signe.json passes verification.
        std::fs::write(tmp.join("signe.json"), b"{}").unwrap();
        assert!(verify_staged_integrity(&tmp, &manifest).is_ok());

        // Tampering with file bytes must fail SHA-256 check.
        std::fs::write(tmp.join("app.bin"), b"corrupted!! studio!").unwrap();
        let err = verify_staged_integrity(&tmp, &manifest).unwrap_err();
        assert!(err.contains("SHA-256 mismatch"), "got: {err}");

        // Wrong size must fail size check.
        std::fs::write(tmp.join("app.bin"), b"short").unwrap();
        let err = verify_staged_integrity(&tmp, &manifest).unwrap_err();
        assert!(err.contains("size mismatch"), "got: {err}");

        let _ = std::fs::remove_dir_all(&tmp);
    }
}

//! The owner's key. Its public half is built into the program, its private half lives in a secret of the
//! repository: a list that is not signed by it is never installed, wherever it comes from.

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use ed25519_dalek::{Signature, VerifyingKey};

const CLE: &str = include_str!("../cle-publique.txt");

/// The key of the owner, once it is written in `cle-publique.txt`.
pub fn publique() -> Option<VerifyingKey> {
    depuis(CLE)
}

/// The first line that is not a remark: 32 bytes in base64.
pub fn depuis(texte: &str) -> Option<VerifyingKey> {
    let ligne = texte
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#'))?;
    let b: [u8; 32] = B64.decode(ligne).ok()?.try_into().ok()?;
    VerifyingKey::from_bytes(&b).ok()
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Refus {
    /// The program carries no key yet: the owner has not made it.
    SansCle,
    /// The release carries no signature.
    SansSignature,
    /// The signature is not 64 bytes in base64.
    Illisible,
    /// Signed by another key, or the list was changed after it was signed.
    Fausse,
}

/// The exact bytes of the list, and the signature published beside it.
pub fn verifie(
    cle: Option<&VerifyingKey>,
    octets: &[u8],
    signature: Option<&str>,
) -> Result<(), Refus> {
    let cle = cle.ok_or(Refus::SansCle)?;
    let signature = signature
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or(Refus::SansSignature)?;
    let b: [u8; 64] = B64
        .decode(signature)
        .ok()
        .and_then(|b| b.try_into().ok())
        .ok_or(Refus::Illisible)?;
    cle.verify_strict(octets, &Signature::from_bytes(&b))
        .map_err(|_| Refus::Fausse)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Made by scripts/cle-mise-a-jour.mjs for these tests only, and signed by scripts/signe-manifeste.mjs:
    // the same bytes prove that what Node signs is what Rust checks.
    const ESSAI: &str = include_str!("../tests/essai/cle-publique.txt");
    const LISTE: &[u8] = include_bytes!("../tests/essai/MotionStudio-linux-x64.json");
    const SIGNE: &str = include_str!("../tests/essai/MotionStudio-linux-x64.json.sig");

    #[test]
    fn a_list_signed_by_the_key_is_accepted() {
        let cle = depuis(ESSAI).unwrap();
        assert_eq!(verifie(Some(&cle), LISTE, Some(SIGNE)), Ok(()));
    }

    #[test]
    fn a_changed_list_a_missing_or_foreign_signature_is_refused() {
        let cle = depuis(ESSAI).unwrap();
        let mut change = LISTE.to_vec();
        let i = change.iter().position(|b| *b == b'7').unwrap();
        change[i] = b'8';
        assert_eq!(
            verifie(Some(&cle), &change, Some(SIGNE)),
            Err(Refus::Fausse)
        );
        assert_eq!(verifie(Some(&cle), LISTE, None), Err(Refus::SansSignature));
        assert_eq!(
            verifie(Some(&cle), LISTE, Some("  ")),
            Err(Refus::SansSignature)
        );
        assert_eq!(
            verifie(Some(&cle), LISTE, Some("pas-du-base64")),
            Err(Refus::Illisible)
        );
        assert_eq!(verifie(None, LISTE, Some(SIGNE)), Err(Refus::SansCle));
        // Another key: the one of an attacker who took the release.
        let autre = depuis("O2onvM62pC1io6jQKm8Nc2UyFXcd4kOmOsBIoYtZ2ik=").unwrap();
        assert_eq!(
            verifie(Some(&autre), LISTE, Some(SIGNE)),
            Err(Refus::Fausse)
        );
    }

    #[test]
    fn the_key_file_ignores_its_remarks() {
        assert!(depuis("# rien\n\n").is_none());
        assert!(depuis("# une clé\npas une clé\n").is_none());
        assert!(depuis(ESSAI).is_some());
    }
}

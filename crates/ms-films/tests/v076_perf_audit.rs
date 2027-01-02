//! v0.7.6 audit tests for Atelier caching, feedback invalidation, and English-only starter IDs.

use ms_films::types::AtelierFeedback;
use ms_films::{Atelier, Library, Places};
use std::path::PathBuf;
use std::sync::Arc;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ms-v076-films-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn make_atelier(tag: &str) -> (PathBuf, Atelier) {
    let data = temp_dir(tag);
    let workspace = data.join("workspace");
    std::fs::create_dir_all(&workspace).unwrap();
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    // `Places::find` sets `engine` from `exe` parent when `packages/atelier-depart` is present.
    let mut places = Places::find(&repo_root.join("exe"), Some(data.clone()), Some(workspace));
    places.engine = repo_root;
    let library = Library::new(Arc::new(places));
    let atelier = Atelier::new(library.places().atelier.clone(), library);
    (data, atelier)
}

#[test]
fn atelier_indexes_english_ids_and_rejects_removed_french_ids() {
    let (data, atelier) = make_atelier("english-only");

    for (en, fr) in [
        ("kinetic-word", "mot-qui-agit"),
        ("finish", "finition"),
        ("big-number", "grand-chiffre"),
        ("drawing", "dessin"),
        ("rhythm", "rythme"),
        ("point-matter", "matiere-de-points"),
        ("warm-night", "nuit-chaude"),
        ("morning-paper", "papier-du-matin"),
    ] {
        let got_en = atelier.detail(en).unwrap_or_else(|e| {
            panic!("English id '{en}' should exist in atelier-depart: {e}");
        });
        assert_eq!(got_en.card.id, en);
        assert!(
            atelier.detail(fr).is_err(),
            "Removed French id '{fr}' must not resolve after English-only cleanup"
        );
    }

    let _ = std::fs::remove_dir_all(&data);
}

#[test]
fn atelier_search_cache_invalidates_after_feedback() {
    let (data, atelier) = make_atelier("cache");

    // Warm the cache.
    let first = atelier.search("kinetic", None, 5);
    assert!(!first.is_empty());

    // Record feedback and confirm subsequent reads reflect updated counts immediately.
    let before = atelier.detail("kinetic-word").expect("kinetic-word exists");
    let after = atelier
        .feedback(
            "kinetic-word",
            AtelierFeedback {
                good: true,
                note: Some("clean".into()),
                project: Some("demo-project".into()),
            },
        )
        .expect("feedback succeeds via English id");
    assert_eq!(after.id, before.card.id);
    assert!(
        after.good >= before.card.good,
        "cached read after feedback must reflect updated state"
    );

    let reread = atelier.detail("kinetic-word").expect("re-read exists");
    assert_eq!(reread.card.good, after.good);

    let _ = std::fs::remove_dir_all(&data);
}

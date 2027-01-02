//! Core domain types, path validation, and security policies for Motion Studio.

pub mod error;
pub mod langue;
pub mod models;
pub mod security;

pub use error::CoreError;
pub use models::*;
pub use security::{new_id, now_utc_iso, slugify, PathGuard};

pub const APP_NAME: &str = "Motion Studio";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const DEFAULT_BIND_HOST: &str = "127.0.0.1";
pub const DEFAULT_PORT: u16 = 4789;

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn slugify_normalizes_text() {
        assert_eq!(slugify("Motion Studio 2026!"), "motion-studio-2026");
        assert_eq!(slugify("  Mon   Projet  "), "mon-projet");
        assert_eq!(
            slugify("Le pain lève, cœur doré"),
            "le-pain-leve-coeur-dore"
        );
    }

    #[test]
    fn path_guard_blocks_traversal_and_outside_paths() {
        let base = std::env::temp_dir().join(format!("ms_core_guard_{}", new_id()));
        let inside = base.join("nested");
        fs::create_dir_all(&inside).unwrap();

        let guard = PathGuard::new(vec![base.clone()]).unwrap();
        assert!(guard.validate_existing(&inside).is_ok());

        let traversal = inside.join("..").join("nested");
        assert!(matches!(
            guard.validate_existing(&traversal),
            Err(CoreError::PathTraversal(_))
        ));

        let outside = std::env::temp_dir();
        assert!(matches!(
            guard.validate_existing(&outside),
            Err(CoreError::PathNotAllowed(_))
        ));

        let _ = fs::remove_dir_all(&base);
    }
}

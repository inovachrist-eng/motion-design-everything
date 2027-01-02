//! Updates Motion Studio from its GitHub releases, with no server of its own.
//!
//! A release carries, for each system, a list of its files signed by the owner's key (the manifest) and one
//! pack where each file is compressed apart. The program compares the list with its folder, fetches only the
//! files that changed, checks each one, makes the new version ready beside the one that runs, and exchanges
//! the two once it has stopped. How it works, and what the owner does once: `docs/en/architecture/updates.md`.

pub mod bascule;
pub mod cle;
pub mod github;
pub mod manifeste;
pub mod offre;
pub mod place;
pub mod plan;
pub mod prepare;
pub mod reglage;
pub mod resilient;
pub mod version;

/// Where the releases are published.
pub const DEPOT: &str = "inovachrist-eng/motion-design-everything";

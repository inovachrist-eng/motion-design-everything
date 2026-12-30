//! The installer of Motion Studio: one file that puts the program, updates it, or takes it away.
#![cfg(windows)]

pub mod colis;
pub mod mots;
pub mod page;
pub use ms_maj::place;
#[cfg(test)]
mod place_tests;
pub mod scene;
pub mod systeme;
pub mod travail;

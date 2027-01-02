//! Artistique en Rust : ce que le SDK `packages/artistique` fait, porté ici étape par étape.
//!
//! Étape 1 (en cours) : la vérification de `validateMdeStrict` (`packages/artistique/src/validate.ts`).
//! Chaque problème garde le code du TypeScript (`DUPLICATE_SCENE_ID`…) pour qu'on compare les deux,
//! et arrive à la ligne du `film.mdsl` qui l'a écrit. La passation est dans
//! `docs/fr/architecture/artistique-rust.md`.

pub mod validate;

pub use validate::{validate, Check, NOT_YET, PORTED};

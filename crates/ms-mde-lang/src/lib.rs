//! # Le langage MDE
//!
//! Un film s'écrit en texte court (`film.mdsl`), et seulement ainsi : un `.mdsl` écrit en JSON est refusé.
//! La compilation donne `film.json`, un fichier interne que lisent les moteurs de Motion Studio et que
//! personne n'écrit. [`scenes`] change un seul plan dans le texte, sans toucher au reste.
//!
//! La description complète est dans `docs/fr/architecture/mde-dsl.md`.

pub mod anglais;
pub mod artistique;
pub mod compile;
pub mod diag;
pub mod explain;
mod expr;
pub mod lexer;
pub mod promises;
pub mod scenes;
pub mod types;
pub mod value;
pub mod words;

pub use anglais::Lang;
pub use compile::{compile_file, compile_source, compile_text, Output};
pub use diag::{Diag, Severity};
pub use value::{to_json, Value};

/// Relit un film.json fabriqué par la compilation : pour les tests, jamais un film écrit à la main.
pub fn parse_json(text: &str) -> Result<Value, Vec<Diag>> {
    let out = compile_source(text, "film.json", None);
    if out.ok() {
        Ok(out.value)
    } else {
        Err(out.diags)
    }
}

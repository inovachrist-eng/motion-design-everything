//! # Le langage MDE
//!
//! Un film s'écrit en texte court (`film.mdsl`) et se compile en `film.json`, le format que lisent
//! tous les moteurs de Motion Studio. Tout `film.json` est déjà un texte MDE valide ; l'inverse
//! est assuré par [`decompile`], qui redonne exactement le même film.
//!
//! La description complète est dans `docs/architecture/mde-dsl.md`.

pub mod anglais;
pub mod artistique;
pub mod compile;
pub mod decompile;
pub mod diag;
pub mod explain;
mod expr;
pub mod lexer;
pub mod promises;
pub mod types;
pub mod value;

pub use anglais::Lang;
pub use compile::{compile_file, compile_source, Output};
pub use decompile::decompile;
pub use diag::{Diag, Severity};
pub use value::{to_json, Value};

/// Lit un film.json (ou tout texte MDE) sans rien d'autre : sert à la migration et aux tests.
pub fn parse_json(text: &str) -> Result<Value, Vec<Diag>> {
    let out = compile_source(text, "film.json", None);
    if out.ok() {
        Ok(out.value)
    } else {
        Err(out.diags)
    }
}

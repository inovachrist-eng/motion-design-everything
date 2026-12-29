//! The window of Motion Studio. State of the work: `docs/architecture/portail-rust.md`.

mod accueil;
mod barre;
mod discussion;
mod ecran;
mod fenetre;
mod film;
mod frise;
mod images;
mod mains;
mod memoire;
mod modeles;
mod reliees;
mod texte;
mod trace;
mod volets;

use ms_style::{essai, mouvement, style, verre};

pub use fenetre::{ouvre, Ouverture};
pub use ms_films::Places;
pub use ms_style::essai::{Essai, Etape};

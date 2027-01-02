//! The window of Motion Studio. State of the work: `docs/en/architecture/rust-portal.md`.

mod accueil;
mod archives;
mod atelier;
mod barre;
mod capture_ui;
mod discussion;
mod ecran;
mod edition;
mod etude;
mod fenetre;
mod film;
mod frise;
mod harnais;
mod images;
mod inspiration;
mod jointes;
mod lecteur;
mod mains;
mod marques;
mod memoire;
mod menus;
mod micro;
mod mises;
mod modeles;
mod moteur;
mod nouvelle;
mod onglets;
mod outils;
mod palette;
mod panneaux;
mod pied;
mod projet_pages;
mod raccourcis;
mod reglages;
mod reliees;
mod rendu;
mod reseau;
mod sessions;
mod son;
mod trace;
#[cfg(test)]
mod v076_tests;
mod voix;
mod volets;

use ms_style::{essai, mouvement, style, verre};

pub use fenetre::{ouvre, set_session_observers, Ouverture, Poignee};
pub use moteur::Moteur;
pub use ms_films::Places;
pub use ms_style::essai::{Essai, Etape};

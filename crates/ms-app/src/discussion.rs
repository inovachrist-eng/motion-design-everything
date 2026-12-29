//! The conversation with the AI that works on the film: what it says, and each thing it does.

use crate::mains::Mains;
use crate::moteur::Moteur;
use crate::style::l;
use ms_agents::capacites::Skill;
use ms_agents::ias::{Ia, Porte};
use ms_agents::{
    conso, Choix, Conso, Demarrage, Etat, Evenement, Genre, Greffe, Lien, Memoire, Ordre,
};
use ms_core::dis;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug, PartialEq)]
pub enum Bloc {
    Texte(String),
    Pensee {
        mots: String,
        de: f64,
        a: Option<f64>,
    },
    Pas {
        id: String,
        nom: String,
        genre: Genre,
        etat: Etat,
        sujet: String,
        rendu: String,
        par: Option<String>,
    },
    Permission {
        id: Value,
        quoi: String,
        choix: Vec<Choix>,
        dit: Option<String>,
    },
    Connexion(Vec<Choix>),
    Faute(String),
}
pub struct Tour {
    pub demande: String,
    pub blocs: Vec<Bloc>,
    pub de: f64,
    pub a: Option<f64>,
    pub conso: Option<Conso>,
}
/// Who works, on what, with which hands.
pub struct Poste {
    pub ia: &'static Ia,
    pub modele: Option<String>,
    pub dossier: PathBuf,
    pub mcp: Vec<Greffe>,
    pub skills: Vec<Skill>,
    pub donnees: PathBuf,
    pub moteur: Moteur,
}
#[derive(Default)]
pub struct Discussion {
    lien: Option<Lien>,
    pub tours: Vec<Tour>,
    /// The model that answers, as it names itself.
    pub modele: Option<String>,
    /// Whether the person is signed in to it, once it has said so.
    pub connectee: Option<bool>,
    /// How full its memory is, as it last said.
    pub memoire: Option<Memoire>,
    /// The film has changed since the person last looked at the montage.
    pub a_ecrit: bool,
    /// What was asked, with what the AI is told around it: kept to ask again.
    derniere: String,
    /// It asked to sign in before any question.
    porte: Option<Vec<Choix>>,
    /// It could not start: it is not tried again until a question.
    ratee: bool,
    /// What the person has to do before the answer can start.
    pub attente: Option<&'static str>,
}

pub fn consigne(p: &Poste) -> String {
    let mut c = format!(
        "Tu travailles dans Motion Studio, un logiciel qui fait des vidéos. Le film ouvert est dans {}. \
Son fichier film.json décrit tout : le titre, la direction, et les plans (« scenes »), chacun avec son nom (id), sa durée en secondes (durationSec), \
sa voix (voiceover), ses calques (layers) et ses repères (cues). L'idée de la personne est dans VISION.md. \
Regarde le film avant de le changer. Change seulement ce qui est demandé, et garde un JSON qui se lit. \
Si tu as les outils de Motion Studio, commence par lire son guide avec get_skill. \
Confie à un spécialiste ce qui gagne à l'être : écriture, image, son, relecture. \
Réponds dans la langue de la personne, en peu de mots : ce que tu as fait, puis ce qui reste. Ne dis jamais qu'une chose est faite si elle ne l'est pas.",
        p.dossier.display()
    );
    if !p.skills.is_empty() {
        c += "\n\nLa personne a choisi ces méthodes. Lis celle qui sert à la demande avant de commencer, et seulement celle-là :";
        for s in &p.skills {
            let dit: String = s.dit.chars().take(240).collect();
            c += &format!("\n- {} : {dit}", s.nom);
            // An AI with its own program reads the file; the others have a tool for it.
            if p.ia.porte() == Porte::Compte {
                c += &format!(" ({})", s.dossier.join("SKILL.md").display());
            }
        }
    }
    c
}

/// The name of a step, for a person.
fn clair(nom: &str) -> String {
    // Antigravity and Claude say where a tool comes from; the person wants what it does.
    let nom = nom
        .strip_prefix("MCP Tool ")
        .or(nom.strip_prefix("mcp__motion-studio__"))
        .unwrap_or(nom);
    if let Some(f) = nom.strip_prefix("File ") {
        return f.rsplit(['/', '\\']).next().unwrap_or(f).into();
    }
    match nom {
        "voir_film" => l("Regarde le film", "Looks at the film"),
        "lire_plan" => l("Lit un plan", "Reads a scene"),
        "ecrire_plan" => l("Écrit un plan", "Writes a scene"),
        "ecrire_film" => l("Écrit le film", "Writes the film"),
        "lire_fichier" | "Read" => l("Lit un fichier", "Reads a file"),
        "Write" => l("Écrit un fichier", "Writes a file"),
        "Edit" | "MultiEdit" => l("Change un fichier", "Changes a file"),
        "Glob" | "Grep" => l("Cherche dans le projet", "Searches the project"),
        "WebSearch" => l("Cherche sur internet", "Searches the internet"),
        "WebFetch" => l("Lit une page", "Reads a page"),
        "Task" | "Agent" => l("Confie une tâche", "Hands over a task"),
        "ecriture" => l("Spécialiste de l’écriture", "Writing specialist"),
        "image" => l("Spécialiste de l’image", "Picture specialist"),
        "son" => l("Spécialiste du son", "Sound specialist"),
        "relecture" => l("Relecture", "Review"),
        "get_skill" => l("Lit le guide", "Reads the guide"),
        "project_get" | "project_read" => l("Regarde le film", "Looks at the film"),
        "project_write" => l("Écrit le film", "Writes the film"),
        "project_preview" => l("Dessine des images", "Draws pictures"),
        "project_render" => l("Lance le rendu", "Starts the render"),
        "lire_skill" => l("Lit une méthode", "Reads a method"),
        "voir_outils" => l("Regarde les outils", "Looks at the tools"),
        "appeler_outil" => l("Se sert d’un outil", "Uses a tool"),
        "atelier_use" | "prendre_atelier" => l("Prend dans l’atelier", "Takes from the atelier"),
        "check_sound" => l("Écoute le son", "Listens to the sound"),
        "atelier_search" | "chercher_atelier" => {
            l("Cherche dans l’atelier", "Searches the atelier")
        }
        _ => return nom.replace('_', " "),
    }
    .into()
}

/// A group of steps in one line: « 2 lectures, 1 écriture ».
pub fn resume(blocs: &[Bloc]) -> String {
    let compte = |g: Genre| {
        blocs
            .iter()
            .filter(|b| matches!(b, Bloc::Pas { genre, .. } if *genre == g))
            .count()
    };
    let mots: Vec<String> = [
        (Genre::Lire, l(["lecture", "lectures"], ["read", "reads"])),
        (
            Genre::Chercher,
            l(["recherche", "recherches"], ["search", "searches"]),
        ),
        (
            Genre::Ecrire,
            l(["écriture", "écritures"], ["write", "writes"]),
        ),
        (
            Genre::Lancer,
            l(["commande", "commandes"], ["command", "commands"]),
        ),
        (
            Genre::Agent,
            l(
                ["spécialiste", "spécialistes"],
                ["specialist", "specialists"],
            ),
        ),
        (Genre::Autre, ["action", "actions"]),
    ]
    .into_iter()
    .filter_map(|(g, nom)| match compte(g) {
        0 => None,
        n => Some(format!("{n} {}", nom[usize::from(n > 1)])),
    })
    .collect();
    if !mots.is_empty() {
        return mots.join(", ");
    }
    let pense: f64 = blocs
        .iter()
        .filter_map(|b| {
            if let Bloc::Pensee { de, a: Some(a), .. } = b {
                Some(a - de)
            } else {
                None
            }
        })
        .sum();
    dis!(
        "Réflexion de {} s",
        "Thought for {} s",
        (pense.round() as u64).max(1)
    )
}

impl Tour {
    fn ajoute(&mut self, e: Evenement, t: f64) {
        // A thought ends when something else starts.
        if !matches!(e, Evenement::Pensee(_)) {
            if let Some(Bloc::Pensee { a: a @ None, .. }) = self.blocs.last_mut() {
                *a = Some(t);
            }
        }
        match e {
            Evenement::Texte(m) => match self.blocs.last_mut() {
                Some(Bloc::Texte(s)) => s.push_str(&m),
                _ => self.blocs.push(Bloc::Texte(m)),
            },
            Evenement::Pensee(m) => match self.blocs.last_mut() {
                Some(Bloc::Pensee { mots, a: None, .. }) => mots.push_str(&m),
                _ => self.blocs.push(Bloc::Pensee {
                    mots: m,
                    de: t,
                    a: None,
                }),
            },
            Evenement::Pas {
                id,
                nom,
                genre,
                etat,
                detail,
                par,
            } => {
                let connu = self.blocs.iter_mut().rev().find_map(|b| match b {
                    Bloc::Pas {
                        id: i,
                        nom,
                        genre,
                        etat,
                        sujet,
                        rendu,
                        ..
                    } if *i == id => Some((nom, genre, etat, sujet, rendu)),
                    _ => None,
                });
                if let Some((n, g, e, _, rendu)) = connu {
                    *n = nom.map_or_else(|| n.clone(), |n| clair(&n));
                    *g = genre.unwrap_or(*g);
                    *e = etat;
                    *rendu = detail.unwrap_or_else(|| std::mem::take(rendu));
                } else {
                    let nom = clair(&nom.unwrap_or_else(|| "Travaille".into()));
                    self.blocs.push(Bloc::Pas {
                        id,
                        nom,
                        genre: genre.unwrap_or(Genre::Autre),
                        etat,
                        sujet: detail.unwrap_or_default(),
                        rendu: String::new(),
                        par,
                    });
                }
            }
            Evenement::Permission { id, quoi, choix } => self.blocs.push(Bloc::Permission {
                id,
                quoi,
                choix,
                dit: None,
            }),
            Evenement::SeConnecter(m) => {
                self.blocs.push(Bloc::Connexion(m));
                self.a = Some(t);
            }
            Evenement::Faute(m) => {
                self.blocs.push(Bloc::Faute(m));
                self.a = Some(t);
            }
            Evenement::Conso(c) => self.conso = Some(c),
            Evenement::Fini => self.a = Some(t),
            Evenement::Pret(_) | Evenement::Memoire(_) => {}
        }
        if self.a.is_some() {
            // Nothing keeps turning once the answer is over.
            for b in &mut self.blocs {
                if let Bloc::Pas {
                    etat: etat @ Etat::EnCours,
                    ..
                } = b
                {
                    *etat = Etat::Fait;
                }
            }
        }
    }
}

impl Discussion {
    pub fn occupe(&self) -> bool {
        self.tours.last().is_some_and(|t| t.a.is_none())
    }
    /// The last answer ended badly, or the person has to do something: nothing goes on by itself.
    pub fn bloquee(&self) -> bool {
        let fin = self.tours.last().and_then(|t| t.blocs.last());
        self.ratee || matches!(fin, Some(Bloc::Faute(_) | Bloc::Connexion(_)))
    }
    /// Another AI, another model or another film: the next question starts afresh.
    pub fn lache(&mut self) {
        self.lien = None;
        (self.porte, self.ratee) = (None, false);
        (self.modele, self.memoire) = (None, None);
        if let Some(t) = self.tours.last_mut().filter(|t| t.a.is_none()) {
            t.a = Some(t.de);
        }
    }
    pub fn vide(&mut self) {
        self.lache();
        self.tours.clear();
        self.a_ecrit = false;
    }
    /// Starts the AI and its tools before the first question: the first time, they are slow to come from the disk.
    pub fn prepare(&mut self, p: &Poste, ctx: &eframe::egui::Context) {
        if self.ratee {
            return;
        }
        self.lien.get_or_insert_with(|| {
            let ctx = ctx.clone();
            Lien::ouvre(Demarrage {
                ia: p.ia,
                dossier: p.dossier.clone(),
                consigne: consigne(p),
                modele: p.modele.clone(),
                mcp: p.mcp.clone(),
                outils: Arc::new(
                    Mains::new(p.dossier.clone(), p.skills.clone(), p.mcp.clone())
                        .avec(p.moteur.clone()),
                ),
                reveille: Arc::new(move || ctx.request_repaint()),
            })
        });
    }
    fn envoie(&mut self, p: &Poste, ctx: &eframe::egui::Context) {
        (self.ratee, self.attente) = (false, None);
        self.prepare(p, ctx);
        self.ordonne(Ordre::Demande(self.derniere.clone()));
        if let (Some(m), Some(t)) = (self.porte.take(), self.tours.last_mut()) {
            t.ajoute(Evenement::SeConnecter(m), t.de);
        }
    }
    /// `ou`: what the person is looking at, told to the AI and not shown.
    pub fn demande(
        &mut self,
        p: &Poste,
        mots: &str,
        ou: Option<&str>,
        ctx: &eframe::egui::Context,
    ) {
        self.derniere = ou.map_or(mots.to_owned(), |o| format!("({o})\n\n{mots}"));
        self.tours.push(Tour {
            demande: mots.to_owned(),
            blocs: vec![],
            de: ctx.input(|i| i.time),
            a: None,
            conso: None,
        });
        self.envoie(p, ctx);
    }
    pub fn recommence(&mut self, p: &Poste, ctx: &eframe::egui::Context) {
        (self.lien, self.porte, self.memoire) = (None, None, None);
        if let Some(t) = self.tours.last_mut() {
            (t.blocs, t.de, t.a) = (vec![], ctx.input(|i| i.time), None);
            self.envoie(p, ctx);
        }
    }
    pub fn ordonne(&mut self, o: Ordre) {
        if let Some(l) = &self.lien {
            l.ordonne(o);
        }
    }
    /// The sign-in goes on: the same question waits behind it.
    pub fn reprend(&mut self) {
        self.attente = Some(l("Termine dans ton navigateur", "Finish in your browser"));
        if let Some(t) = self.tours.last_mut() {
            t.a = None;
            t.blocs.retain(|b| !matches!(b, Bloc::Connexion(_)));
        }
    }
    pub fn attend_la_porte(&self) -> bool {
        self.attente.is_some() && self.occupe()
    }
    /// The sign-in did not end well.
    pub fn echoue(&mut self, mots: String, maintenant: f64) {
        self.attente = None;
        if let Some(t) = self.tours.last_mut().filter(|t| t.a.is_none()) {
            t.ajoute(Evenement::Faute(mots), maintenant);
        }
    }
    pub fn recois(&mut self, p: Option<&Poste>, maintenant: f64) {
        while let Some(e) = self.lien.as_ref().and_then(Lien::suivant) {
            match &e {
                Evenement::Pret(m) => {
                    self.modele = m.clone().or(self.modele.take());
                    self.connectee = Some(true);
                }
                Evenement::SeConnecter(_) => self.connectee = Some(false),
                Evenement::Memoire(m) => self.memoire = Some(*m),
                Evenement::Pas {
                    genre: Some(Genre::Ecrire),
                    ..
                } => self.a_ecrit = true,
                Evenement::Conso(c) => {
                    if let Some(p) = p {
                        let u = conso::Usage {
                            ms: conso::maintenant(),
                            ia: p.ia.nom.into(),
                            modele: self.modele.clone().unwrap_or_default(),
                            conso: c.clone(),
                        };
                        // A lost line of accounts never stops a film.
                        let _ = conso::note(&p.donnees, &u);
                    }
                }
                _ => {}
            }
            let morte = matches!(e, Evenement::Faute(_));
            if self.occupe() {
                self.attente = None;
                if let Some(t) = self.tours.last_mut() {
                    t.ajoute(e, maintenant);
                }
            } else if let Evenement::SeConnecter(m) = e {
                self.porte = Some(m);
            } else {
                self.ratee |= morte;
            }
            if morte {
                self.lien = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pas(id: &str, nom: Option<&str>, genre: Genre, etat: Etat, detail: &str) -> Evenement {
        Evenement::Pas {
            id: id.into(),
            nom: nom.map(Into::into),
            genre: Some(genre),
            etat,
            detail: Some(detail.into()),
            par: None,
        }
    }

    #[test]
    fn a_step_says_what_it_does_whoever_names_it() {
        for n in [
            "atelier_use",
            "MCP Tool atelier_use",
            "mcp__motion-studio__atelier_use",
        ] {
            assert_eq!(clair(n), clair("prendre_atelier"));
        }
        assert_eq!(clair("File C:/a/film.json"), "film.json");
    }

    #[test]
    fn the_trace_keeps_the_subject_and_the_result_of_a_step() {
        let mut t = Tour {
            demande: String::new(),
            blocs: vec![],
            de: 0.0,
            a: None,
            conso: None,
        };
        t.ajoute(Evenement::Pensee("je ".into()), 1.0);
        t.ajoute(Evenement::Pensee("lis".into()), 2.0);
        t.ajoute(
            pas("1", Some("lire_plan"), Genre::Lire, Etat::EnCours, "plan 2"),
            4.0,
        );
        t.ajoute(pas("1", None, Genre::Lire, Etat::Fait, "{}"), 5.0);
        t.ajoute(
            pas(
                "2",
                Some("ecrire_plan"),
                Genre::Ecrire,
                Etat::EnCours,
                "plan 2",
            ),
            5.0,
        );
        assert_eq!(resume(&t.blocs), "1 lecture, 1 écriture");
        assert_eq!(resume(&t.blocs[..1]), "Réflexion de 3 s");
        assert!(
            matches!(&t.blocs[1], Bloc::Pas { nom, sujet, rendu, etat: Etat::Fait, .. } if nom == "Lit un plan" && sujet == "plan 2" && rendu == "{}")
        );
        t.ajoute(Evenement::Fini, 6.0);
        assert!(matches!(
            &t.blocs[2],
            Bloc::Pas {
                etat: Etat::Fait,
                ..
            }
        ));
        assert_eq!(t.a, Some(6.0));
    }
}

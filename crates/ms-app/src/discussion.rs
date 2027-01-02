//! The conversation with the AI that works on the film: what it says, and each thing it does.

use crate::archives::{self, Archive, Titre};
use crate::mains::Mains;
use crate::moteur::Moteur;
use crate::style::l;
use ms_agents::capacites::Skill;
use ms_agents::ias::{Ia, Porte};
use ms_agents::{
    conso, Choix, Conso, Demande, Demarrage, Etat, Evenement, Genre, Greffe, Lien, Memoire, Modele,
    Ordre,
};
use ms_core::dis;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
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
        /// The settings it was called with.
        #[serde(default)]
        avec: String,
        #[serde(default)]
        de: f64,
        #[serde(default)]
        a: Option<f64>,
        par: Option<String>,
    },
    Permission {
        id: Value,
        quoi: String,
        choix: Vec<Choix>,
        dit: Option<String>,
    },
    Connexion(Vec<Choix>),
    /// Done, or refused, without asking the person.
    Note(String),
    Faute(String),
}
#[derive(Serialize, Deserialize)]
pub struct Tour {
    pub demande: String,
    /// Names of the files the person joined.
    #[serde(default)]
    pub jointes: Vec<String>,
    pub blocs: Vec<Bloc>,
    pub de: f64,
    pub a: Option<f64>,
    pub conso: Option<Conso>,
}
/// Who works, on what, with which hands.
pub struct Poste {
    pub ia: &'static Ia,
    pub modele: Option<Modele>,
    pub effort: Option<String>,
    pub dossier: PathBuf,
    /// The id of the film, as its tools want it.
    pub film: String,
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
    /// What was asked, with what the AI is told around it: kept to ask again.
    derniere: Demande,
    /// It asked to sign in before any question.
    porte: Option<Vec<Choix>>,
    /// It could not start: it is not tried again until a question.
    ratee: bool,
    /// What the person has to do before the answer can start.
    pub attente: Option<&'static str>,
    /// How hard the AI can think, and how hard it does.
    pub efforts: (Vec<Modele>, Option<String>),
    /// Who answers, with what, and the name its program gives to this conversation. Its `tours` stay empty here.
    fiche: Archive,
    /// Where it is kept, once something was said.
    fichier: Option<PathBuf>,
    /// The others of the same film, for its list.
    pub autres: Vec<Titre>,
    /// Something is not on the disk yet, and when it was last written.
    a_garder: bool,
    garde_a: f64,
    /// Changes with the conversation: what is open in one stays closed in the other.
    pub cle: u64,
}

pub fn consigne(p: &Poste) -> String {
    let mut c = format!(
        "Tu travailles dans Motion Studio, un logiciel qui fait des vidéos. Le film ouvert est dans {} ; son id, pour les outils project_*, est {}. \
Son fichier film.mdsl décrit tout, dans le langage de Motion Studio : le titre (title), la direction, et les plans, écrits « scene nom \"Titre\" 4s {{ … }} », \
avec leur voix (voiceover), leurs calques (layer) et leurs repères (cue). Ce langage s'écrit tout en anglais : les mots, les réglages et leurs valeurs (ground studio, material lacquer, place bottom-left, from 1s) ; un nom français est refusé avec le mot anglais à écrire. film.mdsl remplace film.json (écrire film.json ou film.promises.mdsl est refusé) ; \
project_write écrit librement les composants du projet (.tsx), les shaders (.wgsl) et les données (donnees/*.json). L'idée de la personne est dans VISION.md. \
Regarde le film avant de le changer. Change seulement ce qui est demandé, et garde un film.mdsl qui se compile. \
Si tu as les outils de Motion Studio (directement comme get_skill, ou via voir_outils / appeler_outil), commence par lire son guide avec get_skill. \
Ils passent avant tout : images, sons, rendu, mesure, découpe et export se font avec eux, jamais avec un script ou un programme lancé à côté. \
Si l'un d'eux échoue, lis son message et corrige l'appel. Si aucun ne sait faire ce qu'il faut, dis lequel manque et demande avant de faire autrement. \
Une commande refusée n'est pas à relancer sous une autre forme. \
Travaille seulement sur ce film. Si la personne en nomme un autre, trouve-le avec project_list et mets-le à l'écran avec project_open. \
Confie à un spécialiste ce qui gagne à l'être : écriture, image, son, relecture. \
Réponds dans la langue de la personne, en peu de mots : ce que tu as fait, puis ce qui reste. Ne dis jamais qu'une chose est faite si elle ne l'est pas.",
        p.dossier.display(),
        p.film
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
        "voir_projets" | "project_list" => l("Regarde tes films", "Looks at your films"),
        "ouvrir_projet" | "project_open" => l("Ouvre un autre film", "Opens another film"),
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
        "check_film_sound" => l("Vérifie le son du film", "Checks the sound of the film"),
        "sound_find" => l("Cherche un son", "Looks for a sound"),
        "sound_keep" => l(
            "Range un son dans l’atelier",
            "Keeps a sound in the atelier",
        ),
        "sound_make" => l("Fabrique un son", "Makes a sound"),
        "atelier_search" | "chercher_atelier" => {
            l("Cherche dans l’atelier", "Searches the atelier")
        }
        _ => return nom.replace('_', " "),
    }
    .into()
}

/// A group of steps in one line: « 2 lectures, 1 écriture ».
#[allow(dead_code)]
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

/// Concise summary computed strictly from revealed steps.
/// Never outputs "Worked for N seconds".
pub(crate) fn tool_group_summary(blocs: &[Bloc]) -> String {
    let mut ran = 0usize;
    let mut edited = 0usize;
    let mut read = 0usize;
    let mut searched = 0usize;
    let mut failed = 0usize;
    let mut running = false;
    let mut thinking = false;

    for b in blocs {
        match b {
            Bloc::Pas { genre, etat, .. } => {
                if *etat == Etat::EnCours {
                    running = true;
                } else if *etat == Etat::Rate {
                    failed += 1;
                }
                match genre {
                    Genre::Lancer => ran += 1,
                    Genre::Ecrire => edited += 1,
                    Genre::Lire => read += 1,
                    Genre::Chercher => searched += 1,
                    Genre::Agent | Genre::Autre => {}
                }
            }
            Bloc::Pensee { a, .. } if a.is_none() => {
                thinking = true;
            }
            _ => {}
        }
    }

    let mut parts: Vec<String> = Vec::new();
    if ran > 0 {
        parts.push(if ran == 1 {
            l("1 commande", "ran 1 command").into()
        } else {
            dis!("{ran} commandes", "ran {ran} commands")
        });
    }
    if edited > 0 {
        parts.push(if edited == 1 {
            l("1 fichier modifié", "edited 1 file").into()
        } else {
            dis!("{edited} fichiers modifiés", "edited {edited} files")
        });
    }
    if read > 0 {
        parts.push(if read == 1 {
            l("1 fichier lu", "read 1 file").into()
        } else {
            dis!("{read} fichiers lus", "read {read} files")
        });
    }
    if searched > 0 {
        parts.push(if searched == 1 {
            l("1 recherche", "1 search").into()
        } else {
            dis!("{searched} recherches", "{searched} searches")
        });
    }
    if failed > 0 {
        parts.push(if failed == 1 {
            l("1 échec", "1 failed").into()
        } else {
            dis!("{failed} échecs", "{failed} failed")
        });
    }

    if !parts.is_empty() {
        parts.join(" · ")
    } else if thinking {
        l("Réflexion…", "Thinking…").into()
    } else if running {
        l("En cours…", "Working…").into()
    } else {
        l("Terminé", "Worked").into()
    }
}

impl Tour {
    pub fn neuf(demande: &str, de: f64) -> Self {
        Self {
            demande: demande.into(),
            jointes: vec![],
            blocs: vec![],
            de,
            a: None,
            conso: None,
        }
    }
    /// Read from the disk: what was going on when the program closed is over.
    pub fn reprend(&mut self) {
        self.a = self.a.or(Some(self.de));
        self.blocs.retain(|b| !matches!(b, Bloc::Connexion(_)));
        for b in &mut self.blocs {
            match b {
                Bloc::Pas { etat, .. } if *etat == Etat::EnCours => *etat = Etat::Rate,
                Bloc::Pensee { de, a, .. } => *a = a.or(Some(*de)),
                Bloc::Permission { dit, .. } => {
                    dit.get_or_insert_with(|| l("aucune", "none").into());
                }
                _ => {}
            }
        }
    }
    /// What the AI said, without its steps.
    fn reponse(&self) -> String {
        let t = self.blocs.iter().filter_map(|b| match b {
            Bloc::Texte(t) => Some(t.as_str()),
            _ => None,
        });
        t.collect::<Vec<_>>().join("\n")
    }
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
                avec,
                par,
            } => {
                let fini = (etat != Etat::EnCours).then_some(t);
                let connu = self.blocs.iter_mut().rev().find_map(|b| match b {
                    Bloc::Pas {
                        id: i,
                        nom,
                        genre,
                        etat,
                        rendu,
                        avec,
                        a,
                        ..
                    } if *i == id => Some((nom, genre, etat, rendu, avec, a)),
                    _ => None,
                });
                if let Some((n, g, e, rendu, regle, a)) = connu {
                    *n = nom.map_or_else(|| n.clone(), |n| clair(&n));
                    *g = genre.unwrap_or(*g);
                    *e = etat;
                    *rendu = detail.unwrap_or_else(|| std::mem::take(rendu));
                    *regle = avec.unwrap_or_else(|| std::mem::take(regle));
                    *a = a.or(fini);
                } else {
                    let nom = clair(&nom.unwrap_or_else(|| "Travaille".into()));
                    self.blocs.push(Bloc::Pas {
                        id,
                        nom,
                        genre: genre.unwrap_or(Genre::Autre),
                        etat,
                        sujet: detail.unwrap_or_default(),
                        rendu: String::new(),
                        avec: avec.unwrap_or_default(),
                        de: t,
                        a: fini,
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
            Evenement::Note(m) => self.blocs.push(Bloc::Note(m)),
            Evenement::Conso(c) => self.conso = Some(c),
            Evenement::Fini => self.a = Some(t),
            Evenement::Pret(_)
            | Evenement::Memoire(_)
            | Evenement::Efforts { .. }
            | Evenement::Session(_) => {}
        }
        if self.a.is_some() {
            // Nothing keeps turning once the answer is over.
            for b in &mut self.blocs {
                if let Bloc::Pas {
                    etat: etat @ Etat::EnCours,
                    a,
                    ..
                } = b
                {
                    *etat = Etat::Fait;
                    *a = Some(t);
                }
            }
        }
    }
}

impl Discussion {
    pub fn occupe(&self) -> bool {
        self.tours.last().is_some_and(|t| t.a.is_none())
    }
    /// The AI waits for a yes or a no.
    pub fn attend(&self) -> bool {
        let fin = self.tours.last().filter(|_| self.occupe());
        fin.is_some_and(|t| {
            t.blocs
                .iter()
                .any(|b| matches!(b, Bloc::Permission { dit: None, .. }))
        })
    }
    /// The last answer ended badly, or the person has to do something: nothing goes on by itself.
    pub fn bloquee(&self) -> bool {
        let fin = self.tours.last().and_then(|t| t.blocs.last());
        self.ratee || matches!(fin, Some(Bloc::Faute(_) | Bloc::Connexion(_)))
    }
    /// The program of the AI stops. The next question takes the conversation up again.
    pub fn lache(&mut self) {
        self.lien = None;
        (self.porte, self.ratee) = (None, false);
        (self.modele, self.memoire) = (None, None);
        if let Some(t) = self.tours.last_mut().filter(|t| t.a.is_none()) {
            t.a = Some(t.de);
        }
    }
    /// What the AI knows no longer holds, such as its tools: it starts again, and is told what was said.
    pub fn renouvelle(&mut self) {
        self.lache();
        self.fiche.session = None;
    }
    pub fn vide(&mut self) {
        self.enregistre(f64::INFINITY);
        *self = Self {
            autres: std::mem::take(&mut self.autres),
            cle: self.cle + 1,
            ..Self::default()
        };
    }
    /// The last conversation of a film, as it was left.
    pub fn retrouve(donnees: &Path, film: &str) -> (Self, Archive) {
        let mut d = Self {
            autres: archives::liste(donnees, film),
            ..Self::default()
        };
        let a = d.autres.first().map(|t| t.fichier.clone());
        let a = a.and_then(|f| d.ouvre(&f)).unwrap_or_default();
        (d, a)
    }
    /// Puts another conversation of the same film in place of this one. Gives the AI and the model it had.
    pub fn ouvre(&mut self, fichier: &Path) -> Option<Archive> {
        let mut a = archives::lis(fichier)?;
        self.vide();
        self.tours = std::mem::take(&mut a.tours);
        self.fiche.session = a.session.clone();
        self.fichier = Some(fichier.to_owned());
        Some(a)
    }
    pub fn efface(&mut self) {
        if let Some(f) = self.fichier.take() {
            let _ = std::fs::remove_file(&f);
            self.autres.retain(|t| t.fichier != f);
        }
        (self.a_garder, self.tours) = (false, vec![]);
        self.vide();
    }
    /// Which one is on screen, among `autres`.
    pub fn est(&self, t: &Titre) -> bool {
        self.fichier.as_ref() == Some(&t.fichier)
    }
    /// Keeps it on the disk: at once at each question and at each end, and now and then while it goes on.
    fn enregistre(&mut self, maintenant: f64) {
        let Some(f) = self.fichier.as_ref().filter(|_| self.a_garder) else {
            return;
        };
        if self.occupe() && maintenant - self.garde_a < 3.0 {
            return;
        }
        self.garde_a = maintenant;
        self.fiche.tours = std::mem::take(&mut self.tours);
        // A full disk must not stop the work: it is tried again at the next change.
        self.a_garder = archives::garde(f, &self.fiche).is_err();
        self.tours = std::mem::take(&mut self.fiche.tours);
    }
    /// Starts the AI and its tools before the first question: the first time, they are slow to come from the disk.
    pub fn prepare(&mut self, p: &Poste, ctx: &eframe::egui::Context) {
        if self.ratee {
            return;
        }
        let finis = self.tours.iter().filter(|t| t.a.is_some());
        let passe = finis.map(|t| (t.demande.clone(), t.reponse()));
        let passe = passe.filter(|t| !t.1.is_empty()).collect();
        let session = self.fiche.session.as_ref().filter(|s| s.0 == p.ia.nom);
        let session = session.map(|s| s.1.clone());
        self.lien.get_or_insert_with(|| {
            let ctx = ctx.clone();
            Lien::ouvre(Demarrage {
                ia: p.ia,
                dossier: p.dossier.clone(),
                consigne: consigne(p),
                modele: p.modele.as_ref().map(|m| m.id.clone()),
                effort: p.effort.clone(),
                session,
                passe,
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
        let f = &mut self.fiche;
        f.ia = p.ia.nom.into();
        f.modele = p.modele.clone();
        f.effort = p.effort.clone();
        if self.fichier.is_none() {
            let fichier = archives::neuve(&p.donnees, &p.film);
            let t = Titre {
                ms: conso::maintenant(),
                mots: self
                    .tours
                    .last()
                    .map_or(String::new(), |t| t.demande.clone()),
                fichier: fichier.clone(),
            };
            self.autres.insert(0, t);
            self.fichier = Some(fichier);
        }
        (self.a_garder, self.garde_a) = (true, f64::NEG_INFINITY);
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
        images: Vec<PathBuf>,
        ctx: &eframe::egui::Context,
    ) {
        self.derniere = Demande {
            mots: ou.map_or(mots.to_owned(), |o| format!("({o})\n\n{mots}")),
            images,
        };
        self.tours.push(Tour::neuf(mots, ctx.input(|i| i.time)));
        self.envoie(p, ctx);
    }
    /// Says under the last question what came with it.
    pub fn joint(&mut self, noms: Vec<String>) {
        if let Some(t) = self.tours.last_mut() {
            t.jointes = noms;
        }
    }
    pub fn recommence(&mut self, p: &Poste, ctx: &eframe::egui::Context) {
        (self.lien, self.porte, self.memoire) = (None, None, None);
        if let Some(t) = self.tours.last_mut() {
            // Read from the disk, a question no longer has what was said around it.
            if self.derniere.mots.is_empty() {
                self.derniere = t.demande.clone().into();
            }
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
                Evenement::Efforts { liste, actuel } => {
                    self.efforts = (liste.clone(), actuel.clone());
                }
                Evenement::Session(s) => {
                    if let Some(p) = p {
                        self.fiche.session = Some((p.ia.nom.into(), s.clone()));
                        self.a_garder = true;
                    }
                }
                Evenement::Conso(c) => {
                    if let Some(p) = p {
                        let u = conso::Usage {
                            ms: conso::maintenant(),
                            ia: p.ia.nom.into(),
                            modele: self.modele.clone().unwrap_or_default(),
                            conso: c.clone(),
                            duree: (self.tours.last())
                                .map_or(0, |t| ((maintenant - t.de).max(0.0) * 1e3) as u64),
                            film: p.film.clone(),
                        };
                        // A lost line of accounts never stops a film.
                        let _ = conso::note(&p.donnees, &u);
                    }
                }
                _ => {}
            }
            let morte = matches!(e, Evenement::Faute(_));
            if self.occupe() {
                self.a_garder = true;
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
        self.enregistre(maintenant);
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
            avec: Some("plan : 2".into()),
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
        let mut t = Tour::neuf("", 0.0);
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
            matches!(&t.blocs[1], Bloc::Pas { nom, sujet, rendu, avec, de, a: Some(a), etat: Etat::Fait, .. } if nom == "Lit un plan" && sujet == "plan 2" && rendu == "{}" && avec == "plan : 2" && a - de == 1.0)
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

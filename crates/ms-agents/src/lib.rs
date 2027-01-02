//! One way to talk with any AI: orders go in, events come out. No window here.
//!
//! Three doors: a program that speaks ACP (`acp`), Claude Code (`claude`), and a service that speaks
//! as OpenAI does (`service`), with a key or on this computer. The last has no hands of its own: it
//! receives those of the caller (`Outils`), and can hand a task to a sub-agent.

mod acp;
pub mod capacites;
pub mod catalogue;
pub mod cles;
pub mod conso;
pub mod ias;
mod jauge;
mod mcp;
mod permis;
mod porte;
mod pose;
mod programme;
mod service;
pub mod verify;
pub use acp::par_navigateur;
pub use jauge::Memoire;
pub use mcp::{Greffe, Outil, Serveur};
pub use permis::{ecriture as avis_d_ecriture, outil as avis_d_outil, Avis};
pub use porte::{entre, modeles, sors, Avance};
pub use pose::range_dans;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Genre {
    Lire,
    Ecrire,
    Chercher,
    Lancer,
    Agent,
    Autre,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Etat {
    EnCours,
    Fait,
    Rate,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Conso {
    pub entree: u64,
    pub sortie: u64,
    /// Read again from what the service already knew.
    pub cache: u64,
    /// In dollars, only when the AI says it.
    pub cout: Option<f64>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Choix {
    pub id: String,
    pub nom: String,
    pub oui: bool,
}
/// A model of an AI: how to ask for it, and its name for a person.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Modele {
    pub id: String,
    pub nom: String,
}
/// The models an AI has, and the one that answers when nobody chooses.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Offre {
    pub liste: Vec<Modele>,
    pub actuel: Option<Modele>,
    /// How hard it can think, and how hard it does now. Empty when that is not to be chosen.
    pub efforts: Vec<Modele>,
    pub effort: Option<String>,
}
/// What the person asks, and the pictures they show with it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Demande {
    pub mots: String,
    pub images: Vec<PathBuf>,
}
impl From<String> for Demande {
    fn from(mots: String) -> Self {
        Self {
            mots,
            images: Vec::new(),
        }
    }
}
/// A picture as an AI receives it.
#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    /// `image/jpeg`
    pub genre: String,
    /// In base64.
    pub donnees: String,
}
impl Image {
    /// Heavier than this, most services refuse it.
    const LOURD: u64 = 5_000_000;
    pub fn lis(f: &Path) -> Option<Self> {
        use base64::Engine;
        let genre = match f.extension()?.to_string_lossy().to_lowercase().as_str() {
            "jpg" | "jpeg" => "image/jpeg",
            "png" => "image/png",
            "webp" => "image/webp",
            "gif" => "image/gif",
            _ => return None,
        };
        if f.metadata().ok()?.len() > Self::LOURD {
            return None;
        }
        Some(Self {
            genre: genre.into(),
            donnees: base64::engine::general_purpose::STANDARD.encode(std::fs::read(f).ok()?),
        })
    }
}
/// What a tool gives back.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rendu {
    pub mots: String,
    pub images: Vec<Image>,
}
impl From<String> for Rendu {
    fn from(mots: String) -> Self {
        Self {
            mots,
            images: Vec::new(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Evenement {
    /// It can be asked something. Its model, when it says it.
    Pret(Option<String>),
    /// The person must sign in first, by one of these ways.
    SeConnecter(Vec<Choix>),
    Pensee(String),
    Texte(String),
    /// A step, or what became of it: the same `id` comes again.
    Pas {
        id: String,
        nom: Option<String>,
        genre: Option<Genre>,
        etat: Etat,
        detail: Option<String>,
        /// With which settings, in one short line.
        avec: Option<String>,
        par: Option<String>,
    },
    /// It asks before doing.
    Permission {
        id: Value,
        quoi: String,
        choix: Vec<Choix>,
    },
    Conso(Conso),
    /// How full its memory is now.
    Memoire(Memoire),
    /// Something done, or refused, without asking the person.
    Note(String),
    /// How hard it can think, and how hard it does.
    Efforts {
        liste: Vec<Modele>,
        actuel: Option<String>,
    },
    /// The name its program gives to this conversation: with it, it can be taken up again.
    Session(String),
    /// The answer is over.
    Fini,
    Faute(String),
}

/// What a tool was called with, short enough to be read: no secret, and no whole file.
pub fn reglages(v: &Value) -> Option<String> {
    // The call of a tool of a server holds its settings one step lower.
    let dedans = ["Arguments", "arguments", "avec"]
        .iter()
        .find_map(|c| v[*c].as_object());
    let dit: Vec<String> = dedans
        .or(v.as_object())?
        .iter()
        .filter(|(c, _)| {
            let c = c.to_lowercase();
            !["key", "token", "secret", "password", "cle"]
                .iter()
                .any(|s| c.contains(s))
        })
        .filter_map(|(c, v)| {
            let v = match v {
                Value::Null => return None,
                Value::String(s) => debut(s.lines().next().unwrap_or_default(), 60),
                Value::Array(a) if a.len() > 4 || a.iter().any(|x| x.is_object()) => {
                    format!("[{}]", a.len())
                }
                Value::Object(o) => format!("{{{}}}", o.len()),
                v => debut(&v.to_string(), 60),
            };
            Some(format!("{c} : {v}"))
        })
        .take(6)
        .collect();
    (!dit.is_empty()).then(|| dit.join(", "))
}

#[derive(Debug)]
pub enum Ordre {
    Demande(Demande),
    SeConnecte(String),
    Permet { id: Value, choix: Option<String> },
    Arrete,
}

/// What an AI without hands can do. Called from its own thread.
pub trait Outils: Send + Sync {
    /// Name, use, and the shape of what it receives.
    fn liste(&self) -> Vec<(&'static str, String, Value)>;
    fn genre(&self, nom: &str) -> Genre;
    fn appelle(&self, nom: &str, avec: &Value) -> Result<Rendu, String>;
    /// Whether this can be done without asking.
    fn avis(&self, _nom: &str, _avec: &Value) -> Avis {
        Avis::Oui
    }
    /// What is already made and fits this question, in a few words: reusing it costs less than writing it again.
    fn aide(&self, _question: &str) -> Option<String> {
        None
    }
}

/// Roles a task can be handed to. The same for every AI that can delegate.
pub const EQUIPE: [(&str, &str, &str); 4] = [
    ("ecriture", "Écrit ou resserre le récit, la voix et les textes d'un film.", "Tu écris pour la vidéo : une idée par plan, des phrases courtes faites pour l'oreille, un début qui accroche. Tu rends le texte prêt à poser dans le film."),
    ("image", "Règle les plans : calques, cadrage, lumière, mouvement.", "Tu es responsable de l'image : un sujet clair par plan, de la profondeur plutôt que des barres et des lignes, un mouvement qui a un sens."),
    ("son", "Accorde la voix, la musique et les repères de chaque plan.", "Tu es responsable du son : les repères tombent sur les mots, la musique laisse la place à la voix, le silence sert."),
    ("relecture", "Relit le film et signale les vrais défauts, sans rien changer.", "Tu relis sans rien écrire. Tu signales seulement les vrais défauts, du plus grave au plus léger, avec le plan et la correction proposée."),
];

pub struct Demarrage {
    pub ia: &'static ias::Ia,
    /// Folder of the film: the AI works there.
    pub dossier: PathBuf,
    /// Who it is and what is expected of it.
    pub consigne: String,
    /// The `id` of the model the person chose.
    pub modele: Option<String>,
    /// How hard it must think, when the person chose it.
    pub effort: Option<String>,
    /// This same conversation, as its program named it last time, and what was said in it.
    pub session: Option<String>,
    pub passe: Vec<(String, String)>,
    /// The servers of tools, the one of Motion Studio first, for the programs that take them.
    pub mcp: Vec<Greffe>,
    pub outils: Arc<dyn Outils>,
    /// Told each time an event waits.
    pub reveille: Arc<dyn Fn() + Send + Sync>,
}

impl Demarrage {
    /// The question, then what can be reused for it.
    fn complete(&self, mut q: Demande) -> Demande {
        if let Some(a) = self.outils.aide(&q.mots) {
            q.mots += &format!("\n\n({a})");
        }
        q
    }
}

/// An open conversation. Letting it go stops the program behind it.
pub struct Lien {
    ordres: Sender<Ordre>,
    recu: Receiver<Evenement>,
    stop: Arc<std::sync::atomic::AtomicBool>,
}
impl Lien {
    pub fn ouvre(d: Demarrage) -> Self {
        let (ordres, a_faire) = std::sync::mpsc::channel();
        let (envoi, recu) = std::sync::mpsc::channel();
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let dit = Voix {
            envoi,
            reveille: d.reveille.clone(),
        };
        let arret = stop.clone();
        std::thread::spawn(move || {
            let fin = match d.ia.parle {
                ias::Parle::Acp(args) => acp::mene(&d, args, a_faire, &dit),
                ias::Parle::Service { .. } => service::mene(&d, a_faire, &dit, &arret),
            };
            if let Err(e) = fin {
                dit.dis(Evenement::Faute(e));
            }
        });
        Self { ordres, recu, stop }
    }
    pub fn ordonne(&self, o: Ordre) {
        if matches!(o, Ordre::Arrete) {
            self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        let _ = self.ordres.send(o);
    }
    pub fn suivant(&self) -> Option<Evenement> {
        self.recu.try_recv().ok()
    }
}
impl Drop for Lien {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

struct Voix {
    envoi: Sender<Evenement>,
    reveille: Arc<dyn Fn() + Send + Sync>,
}
impl Voix {
    fn dis(&self, e: Evenement) {
        let _ = self.envoi.send(e);
        (self.reveille)();
    }
}

/// The start of a text, for a line on screen.
fn debut(s: &str, n: usize) -> String {
    let mut c = s.chars();
    let d: String = c.by_ref().take(n).collect();
    if c.next().is_some() {
        d + "…"
    } else {
        d
    }
}

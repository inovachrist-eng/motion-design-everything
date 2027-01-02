//! Agent Client Protocol: https://agentclientprotocol.com, JSON-RPC over the lines of a program.

use crate::jauge::Jauge;
use crate::permis::{self, Avis};
use crate::programme::{Entree, Programme};
use crate::reglages;
use crate::{
    Avance, Choix, Conso, Demande, Demarrage, Etat, Evenement, Genre, Greffe, Image, Modele, Offre,
    Ordre, Voix,
};
use ms_core::dis;
use ms_core::langue::l;
use serde_json::{json, Value};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

const BONJOUR: u64 = 1;
const SESSION: u64 = 2;
const CONNEXION: u64 = 3;
const MODELE: u64 = 4;
const EFFORT: u64 = 5;
const SORTIE: u64 = 6;
const PREMIERE: u64 = 10;
/// JSON-RPC number of « sign in first ».
const INCONNU: i64 = -32000;

fn requete(id: u64, methode: &str, params: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": methode, "params": params})
}

fn bonjour() -> Value {
    requete(
        BONJOUR,
        "initialize",
        json!({"protocolVersion": 1, "clientInfo": {"name": "motion-studio", "title": "Motion Studio", "version": env!("CARGO_PKG_VERSION")},
               "clientCapabilities": {"fs": {"readTextFile": false, "writeTextFile": false}, "terminal": false}}),
    )
}
/// Keys have their own place, in Modèles.
pub fn par_navigateur(c: &Choix) -> bool {
    !c.id.contains("key") && !c.id.contains("platform")
}

fn genre(k: &str) -> Genre {
    match k {
        "read" => Genre::Lire,
        "edit" | "delete" | "move" => Genre::Ecrire,
        "search" | "fetch" => Genre::Chercher,
        "execute" => Genre::Lancer,
        _ => Genre::Autre,
    }
}
fn moyens(v: &Value) -> Vec<Choix> {
    let un = |m: &Value| {
        // Those two ask for a terminal or a key: neither is offered here.
        if matches!(m["type"].as_str(), Some("terminal" | "env_var")) {
            return None;
        }
        Some(Choix {
            id: m["id"].as_str()?.into(),
            nom: m["name"].as_str()?.into(),
            oui: true,
        })
    };
    v.as_array().into_iter().flatten().filter_map(un).collect()
}

/// The settings that hold the model, and how hard it thinks. Without the first, a model has its own request.
#[derive(Clone, Debug, Default, PartialEq)]
struct Reglages {
    modele: Option<String>,
    effort: Option<String>,
}

/// What a session says it has: its models, how hard they can think, and the settings that hold both.
fn offre(r: &Value) -> (Offre, Reglages) {
    let un = |m: &Value, id: &str| {
        let id = m[id].as_str()?;
        Some(Modele {
            id: id.into(),
            nom: m["name"].as_str().unwrap_or(id).into(),
        })
    };
    let range = |quoi: &str| {
        let mut l = r["configOptions"].as_array().into_iter().flatten();
        l.find(|c| c["category"] == quoi && c["type"] != "boolean")
    };
    let (reglage, pense) = (range("model"), range("thought_level"));
    // Some say both ways, and the model with how hard it thinks only in the older one: the more precise is kept,
    // unless how hard it thinks has its own setting.
    let nombre = |v: &Value| v.as_array().map_or(0, Vec::len);
    let reglage = reglage.filter(|c| {
        pense.is_some() || nombre(&r["models"]["availableModels"]) <= nombre(&c["options"])
    });
    let pense = pense.filter(|_| reglage.is_some());
    let (liste, actuel): (Vec<Modele>, _) = match reglage {
        Some(c) => {
            // Flat, or sorted in groups.
            let tous = c["options"].as_array().into_iter().flatten();
            let l = tous.flat_map(|o| match o["options"].as_array() {
                Some(g) => g.iter().filter_map(|m| un(m, "value")).collect(),
                None => un(o, "value").into_iter().collect::<Vec<_>>(),
            });
            (l.collect(), &c["currentValue"])
        }
        None => {
            let l = r["models"]["availableModels"].as_array();
            (
                l.into_iter()
                    .flatten()
                    .filter_map(|m| un(m, "modelId"))
                    .collect(),
                &r["models"]["currentModelId"],
            )
        }
    };
    let actuel = actuel.as_str().map(|id| {
        let connu = liste.iter().find(|m| m.id == id).cloned();
        connu.unwrap_or_else(|| Modele {
            id: id.into(),
            nom: id.into(),
        })
    });
    let cle = |c: Option<&Value>| c.and_then(|c| c["id"].as_str().map(str::to_owned));
    let efforts = pense.and_then(|c| c["options"].as_array());
    let offre = Offre {
        liste,
        actuel,
        efforts: efforts
            .into_iter()
            .flatten()
            .filter_map(|m| un(m, "value"))
            .collect(),
        effort: pense.and_then(|c| c["currentValue"].as_str().map(str::to_owned)),
    };
    let reglages = Reglages {
        modele: cle(reglage),
        effort: cle(pense),
    };
    (offre, reglages)
}

/// A model chosen when its name still held how hard it thinks: « a-high » is the model « a », then « high ».
fn separe(o: &Offre, voulu: &str) -> Option<(String, Option<String>)> {
    if o.liste.iter().any(|m| m.id == voulu) {
        return Some((voulu.into(), None));
    }
    o.liste.iter().find_map(|m| {
        let e = voulu.strip_prefix(&m.id)?.strip_prefix('-')?;
        let connu = ["low", "medium", "high", "xhigh", "max"].contains(&e);
        (connu && !o.efforts.is_empty()).then(|| (m.id.clone(), Some(e.to_owned())))
    })
}

/// Opens a session only to read the models: nothing is asked, nothing is spent.
pub fn modeles(programme: &Path, args: &[&str]) -> Result<Option<Offre>, String> {
    let args: Vec<String> = args.iter().map(|a| (*a).into()).collect();
    let ici = std::env::temp_dir();
    let (_ordres, a_faire) = channel();
    let mut p = Programme::lance(programme, &args, &ici, &[], a_faire)?;
    p.envoie(&bonjour())?;
    let fin = Instant::now() + Duration::from_secs(45);
    while Instant::now() < fin {
        let v = match p.recu.recv_timeout(Duration::from_millis(200)) {
            Ok(Entree::Ligne(v)) if v["method"].is_null() => v,
            Ok(Entree::Mort | Entree::Quitte) => return Err(p.derniers_mots()),
            _ => continue,
        };
        match (v["id"].as_u64(), v["error"]["message"].as_str()) {
            (Some(BONJOUR), None) => p.envoie(&requete(
                SESSION,
                "session/new",
                json!({"cwd": ici, "mcpServers": []}),
            ))?,
            (Some(SESSION), None) => return Ok(Some(offre(&v["result"]).0)),
            (_, Some(_)) if v["error"]["code"].as_i64() == Some(INCONNU) => return Ok(None),
            (_, Some(m)) => return Err(m.into()),
            _ => {}
        }
    }
    Err(l(
        "Ce programme ne répond pas. Réessaie.",
        "This program does not answer. Try again.",
    )
    .into())
}

/// What a line of the session says.
pub fn lis(u: &Value) -> Option<Evenement> {
    let mots = || u["content"]["text"].as_str().map(str::to_owned);
    match u["sessionUpdate"].as_str()? {
        "agent_message_chunk" => mots().map(Evenement::Texte),
        "agent_thought_chunk" => mots().map(Evenement::Pensee),
        "tool_call" | "tool_call_update" => {
            let sortie = u["content"].as_array().into_iter().flatten().find_map(|c| {
                match c["type"].as_str()? {
                    "content" => c["content"]["text"].as_str().map(str::to_owned),
                    "diff" => c["path"].as_str().map(str::to_owned),
                    _ => None,
                }
            });
            let lieu = u["locations"][0]["path"].as_str().map(str::to_owned);
            Some(Evenement::Pas {
                id: u["toolCallId"].as_str()?.into(),
                nom: u["title"].as_str().map(str::to_owned),
                genre: u["kind"].as_str().map(genre),
                etat: match u["status"].as_str() {
                    Some("completed") => Etat::Fait,
                    Some("failed") => Etat::Rate,
                    _ => Etat::EnCours,
                },
                detail: sortie.or(lieu),
                avec: reglages(&u["rawInput"]),
                par: None,
            })
        }
        _ => None,
    }
}

/// Follows its memory, for the programs that say it.
fn pese(j: &mut Jauge, u: &Value) -> Option<Evenement> {
    match u["sessionUpdate"].as_str()? {
        "agent_message_chunk" => j.parle(u["content"]["text"].as_str().unwrap_or_default()),
        "tool_call" | "tool_call_update" => {
            for c in u["content"].as_array().into_iter().flatten() {
                j.lit(c["content"]["text"].as_str().unwrap_or_default());
            }
        }
        "usage_update" => {
            j.place = u["size"].as_u64().or(j.place);
            return u["used"].as_u64().map(|n| Evenement::Memoire(j.mesure(n)));
        }
        _ => {}
    }
    None
}

fn conso(u: &Value) -> Option<Conso> {
    let n = |a: &str, b: &str| u[a].as_u64().or(u[b].as_u64()).unwrap_or(0);
    let c = Conso {
        entree: n("inputTokens", "input_tokens"),
        sortie: n("outputTokens", "output_tokens"),
        cache: n("cachedReadTokens", "cached_read_tokens"),
        cout: None,
    };
    (c.entree + c.sortie > 0).then_some(c)
}

/// Signs in before any conversation. The program opens the browser by itself.
pub fn entre(
    programme: &Path,
    args: &[&str],
    stop: &AtomicBool,
    dit: &dyn Fn(Avance),
) -> Result<(), String> {
    let args: Vec<String> = args.iter().map(|a| (*a).into()).collect();
    let ici = std::env::temp_dir();
    let (_ordres, a_faire) = channel();
    let mut p = Programme::lance(programme, &args, &ici, &[], a_faire)?;
    p.envoie(&bonjour())?;
    let mut moyen = None;
    loop {
        if stop.load(Ordering::Relaxed) {
            return Err(String::new());
        }
        let v = match p.recu.recv_timeout(Duration::from_millis(200)) {
            Ok(Entree::Ligne(v)) => v,
            Ok(Entree::Mort | Entree::Quitte) => return Err(p.derniers_mots()),
            _ => continue,
        };
        if v["method"].is_string() {
            continue;
        }
        let faute = v["error"]["message"].as_str();
        match (v["id"].as_u64(), faute) {
            (Some(BONJOUR), None) => {
                moyen = moyens(&v["result"]["authMethods"])
                    .into_iter()
                    .find(par_navigateur);
                p.envoie(&requete(
                    SESSION,
                    "session/new",
                    json!({"cwd": ici, "mcpServers": []}),
                ))?;
            }
            (Some(SESSION | CONNEXION), None) => return Ok(()),
            (Some(SESSION), Some(m)) if v["error"]["code"].as_i64() == Some(INCONNU) => {
                let m = moyen.take().ok_or(m)?;
                dit(Avance::Navigateur);
                p.envoie(&requete(
                    CONNEXION,
                    "authenticate",
                    json!({"methodId": m.id}),
                ))?;
            }
            (_, Some(m)) => return Err(m.into()),
            _ => {}
        }
    }
}

fn perdu(ia: &str, modele: &str) -> String {
    dis!(
        "{} ne donne pas le modèle « {} ». Choisis-en un autre dans Modèles.",
        "{} does not give the model “{}”. Choose another one in Models.",
        ia,
        modele
    )
}

const TOUJOURS: &str = "motion-studio:toujours";

const MAISON: &str = "motion-studio";

/// The server and the tool this request is about. Read from what is really called, never from its title.
fn outil_dit(appel: &Value) -> Option<(&str, &str)> {
    if appel["name"] == "call_mcp_tool" {
        let r = &appel["rawInput"];
        return Some((r["ServerName"].as_str()?, r["ToolName"].as_str()?));
    }
    let nom = appel["_meta"]["claudeCode"]["toolName"].as_str()?;
    nom.strip_prefix("mcp__")?.split_once("__")
}

/// The answer of this kind among those the program offers, such as « allow_once ».
fn reponse(options: &Value, genre: &str) -> Option<String> {
    let mut o = options.as_array()?.iter();
    o.find(|o| o["kind"] == genre)?["optionId"]
        .as_str()
        .map(str::to_owned)
}

/// Signs the person out. False when the program does not offer it: only it can say how.
pub fn sors(programme: &Path, args: &[&str]) -> Result<bool, String> {
    let args: Vec<String> = args.iter().map(|a| (*a).into()).collect();
    let (_ordres, a_faire) = channel();
    let mut p = Programme::lance(programme, &args, &std::env::temp_dir(), &[], a_faire)?;
    p.envoie(&bonjour())?;
    let fin = Instant::now() + Duration::from_secs(45);
    while Instant::now() < fin {
        let v = match p.recu.recv_timeout(Duration::from_millis(200)) {
            Ok(Entree::Ligne(v)) if v["method"].is_null() => v,
            Ok(Entree::Mort | Entree::Quitte) => return Err(p.derniers_mots()),
            _ => continue,
        };
        match (v["id"].as_u64(), v["error"]["message"].as_str()) {
            (Some(BONJOUR), None) => {
                if !v["result"]["agentCapabilities"]["auth"]["logout"].is_object() {
                    return Ok(false);
                }
                p.envoie(&requete(SORTIE, "logout", json!({})))?;
            }
            (Some(SORTIE), None) => return Ok(true),
            // Already out.
            (Some(SORTIE), Some(_)) if v["error"]["code"].as_i64() == Some(INCONNU) => {
                return Ok(true)
            }
            (_, Some(m)) => return Err(m.into()),
            _ => {}
        }
    }
    Err(l(
        "Ce programme ne répond pas. Réessaie.",
        "This program does not answer. Try again.",
    )
    .into())
}

/// The question as the program receives it. A picture goes with it only when the program says it sees.
fn question(d: Demande, voit: bool) -> Value {
    let texte = json!({"type": "text", "text": d.mots});
    let images = d
        .images
        .iter()
        .filter(|_| voit)
        .filter_map(|f| Image::lis(f));
    let images = images.map(|i| json!({"type": "image", "mimeType": i.genre, "data": i.donnees}));
    std::iter::once(texte).chain(images).collect()
}

/// What was said before, for an AI that does not remember it.
fn rappel(passe: &[(String, String)]) -> Option<String> {
    let mut l: Vec<String> = Vec::new();
    let mut reste = 6_000usize;
    for (q, r) in passe.iter().rev() {
        let un = format!(
            "- La personne : {}\n  Toi : {}",
            crate::debut(q, 500),
            crate::debut(r, 900)
        );
        reste = match reste.checked_sub(un.chars().count()) {
            Some(n) => n,
            None => break,
        };
        l.push(un);
    }
    l.reverse();
    (!l.is_empty()).then(|| {
        format!(
            "Cette discussion a déjà commencé. Ce qui a été dit, du plus ancien au plus récent :\n{}",
            l.join("\n")
        )
    })
}

fn choix(o: &Value) -> Option<Choix> {
    let nom = match o["name"].as_str()? {
        "Allow" => l("Autoriser", "Allow"),
        "Deny" | "Reject" => l("Refuser", "Deny"),
        n => n,
    };
    Some(Choix {
        id: o["optionId"].as_str()?.into(),
        nom: nom.into(),
        oui: o["kind"].as_str().is_some_and(|k| k.starts_with("allow")),
    })
}

/// « Always », for the program, may cover every file: not offered for the ones the person keeps.
fn offerts(options: &Value, garde: bool) -> Vec<Choix> {
    let l = options.as_array().into_iter().flatten();
    l.filter(|o| !garde || o["kind"] != "allow_always")
        .filter_map(choix)
        .collect()
}

fn permet(id: &Value, choix: Option<String>) -> Value {
    let r = choix.map_or(
        json!({"outcome": "cancelled"}),
        |c| json!({"outcome": "selected", "optionId": c}),
    );
    json!({"jsonrpc": "2.0", "id": id, "result": {"outcome": r}})
}

/// A conversation on its way, from « hello » to the last question.
struct Seance<'a> {
    d: &'a Demarrage,
    dit: &'a Voix,
    p: Programme,
    mcp: Vec<Value>,
    session: Option<String>,
    /// The one of last time, until the program says whether it still has it.
    reprise: Option<&'static str>,
    entrees: Vec<Choix>,
    offre: Offre,
    reglages: Reglages,
    voulu: Option<String>,
    effort: Option<String>,
    /// No question leaves before the model is the one asked for.
    pret: bool,
    voit: bool,
    capacites: Value,
}
impl Seance<'_> {
    fn ouvre(&mut self) -> Result<(), String> {
        let (cwd, mcp) = (&self.d.dossier, &self.mcp);
        let c = &self.capacites;
        self.reprise = self.d.session.as_ref().and_then(|_| {
            if c["sessionCapabilities"]["resume"].is_object() {
                Some("session/resume")
            } else {
                (c["loadSession"] == true).then_some("session/load")
            }
        });
        let q = match self.reprise {
            Some(m) => requete(
                SESSION,
                m,
                json!({"sessionId": self.d.session, "cwd": cwd, "mcpServers": mcp}),
            ),
            None => requete(
                SESSION,
                "session/new",
                json!({"cwd": cwd, "mcpServers": mcp}),
            ),
        };
        self.p.envoie(&q)
    }
    /// One setting at a time, each after the answer to the one before, then « ready ».
    fn regle(&mut self) -> Result<(), String> {
        if let Some(v) = self.voulu.take() {
            let (id, e) = match separe(&self.offre, &v) {
                Some(x) => x,
                // Taken up again, a session does not always say its models: it kept its own.
                None if self.offre.liste.is_empty() && self.reprise.is_some() => (v, None),
                None => return Err(perdu(self.d.ia.nom, &v)),
            };
            self.effort = self.effort.take().or(e);
            let change = !self.offre.liste.is_empty()
                && self.offre.actuel.as_ref().is_none_or(|a| a.id != id);
            if change {
                let q = match &self.reglages.modele {
                    Some(c) => requete(
                        MODELE,
                        "session/set_config_option",
                        json!({"sessionId": self.session, "configId": c, "value": id}),
                    ),
                    None => requete(
                        MODELE,
                        "session/set_model",
                        json!({"sessionId": self.session, "modelId": id}),
                    ),
                };
                self.offre.actuel = self.offre.liste.iter().find(|m| m.id == id).cloned();
                return self.p.envoie(&q);
            }
        }
        if let (Some(e), Some(c)) = (self.effort.take(), &self.reglages.effort) {
            let offert = self.offre.efforts.iter().any(|m| m.id == e);
            if offert && self.offre.effort.as_ref() != Some(&e) {
                self.p.envoie(&requete(
                    EFFORT,
                    "session/set_config_option",
                    json!({"sessionId": self.session, "configId": c, "value": e}),
                ))?;
                self.offre.effort = Some(e);
                return Ok(());
            }
        }
        self.pret = true;
        self.annonce();
        Ok(())
    }
    fn annonce(&self) {
        self.dit.dis(Evenement::Efforts {
            liste: self.offre.efforts.clone(),
            actuel: self.offre.effort.clone(),
        });
        let nom = self.offre.actuel.as_ref().map(|m| m.nom.clone());
        self.dit.dis(Evenement::Pret(nom));
    }
    /// Keeps what it says it has, when it says it.
    fn retient(&mut self, r: &Value) {
        if r["configOptions"].is_array() || r["models"].is_object() {
            (self.offre, self.reglages) = offre(r);
        }
    }
}

pub fn mene(
    d: &Demarrage,
    args: &[&str],
    ordres: Receiver<Ordre>,
    dit: &Voix,
) -> Result<(), String> {
    let programme = d.ia.trouve().ok_or(l(
        "Ce programme n'est pas sur ce PC.",
        "This program is not on this PC.",
    ))?;
    let args: Vec<String> = args.iter().map(|a| (*a).into()).collect();
    let mut s = Seance {
        d,
        dit,
        p: Programme::lance(&programme, &args, &d.dossier, &[], ordres)?,
        mcp: d.mcp.iter().map(Greffe::acp).collect(),
        session: None,
        reprise: None,
        entrees: Vec::new(),
        offre: Offre::default(),
        reglages: Reglages::default(),
        voulu: d.modele.clone(),
        effort: d.effort.clone(),
        pret: false,
        voit: false,
        capacites: Value::Null,
    };
    s.p.envoie(&bonjour())?;
    let (mut suivante, mut attend) = (PREMIERE, Vec::<Demande>::new());
    // The first question carries who the AI is here: the protocol has no other place for it.
    let mut tete = Some(d.consigne.clone());
    let mut jauge = Jauge::default();
    // Tools the person allowed for the whole conversation, and the requests that wait for an answer.
    let mut ouverts = Vec::<String>::new();
    let mut poses = Vec::<(Value, Option<(String, String)>)>::new();
    let mut ecartee = false;
    loop {
        let e = s.p.recu.recv().unwrap_or(Entree::Quitte);
        match e {
            Entree::Quitte => return Ok(()),
            Entree::Mort => return Err(s.p.derniers_mots()),
            Entree::Ordre(Ordre::Demande(q)) => attend.push(q),
            Entree::Ordre(Ordre::SeConnecte(m)) => {
                s.p.envoie(&requete(
                    CONNEXION,
                    "authenticate",
                    json!({"methodId": m}),
                ))?
            }
            Entree::Ordre(Ordre::Permet { id, choix }) => {
                let pose = poses.iter().position(|q| q.0 == id);
                let pose = pose.and_then(|i| poses.swap_remove(i).1);
                let choix = match (choix, pose) {
                    (Some(c), Some((outil, oui))) if c == TOUJOURS => {
                        ouverts.push(outil);
                        Some(oui)
                    }
                    (c, _) => c,
                };
                s.p.envoie(&permet(&id, choix))?;
            }
            Entree::Ordre(Ordre::Arrete) => {
                if let Some(id) = &s.session {
                    let q = json!({"jsonrpc": "2.0", "method": "session/cancel", "params": {"sessionId": id}});
                    s.p.envoie(&q)?;
                }
                // What it was asking has no answer any more.
                for (id, _) in poses.drain(..) {
                    s.p.envoie(&permet(&id, None))?;
                }
            }
            Entree::Ligne(v) => match (v["method"].as_str(), v["id"].as_u64()) {
                (Some("session/update"), _) => {
                    let u = &v["params"]["update"];
                    // Its past, said again while it takes up a session: the window already has it.
                    if s.session.is_none() {
                        continue;
                    }
                    if let Some(e) = pese(&mut jauge, u) {
                        dit.dis(e);
                    }
                    if let Some(e) = lis(u) {
                        dit.dis(e);
                    }
                    // It can change by itself, when the one in use is full.
                    if u["sessionUpdate"] == "config_option_update" && s.pret {
                        s.retient(u);
                        s.annonce();
                    }
                }
                (Some("session/request_permission"), _) => {
                    let (appel, options) = (&v["params"]["toolCall"], &v["params"]["options"]);
                    let dit_par_elle = outil_dit(appel);
                    let outil = dit_par_elle.map(|(s, o)| format!("{s}/{o}"));
                    let oui = reponse(options, "allow_once");
                    let avis = match &outil {
                        Some(o) if ouverts.contains(o) => Avis::Oui,
                        Some(_) => match dit_par_elle {
                            Some((MAISON, o)) => permis::outil(o),
                            // What another server does, only the person knows.
                            Some((s, o)) => Avis::Demande(dis!(
                                "Me servir de l’outil {o} de {s}.",
                                "Use the {o} tool of {s}."
                            )),
                            None => Avis::Oui,
                        },
                        None => permis::acte(appel, &d.dossier).unwrap_or_else(|| {
                            let t = appel["title"].as_str();
                            Avis::Demande(t.unwrap_or(l("une action", "an action")).to_owned())
                        }),
                    };
                    let quoi = match (avis, oui.clone()) {
                        (Avis::Oui, Some(o)) => {
                            s.p.envoie(&permet(&v["id"], Some(o)))?;
                            continue;
                        }
                        (Avis::Note(m), Some(o)) => {
                            dit.dis(Evenement::Note(m));
                            s.p.envoie(&permet(&v["id"], Some(o)))?;
                            continue;
                        }
                        // The first time, it is sent back to its tools. If it insists, the person decides.
                        (Avis::Ecarte(m), _) if !ecartee => {
                            if let Some(non) = reponse(options, "reject_once") {
                                ecartee = true;
                                dit.dis(Evenement::Note(dis!(
                                    "Refusé, Motion Studio a des outils pour ça. {}",
                                    "Refused, Motion Studio has tools for this. {}",
                                    m
                                )));
                                s.p.envoie(&permet(&v["id"], Some(non)))?;
                                continue;
                            }
                            m
                        }
                        // Not a question: the person sees it was refused, the program goes on without it.
                        (Avis::Refus(m), _) => {
                            let non = reponse(options, "reject_once")
                                .or_else(|| reponse(options, "reject_always"));
                            dit.dis(Evenement::Note(dis!("Refusé. {}", "Refused. {}", m)));
                            s.p.envoie(&permet(&v["id"], non))?;
                            continue;
                        }
                        (Avis::Oui, None) => outil.clone().unwrap_or_default(),
                        (Avis::Note(m) | Avis::Ecarte(m) | Avis::Demande(m), _) => m,
                    };
                    let mut offerts = offerts(options, permis::est_garde(appel, &d.dossier));
                    if let (Some(o), Some(oui)) = (outil, oui) {
                        poses.push((v["id"].clone(), Some((o, oui))));
                        let nom = l(
                            "Autoriser pour cette discussion",
                            "Allow for this conversation",
                        );
                        offerts.insert(
                            1.min(offerts.len()),
                            Choix {
                                id: TOUJOURS.into(),
                                nom: nom.into(),
                                oui: false,
                            },
                        );
                    } else {
                        poses.push((v["id"].clone(), None));
                    }
                    dit.dis(Evenement::Permission {
                        id: v["id"].clone(),
                        quoi,
                        choix: offerts,
                    });
                }
                // Asked for something this window never offered.
                (Some(_), Some(_)) => s.p.envoie(&json!({"jsonrpc": "2.0", "id": v["id"], "error": {"code": -32601, "message": "Method not found"}}))?,
                (Some(_), None) => {}
                (None, Some(id)) => {
                    let faute = v["error"]["message"].as_str();
                    let inconnu = v["error"]["code"].as_i64() == Some(INCONNU);
                    match (id, faute) {
                        (BONJOUR, None) => {
                            s.entrees = moyens(&v["result"]["authMethods"]);
                            s.capacites = v["result"]["agentCapabilities"].clone();
                            s.voit = s.capacites["promptCapabilities"]["image"] == true;
                            s.ouvre()?;
                        }
                        (CONNEXION, None) => s.ouvre()?,
                        (SESSION, None) => {
                            let r = &v["result"];
                            s.session = r["sessionId"].as_str().map(str::to_owned);
                            if s.reprise.is_some() {
                                s.session = d.session.clone();
                                tete = None;
                            } else if let (Some(c), Some(p)) = (&mut tete, rappel(&d.passe)) {
                                *c += &format!("\n\n{p}");
                            }
                            if let Some(id) = &s.session {
                                dit.dis(Evenement::Session(id.clone()));
                            }
                            s.retient(r);
                            s.regle()?;
                        }
                        (MODELE | EFFORT, None) => {
                            s.retient(&v["result"]);
                            s.regle()?;
                        }
                        // Never another model than the one chosen, without a word.
                        (MODELE, Some(m)) => {
                            let nom = s.offre.actuel.map_or_else(String::new, |v| v.nom);
                            return Err(format!("{} {m}", perdu(d.ia.nom, &nom)));
                        }
                        (SESSION, Some(_)) if inconnu && !s.entrees.is_empty() => {
                            dit.dis(Evenement::SeConnecter(s.entrees.clone()));
                        }
                        // It no longer has this conversation: a new one, told what was said.
                        (SESSION, Some(_)) if s.reprise.take().is_some() => {
                            let q = json!({"cwd": d.dossier, "mcpServers": s.mcp});
                            s.p.envoie(&requete(SESSION, "session/new", q))?;
                        }
                        (PREMIERE.., None) => {
                            if let Some(c) = conso(&v["result"]["usage"]) {
                                dit.dis(Evenement::Conso(c));
                            }
                            dit.dis(Evenement::Fini);
                        }
                        (_, Some(m)) => dit.dis(Evenement::Faute(m.into())),
                        _ => {}
                    }
                }
                _ => {}
            },
        }
        if s.pret {
            for q in attend.drain(..) {
                let mut q = d.complete(q);
                jauge.parle(&q.mots);
                if let Some(c) = tete.take() {
                    q.mots = format!("{c}\n\n{}", q.mots);
                }
                s.p.envoie(&requete(
                    suivante,
                    "session/prompt",
                    json!({"sessionId": s.session, "prompt": question(q, s.voit)}),
                ))?;
                suivante += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_words_and_steps() {
        let t = lis(
            &json!({"sessionUpdate": "agent_message_chunk", "content": {"type": "text", "text": "Bon"}}),
        );
        assert_eq!(t, Some(Evenement::Texte("Bon".into())));
        let p = lis(
            &json!({"sessionUpdate": "tool_call_update", "toolCallId": "a", "status": "completed", "content": [{"type": "content", "content": {"type": "text", "text": "ok"}}]}),
        );
        assert_eq!(
            p,
            Some(Evenement::Pas {
                id: "a".into(),
                nom: None,
                genre: None,
                etat: Etat::Fait,
                detail: Some("ok".into()),
                avec: None,
                par: None
            })
        );
        assert_eq!(
            lis(&json!({"sessionUpdate": "available_commands_update"})),
            None
        );
    }

    #[test]
    fn knows_the_tools_of_motion_studio_by_what_is_called() {
        let agy = |s: &str| json!({"name": "call_mcp_tool", "title": "MCP Tool get_skill", "rawInput": {"ServerName": s, "ToolName": "get_skill"}});
        assert_eq!(outil_dit(&agy(MAISON)), Some((MAISON, "get_skill")));
        assert_eq!(outil_dit(&agy("autre")), Some(("autre", "get_skill")));
        let claude =
            json!({"_meta": {"claudeCode": {"toolName": "mcp__motion-studio__project_write"}}});
        assert_eq!(outil_dit(&claude), Some((MAISON, "project_write")));
        // A title proves nothing.
        assert_eq!(
            outil_dit(&json!({"name": "run_command", "title": "mcp__motion-studio__get_skill"})),
            None
        );
        let o = json!([{"optionId": "a", "kind": "allow_always"}, {"optionId": "b", "kind": "allow_once"}]);
        assert_eq!(reponse(&o, "allow_once"), Some("b".into()));
        assert_eq!(reponse(&o, "reject_once"), None);
    }

    #[test]
    fn always_is_not_offered_for_a_file_the_person_keeps() {
        let o = json!([
            {"optionId": "a", "name": "Allow", "kind": "allow_once"},
            {"optionId": "b", "name": "Always", "kind": "allow_always"},
            {"optionId": "c", "name": "Deny", "kind": "reject_once"}]);
        let ids = |garde| {
            offerts(&o, garde)
                .into_iter()
                .map(|c| c.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(false), ["a", "b", "c"]);
        assert_eq!(ids(true), ["a", "c"]);
    }

    #[test]
    fn says_its_models_in_the_two_known_ways() {
        let noms = |o: &Offre| o.liste.iter().map(|m| m.nom.clone()).collect::<Vec<_>>();
        let (o, c) = offre(
            &json!({"models": {"currentModelId": "b", "availableModels": [{"modelId": "a", "name": "A 1"}, {"modelId": "b", "name": "B 2"}]}}),
        );
        assert_eq!(
            (noms(&o), c),
            (vec!["A 1".into(), "B 2".into()], Reglages::default())
        );
        assert_eq!(o.actuel.unwrap().nom, "B 2");
        let (o, c) = offre(&json!({"configOptions": [
            {"id": "mode", "category": "mode", "type": "select", "currentValue": "x", "options": [{"value": "x", "name": "X"}]},
            {"id": "m", "category": "model", "type": "select", "currentValue": "a", "options": [
                {"group": "g", "name": "G", "options": [{"value": "a", "name": "A 1"}]}, {"group": "h", "name": "H", "options": [{"value": "b", "name": "B 2"}]}]}]}));
        assert_eq!(noms(&o), ["A 1", "B 2"]);
        assert_eq!(
            (o.actuel.unwrap().id, c.modele),
            ("a".into(), Some("m".into()))
        );
        assert_eq!(offre(&json!({"sessionId": "s"})).0, Offre::default());
        // Antigravity says both: two models in its setting, eight with how hard they think.
        let (o, c) = offre(&json!({
            "models": {"currentModelId": "a-high", "availableModels": [{"modelId": "a-high", "name": "A (High)"}, {"modelId": "a-low", "name": "A (Low)"}]},
            "configOptions": [{"id": "m", "category": "model", "type": "select", "currentValue": "a", "options": [{"value": "a", "name": "A"}]}]}));
        assert_eq!((o.actuel.unwrap().nom, c.modele), ("A (High)".into(), None));
        // With a setting of its own for how hard it thinks, both are chosen apart, and an old choice still works.
        let (o, c) = offre(&json!({
            "models": {"currentModelId": "a-high", "availableModels": [{"modelId": "a-high", "name": "A (High)"}, {"modelId": "a-low", "name": "A (Low)"}]},
            "configOptions": [
                {"id": "m", "category": "model", "type": "select", "currentValue": "a", "options": [{"value": "a", "name": "A"}]},
                {"id": "t", "category": "thought_level", "type": "select", "currentValue": "high", "options": [{"value": "low", "name": "Low"}, {"value": "high", "name": "High"}]}]}));
        assert_eq!((noms(&o), o.efforts.len()), (vec!["A".into()], 2));
        assert_eq!(
            (
                c.modele.as_deref(),
                c.effort.as_deref(),
                o.effort.as_deref()
            ),
            (Some("m"), Some("t"), Some("high"))
        );
        assert_eq!(separe(&o, "a-low"), Some(("a".into(), Some("low".into()))));
        assert_eq!(separe(&o, "a"), Some(("a".into(), None)));
        assert_eq!(separe(&o, "b"), None);
    }

    #[test]
    fn a_new_ai_is_told_what_was_said() {
        assert_eq!(rappel(&[]), None);
        let long = |n: usize| (format!("question {n}"), "r".repeat(900));
        let l: Vec<_> = (0..20).map(long).collect();
        let r = rappel(&l).unwrap();
        assert!(r.contains("question 19") && !r.contains("question 2\n") && r.len() < 6_500);
    }

    #[test]
    fn its_memory_comes_with_its_size() {
        let mut j = Jauge::default();
        pese(
            &mut j,
            &json!({"sessionUpdate": "tool_call_update", "content": [{"type": "content", "content": {"text": "a".repeat(350)}}]}),
        );
        let m = pese(
            &mut j,
            &json!({"sessionUpdate": "usage_update", "used": 1000, "size": 8000}),
        );
        assert!(
            matches!(m, Some(Evenement::Memoire(m)) if m.place == Some(8000) && m.parts == [900, 100, 0])
        );
    }

    #[test]
    fn counts_only_what_is_said() {
        assert_eq!(
            conso(&json!({"inputTokens": 5, "outputTokens": 2}))
                .unwrap()
                .entree,
            5
        );
        assert_eq!(conso(&Value::Null), None);
    }

    /// A program that speaks ACP, played by this same test program. Never run by itself.
    #[test]
    #[ignore = "played by the tests below"]
    fn faux_programme() {
        let dis = |v: Value| println!("\n{v}");
        let (mut dits, mut question) = (Vec::new(), Value::Null);
        // What it asks to do, one after the other.
        let actes = [
            json!({"kind": "execute", "title": "ls", "rawInput": {"command": "ls"}}),
            json!({"kind": "execute", "title": "npm", "rawInput": {"command": "npm install three"}}),
            json!({"kind": "execute", "title": "py", "rawInput": {"command": "python a.py"}}),
            json!({"kind": "execute", "title": "rm", "rawInput": {"command": "rm film.json"}}),
            json!({"name": "call_mcp_tool", "rawInput": {"ServerName": "motion-studio", "ToolName": "project_render"}}),
        ];
        let demande = |i: usize| {
            json!({"jsonrpc": "2.0", "id": 900 + i, "method": "session/request_permission", "params": {"toolCall": actes[i], "options": [
                {"optionId": "o", "name": "Allow", "kind": "allow_once"}, {"optionId": "n", "name": "Deny", "kind": "reject_once"}]}})
        };
        for l in std::io::stdin().lines().map_while(Result::ok) {
            let v: Value = serde_json::from_str(&l).unwrap();
            let rend = |r: Value| dis(json!({"jsonrpc": "2.0", "id": v["id"], "result": r}));
            let options = |m: &str, e: &str| {
                json!([
                    {"id": "m", "category": "model", "type": "select", "currentValue": m, "options": [{"value": "a", "name": "A"}, {"value": "b", "name": "B"}]},
                    {"id": "t", "category": "thought_level", "type": "select", "currentValue": e, "options": [{"value": "low", "name": "Low"}, {"value": "high", "name": "High"}]}])
            };
            match v["method"].as_str() {
                Some("initialize") => {
                    let auth = json!({"logout": {}});
                    rend(
                        json!({"agentCapabilities": {"auth": auth, "sessionCapabilities": {"resume": {}}}}),
                    );
                }
                Some("logout") => rend(json!({})),
                Some("session/resume") if v["params"]["sessionId"] == "perdue" => {
                    dis(
                        json!({"jsonrpc": "2.0", "id": v["id"], "error": {"code": -32002, "message": "not found"}}),
                    );
                }
                Some("session/resume") => rend(json!({"configOptions": options("a", "high")})),
                Some("session/new") => {
                    rend(json!({"sessionId": "neuve", "configOptions": options("a", "high")}))
                }
                Some("session/set_config_option") => {
                    let q = &v["params"];
                    let b = if q["configId"] == "m" {
                        ("b", "high")
                    } else {
                        ("b", "low")
                    };
                    rend(json!({"configOptions": options(b.0, b.1)}));
                }
                Some("session/prompt") => {
                    question = v.clone();
                    dis(demande(0));
                }
                _ => {
                    dits.push(
                        v["result"]["outcome"]["optionId"]
                            .as_str()
                            .unwrap_or("-")
                            .to_owned(),
                    );
                    if dits.len() < actes.len() {
                        dis(demande(dits.len()));
                        continue;
                    }
                    let mots = format!(
                        "{} | {}",
                        dits.join(""),
                        question["params"]["prompt"][0]["text"].as_str().unwrap()
                    );
                    dis(
                        json!({"jsonrpc": "2.0", "method": "session/update", "params": {"update": {"sessionUpdate": "agent_message_chunk", "content": {"type": "text", "text": mots}}}}),
                    );
                    dis(json!({"jsonrpc": "2.0", "id": question["id"], "result": {}}));
                }
            }
        }
    }
    const FAUX: [&str; 4] = [
        "acp::tests::faux_programme",
        "--exact",
        "--ignored",
        "--nocapture",
    ];

    struct Rien;
    impl crate::Outils for Rien {
        fn liste(&self) -> Vec<(&'static str, String, Value)> {
            vec![]
        }
        fn genre(&self, _: &str) -> Genre {
            Genre::Autre
        }
        fn appelle(&self, _: &str, _: &Value) -> Result<crate::Rendu, String> {
            Err(String::new())
        }
    }
    fn parle(session: Option<&str>) -> Vec<Evenement> {
        use crate::Lien;
        use std::sync::Arc;
        let moi = std::env::current_exe().unwrap().display().to_string();
        let ia: &'static crate::ias::Ia =
            Box::leak(Box::new(crate::ias::Ia::essai_programme(moi.leak(), &FAUX)));
        let lien = Lien::ouvre(Demarrage {
            ia,
            dossier: std::env::temp_dir(),
            consigne: "CONSIGNE".into(),
            modele: Some("b".into()),
            effort: Some("low".into()),
            session: session.map(Into::into),
            passe: vec![("q".into(), "r".into())],
            mcp: vec![],
            outils: Arc::new(Rien),
            reveille: Arc::new(|| {}),
        });
        lien.ordonne(Ordre::Demande(String::from("vas-y").into()));
        let mut e = Vec::new();
        for _ in 0..1000 {
            while let Some(un) = lien.suivant() {
                if let Evenement::Permission { id, .. } = &un {
                    lien.ordonne(Ordre::Permet {
                        id: id.clone(),
                        choix: Some("n".into()),
                    });
                }
                e.push(un);
            }
            if matches!(e.last(), Some(Evenement::Fini | Evenement::Faute(_))) {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        e
    }
    fn texte(e: &[Evenement]) -> String {
        let t = e.iter().filter_map(|e| match e {
            Evenement::Texte(t) => Some(t.as_str()),
            _ => None,
        });
        t.collect()
    }

    #[test]
    fn a_conversation_is_taken_up_again_and_only_what_matters_is_asked() {
        let e = parle(Some("ancienne"));
        // Free, noted, sent back to its tools, refused by the person, free.
        assert_eq!(texte(&e), "oonno | vas-y", "{e:?}");
        let combien = |f: fn(&Evenement) -> bool| e.iter().filter(|e| f(e)).count();
        assert_eq!(combien(|e| matches!(e, Evenement::Permission { .. })), 1);
        assert_eq!(combien(|e| matches!(e, Evenement::Note(_))), 2);
        assert!(e.contains(&Evenement::Session("ancienne".into())));
        assert!(e.contains(&Evenement::Pret(Some("B".into()))));
        assert!(e.iter().any(
            |e| matches!(e, Evenement::Efforts { liste, actuel: Some(a) } if liste.len() == 2 && a == "low")
        ));
    }

    #[test]
    fn a_conversation_its_program_lost_starts_again_with_what_was_said() {
        let e = parle(Some("perdue"));
        let t = texte(&e);
        assert!(
            t.contains("CONSIGNE") && t.contains("La personne : q"),
            "{e:?}"
        );
        assert!(e.contains(&Evenement::Session("neuve".into())));
    }

    #[test]
    fn signing_out_is_asked_to_the_program_of_the_brand() {
        let moi = std::env::current_exe().unwrap();
        assert_eq!(sors(&moi, &FAUX), Ok(true));
    }
}

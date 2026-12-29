//! Agent Client Protocol: https://agentclientprotocol.com, JSON-RPC over the lines of a program.

use crate::jauge::Jauge;
use crate::programme::{Entree, Programme};
use crate::{Avance, Choix, Conso, Demarrage, Etat, Evenement, Genre, Ordre, Voix};
use ms_core::langue::l;
use serde_json::{json, Value};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

const BONJOUR: u64 = 1;
const SESSION: u64 = 2;
const CONNEXION: u64 = 3;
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
    let mut p = Programme::lance(programme, &args, &ici, a_faire)?;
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
    let mut p = Programme::lance(&programme, &args, &d.dossier, ordres)?;
    let mcp: Vec<Value> = d
        .mcp
        .iter()
        .map(|(c, a)| json!({"name": "motion-studio", "command": c, "args": a, "env": []}))
        .collect();
    let ouvre = requete(
        SESSION,
        "session/new",
        json!({"cwd": d.dossier, "mcpServers": mcp}),
    );
    p.envoie(&bonjour())?;
    let (mut entrees, mut session, mut suivante, mut attend) =
        (Vec::new(), None::<String>, PREMIERE, Vec::<String>::new());
    let (mut consigne, mut jauge) = (Some(d.consigne.clone()), Jauge::default());
    loop {
        let e = p.recu.recv().unwrap_or(Entree::Quitte);
        match e {
            Entree::Quitte => return Ok(()),
            Entree::Mort => return Err(p.derniers_mots()),
            Entree::Ordre(Ordre::Demande(q)) => attend.push(q),
            Entree::Ordre(Ordre::SeConnecte(m)) => p.envoie(&requete(CONNEXION, "authenticate", json!({"methodId": m})))?,
            Entree::Ordre(Ordre::Permet { id, choix }) => {
                let r = choix.map_or(json!({"outcome": "cancelled"}), |c| json!({"outcome": "selected", "optionId": c}));
                p.envoie(&json!({"jsonrpc": "2.0", "id": id, "result": {"outcome": r}}))?;
            }
            Entree::Ordre(Ordre::Arrete) => {
                if let Some(s) = &session {
                    p.envoie(&json!({"jsonrpc": "2.0", "method": "session/cancel", "params": {"sessionId": s}}))?;
                }
            }
            Entree::Ligne(v) => match (v["method"].as_str(), v["id"].as_u64()) {
                (Some("session/update"), _) => {
                    if let Some(e) = pese(&mut jauge, &v["params"]["update"]) {
                        dit.dis(e);
                    }
                    if let Some(e) = lis(&v["params"]["update"]) {
                        dit.dis(e);
                    }
                }
                (Some("session/request_permission"), _) => {
                    let un = |o: &Value| Some(Choix { id: o["optionId"].as_str()?.into(), nom: o["name"].as_str()?.into(), oui: o["kind"].as_str().is_some_and(|k| k.starts_with("allow")) });
                    dit.dis(Evenement::Permission {
                        id: v["id"].clone(),
                        quoi: v["params"]["toolCall"]["title"].as_str().unwrap_or(l("une action", "an action")).into(),
                        choix: v["params"]["options"].as_array().into_iter().flatten().filter_map(un).collect(),
                    });
                }
                // Asked for something this window never offered.
                (Some(_), Some(_)) => p.envoie(&json!({"jsonrpc": "2.0", "id": v["id"], "error": {"code": -32601, "message": "Method not found"}}))?,
                (Some(_), None) => {}
                (None, Some(id)) => {
                    let faute = v["error"]["message"].as_str();
                    match (id, faute) {
                        (BONJOUR, None) => {
                            entrees = moyens(&v["result"]["authMethods"]);
                            p.envoie(&ouvre)?;
                        }
                        (CONNEXION, None) => p.envoie(&ouvre)?,
                        (SESSION, None) => {
                            session = v["result"]["sessionId"].as_str().map(str::to_owned);
                            dit.dis(Evenement::Pret(v["result"]["models"]["currentModelId"].as_str().map(str::to_owned)));
                        }
                        (SESSION, Some(_)) if v["error"]["code"].as_i64() == Some(INCONNU) && !entrees.is_empty() => dit.dis(Evenement::SeConnecter(entrees.clone())),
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
        if let Some(s) = &session {
            for q in attend.drain(..) {
                jauge.parle(&q);
                // The first question carries who the AI is here: the protocol has no other place for it.
                let q = consigne.take().map_or(q.clone(), |c| format!("{c}\n\n{q}"));
                p.envoie(&requete(
                    suivante,
                    "session/prompt",
                    json!({"sessionId": s, "prompt": [{"type": "text", "text": q}]}),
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
                par: None
            })
        );
        assert_eq!(
            lis(&json!({"sessionUpdate": "available_commands_update"})),
            None
        );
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
}

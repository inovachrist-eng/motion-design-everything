//! Agent Client Protocol: https://agentclientprotocol.com, JSON-RPC over the lines of a program.

use crate::jauge::Jauge;
use crate::programme::{Entree, Programme};
use crate::{
    Avance, Choix, Conso, Demarrage, Etat, Evenement, Genre, Greffe, Modele, Offre, Ordre, Voix,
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

/// The models a session says it has, and the setting that holds them. Without a setting, they have their own request.
fn offre(r: &Value) -> (Offre, Option<String>) {
    let un = |m: &Value, id: &str| {
        let id = m[id].as_str()?;
        Some(Modele {
            id: id.into(),
            nom: m["name"].as_str().unwrap_or(id).into(),
        })
    };
    let reglage = r["configOptions"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|c| c["category"] == "model" && c["type"] == "select");
    // Some say both ways, and the model with how hard it thinks only in the older one: the more precise is kept.
    let nombre = |v: &Value| v.as_array().map_or(0, Vec::len);
    let reglage =
        reglage.filter(|c| nombre(&r["models"]["availableModels"]) <= nombre(&c["options"]));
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
    let reglage = reglage.and_then(|c| c["id"].as_str().map(str::to_owned));
    (Offre { liste, actuel }, reglage)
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

/// Tools of Motion Studio that change nothing: asking the person each time would only stop the work.
const LIT: [&str; 10] = [
    "get_skill",
    "more_tools",
    "atelier_search",
    "atelier_read",
    "project_get",
    "project_list",
    "project_read",
    "film_elements",
    "film_check",
    "film_status",
];
const TOUJOURS: &str = "motion-studio:toujours";

/// The tool of Motion Studio this request is about. Read from what is really called, never from its title.
fn notre(appel: &Value) -> Option<&str> {
    if appel["name"] == "call_mcp_tool" {
        let r = &appel["rawInput"];
        return (r["ServerName"] == "motion-studio").then(|| r["ToolName"].as_str())?;
    }
    appel["_meta"]["claudeCode"]["toolName"]
        .as_str()?
        .strip_prefix("mcp__motion-studio__")
}

/// The answer that allows this once, among those the program offers.
fn oui_une_fois(options: &Value) -> Option<String> {
    let mut o = options.as_array()?.iter();
    o.find(|o| o["kind"] == "allow_once")?["optionId"]
        .as_str()
        .map(str::to_owned)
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

fn permet(id: &Value, choix: Option<String>) -> Value {
    let r = choix.map_or(
        json!({"outcome": "cancelled"}),
        |c| json!({"outcome": "selected", "optionId": c}),
    );
    json!({"jsonrpc": "2.0", "id": id, "result": {"outcome": r}})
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
    let mut p = Programme::lance(&programme, &args, &d.dossier, &[], ordres)?;
    let mcp: Vec<Value> = d.mcp.iter().map(Greffe::acp).collect();
    let ouvre = requete(
        SESSION,
        "session/new",
        json!({"cwd": d.dossier, "mcpServers": mcp}),
    );
    p.envoie(&bonjour())?;
    let (mut entrees, mut session, mut suivante, mut attend) =
        (Vec::new(), None::<String>, PREMIERE, Vec::<String>::new());
    let (mut consigne, mut jauge) = (Some(d.consigne.clone()), Jauge::default());
    // The model asked for, until the program says it took it: no question leaves before.
    let mut voulu = None::<Modele>;
    let mut par_reglage = false;
    // Tools of Motion Studio the person allowed for the whole conversation, and the requests that may lead there.
    let (mut ouverts, mut poses) = (Vec::<String>::new(), Vec::<(Value, String, String)>::new());
    loop {
        let e = p.recu.recv().unwrap_or(Entree::Quitte);
        match e {
            Entree::Quitte => return Ok(()),
            Entree::Mort => return Err(p.derniers_mots()),
            Entree::Ordre(Ordre::Demande(q)) => attend.push(q),
            Entree::Ordre(Ordre::SeConnecte(m)) => p.envoie(&requete(CONNEXION, "authenticate", json!({"methodId": m})))?,
            Entree::Ordre(Ordre::Permet { id, choix }) => {
                let pose = poses.iter().position(|q| q.0 == id).map(|i| poses.swap_remove(i));
                let choix = match (choix, pose) {
                    (Some(c), Some((_, outil, oui))) if c == TOUJOURS => {
                        ouverts.push(outil);
                        Some(oui)
                    }
                    (c, _) => c,
                };
                p.envoie(&permet(&id, choix))?;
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
                    // It can change by itself, when the one in use is full.
                    if v["params"]["update"]["sessionUpdate"] == "config_option_update" && par_reglage && voulu.is_none() {
                        if let Some(m) = offre(&v["params"]["update"]).0.actuel {
                            dit.dis(Evenement::Pret(Some(m.nom)));
                        }
                    }
                }
                (Some("session/request_permission"), _) => {
                    let (appel, options) = (&v["params"]["toolCall"], &v["params"]["options"]);
                    let outil = notre(appel);
                    let oui = oui_une_fois(options);
                    if outil.is_some_and(|o| LIT.contains(&o) || ouverts.iter().any(|a| a == o)) && oui.is_some() {
                        p.envoie(&permet(&v["id"], oui))?;
                        continue;
                    }
                    let mut offerts: Vec<Choix> = options.as_array().into_iter().flatten().filter_map(choix).collect();
                    let mut quoi = appel["title"].as_str().unwrap_or(l("une action", "an action")).to_owned();
                    if let Some(o) = outil {
                        quoi = dis!("Me servir de l’outil {o} de Motion Studio.", "Use the {o} tool of Motion Studio.");
                        if let Some(oui) = oui {
                            poses.push((v["id"].clone(), o.into(), oui));
                            let nom = l("Autoriser pour cette discussion", "Allow for this conversation").into();
                            offerts.insert(1.min(offerts.len()), Choix { id: TOUJOURS.into(), nom, oui: false });
                        }
                    }
                    dit.dis(Evenement::Permission { id: v["id"].clone(), quoi, choix: offerts });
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
                            let (o, reglage) = offre(&v["result"]);
                            par_reglage = reglage.is_some();
                            let autre = d.modele.as_deref().filter(|m| o.actuel.as_ref().is_none_or(|a| a.id != *m));
                            match autre {
                                None => dit.dis(Evenement::Pret(o.actuel.map(|m| m.nom))),
                                Some(id) => {
                                    let m = o.liste.into_iter().find(|m| m.id == id).ok_or_else(|| perdu(d.ia.nom, id))?;
                                    let (methode, quoi) = match reglage {
                                        Some(c) => ("session/set_config_option", json!({"sessionId": session, "configId": c, "value": id})),
                                        None => ("session/set_model", json!({"sessionId": session, "modelId": id})),
                                    };
                                    p.envoie(&requete(MODELE, methode, quoi))?;
                                    voulu = Some(m);
                                }
                            }
                        }
                        (MODELE, None) => {
                            let dit_par_elle = offre(&v["result"]).0.actuel;
                            dit.dis(Evenement::Pret(dit_par_elle.or(voulu.take()).map(|m| m.nom)));
                            voulu = None;
                        }
                        // Never another model than the one chosen, without a word.
                        (MODELE, Some(m)) => return Err(format!("{} {m}", perdu(d.ia.nom, &voulu.map_or_else(String::new, |v| v.nom)))),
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
        if let Some(s) = session.as_ref().filter(|_| voulu.is_none()) {
            for q in attend.drain(..) {
                let q = d.complete(q);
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
    fn knows_the_tools_of_motion_studio_by_what_is_called() {
        let agy = |s: &str| json!({"name": "call_mcp_tool", "title": "MCP Tool get_skill", "rawInput": {"ServerName": s, "ToolName": "get_skill"}});
        assert_eq!(notre(&agy("motion-studio")), Some("get_skill"));
        assert_eq!(notre(&agy("autre")), None);
        let claude =
            json!({"_meta": {"claudeCode": {"toolName": "mcp__motion-studio__project_write"}}});
        assert_eq!(notre(&claude), Some("project_write"));
        assert!(!LIT.contains(&"project_write"));
        // A title proves nothing.
        assert_eq!(
            notre(&json!({"name": "run_command", "title": "mcp__motion-studio__get_skill"})),
            None
        );
        let o = json!([{"optionId": "a", "kind": "allow_always"}, {"optionId": "b", "kind": "allow_once"}]);
        assert_eq!(oui_une_fois(&o), Some("b".into()));
    }

    #[test]
    fn says_its_models_in_the_two_known_ways() {
        let noms = |o: &Offre| o.liste.iter().map(|m| m.nom.clone()).collect::<Vec<_>>();
        let (o, c) = offre(
            &json!({"models": {"currentModelId": "b", "availableModels": [{"modelId": "a", "name": "A 1"}, {"modelId": "b", "name": "B 2"}]}}),
        );
        assert_eq!((noms(&o), c), (vec!["A 1".into(), "B 2".into()], None));
        assert_eq!(o.actuel.unwrap().nom, "B 2");
        let (o, c) = offre(&json!({"configOptions": [
            {"id": "mode", "category": "mode", "type": "select", "currentValue": "x", "options": [{"value": "x", "name": "X"}]},
            {"id": "m", "category": "model", "type": "select", "currentValue": "a", "options": [
                {"group": "g", "name": "G", "options": [{"value": "a", "name": "A 1"}]}, {"group": "h", "name": "H", "options": [{"value": "b", "name": "B 2"}]}]}]}));
        assert_eq!(noms(&o), ["A 1", "B 2"]);
        assert_eq!((o.actuel.unwrap().id, c), ("a".into(), Some("m".into())));
        assert_eq!(offre(&json!({"sessionId": "s"})).0, Offre::default());
        // Antigravity says both: two models in its setting, eight with how hard they think.
        let (o, c) = offre(&json!({
            "models": {"currentModelId": "a-high", "availableModels": [{"modelId": "a-high", "name": "A (High)"}, {"modelId": "a-low", "name": "A (Low)"}]},
            "configOptions": [{"id": "m", "category": "model", "type": "select", "currentValue": "a", "options": [{"value": "a", "name": "A"}]}]}));
        assert_eq!((o.actuel.unwrap().nom, c), ("A (High)".into(), None));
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

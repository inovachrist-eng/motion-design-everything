//! Claude Code of the person, as they installed it: it keeps its own sign-in, never seen here.

use crate::jauge::Jauge;
use crate::programme::{Entree, Programme};
use crate::{debut, Avance, Choix, Conso, Demarrage, Etat, Evenement, Genre, Ordre, Voix, EQUIPE};
use ms_core::langue::l;
use serde_json::{json, Map, Value};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;

fn genre(nom: &str) -> Genre {
    match nom {
        "Read" | "Glob" | "NotebookRead" => Genre::Lire,
        "Write" | "Edit" | "MultiEdit" => Genre::Ecrire,
        "Grep" | "WebSearch" | "WebFetch" => Genre::Chercher,
        "Bash" | "PowerShell" => Genre::Lancer,
        "Task" | "Agent" => Genre::Agent,
        n if n.ends_with("_write") => Genre::Ecrire,
        n if n.ends_with("_read") || n.ends_with("_get") => Genre::Lire,
        _ => Genre::Autre,
    }
}
/// What a step is about, in one line.
fn sujet(avec: &Value) -> Option<String> {
    let c = [
        "file_path",
        "path",
        "pattern",
        "query",
        "command",
        "description",
        "project",
        "name",
        "url",
    ];
    c.iter()
        .find_map(|k| avec[*k].as_str())
        .map(|s| debut(s, 160))
}

/// What one line of Claude Code says. A line can say several things.
pub fn lis(v: &Value) -> Vec<Evenement> {
    let par = v["parent_tool_use_id"].as_str().map(str::to_owned);
    let blocs = || v["message"]["content"].as_array().into_iter().flatten();
    match v["type"].as_str() {
        Some("system") if v["subtype"] == "init" => {
            vec![Evenement::Pret(v["model"].as_str().map(str::to_owned))]
        }
        Some("stream_event") if par.is_none() => {
            let d = &v["event"]["delta"];
            let texte = d["text"].as_str().map(|t| Evenement::Texte(t.into()));
            texte
                .or(d["thinking"].as_str().map(|t| Evenement::Pensee(t.into())))
                .into_iter()
                .collect()
        }
        Some("assistant") => blocs()
            .filter(|b| b["type"] == "tool_use")
            .filter_map(|b| {
                let nom = b["name"].as_str()?;
                Some(Evenement::Pas {
                    id: b["id"].as_str()?.into(),
                    nom: Some(nom.rsplit("__").next().unwrap_or(nom).into()),
                    genre: Some(genre(nom)),
                    etat: Etat::EnCours,
                    detail: sujet(&b["input"]),
                    par: par.clone(),
                })
            })
            .collect(),
        Some("user") => blocs()
            .filter(|b| b["type"] == "tool_result")
            .filter_map(|b| {
                let rate = b["is_error"].as_bool().unwrap_or(false);
                let mots = b["content"].as_str().or(b["content"][0]["text"].as_str());
                Some(Evenement::Pas {
                    id: b["tool_use_id"].as_str()?.into(),
                    nom: None,
                    genre: None,
                    etat: if rate { Etat::Rate } else { Etat::Fait },
                    detail: mots.map(|m| debut(m, 1200)),
                    par: par.clone(),
                })
            })
            .collect(),
        Some("result") => {
            let u = &v["usage"];
            let n = |k: &str| u[k].as_u64().unwrap_or(0);
            let mut e = Vec::new();
            if n("input_tokens") + n("output_tokens") > 0 {
                e.push(Evenement::Conso(Conso {
                    entree: n("input_tokens") + n("cache_creation_input_tokens"),
                    sortie: n("output_tokens"),
                    cache: n("cache_read_input_tokens"),
                    cout: v["total_cost_usd"].as_f64(),
                }));
            }
            let mots = v["result"].as_str().unwrap_or_default();
            if !v["is_error"].as_bool().unwrap_or(false) {
                e.push(Evenement::Fini);
            } else if ["/login", "authenticate", "OAuth", "API key"]
                .iter()
                .any(|m| mots.contains(m))
            {
                e.push(Evenement::SeConnecter(vec![Choix {
                    id: "terminal".into(),
                    nom: l("Se connecter à Claude", "Sign in to Claude").into(),
                    oui: true,
                }]));
            } else {
                e.push(Evenement::Faute(if mots.is_empty() {
                    l(
                        "Claude s'est arrêté avant la fin.",
                        "Claude stopped before the end.",
                    )
                    .into()
                } else {
                    mots.into()
                }));
            }
            e
        }
        _ => vec![],
    }
}

/// Follows its memory. A sub-agent has its own, not counted here.
fn pese(j: &mut Jauge, pris: &mut u64, v: &Value) -> Option<Evenement> {
    if !v["parent_tool_use_id"].is_null() {
        return None;
    }
    let blocs = || v["message"]["content"].as_array().into_iter().flatten();
    match v["type"].as_str()? {
        "assistant" => {
            for b in blocs() {
                match b["type"].as_str() {
                    Some("text") => j.parle(b["text"].as_str().unwrap_or_default()),
                    Some("tool_use") => j.parle(&b["input"].to_string()),
                    _ => {}
                }
            }
            let u = &v["message"]["usage"];
            *pris = [
                "input_tokens",
                "cache_creation_input_tokens",
                "cache_read_input_tokens",
                "output_tokens",
            ]
            .iter()
            .filter_map(|k| u[*k].as_u64())
            .sum();
        }
        "user" => {
            for b in blocs().filter(|b| b["type"] == "tool_result") {
                match b["content"].as_array() {
                    Some(l) => l
                        .iter()
                        .filter_map(|m| m["text"].as_str())
                        .for_each(|m| j.lit(m)),
                    None => j.lit(b["content"].as_str().unwrap_or_default()),
                }
            }
            return None;
        }
        // Sub-agents can use a smaller model: the main one is the one that read the most.
        "result" => {
            let lu = |m: &Value| {
                m["cacheReadInputTokens"].as_u64().unwrap_or(0)
                    + m["inputTokens"].as_u64().unwrap_or(0)
            };
            let m = v["modelUsage"]
                .as_object()?
                .values()
                .max_by_key(|m| lu(m))?;
            j.place = m["contextWindow"].as_u64().or(j.place);
        }
        _ => return None,
    }
    (*pris > 0).then(|| Evenement::Memoire(j.mesure(*pris)))
}

fn equipe() -> Value {
    let un = |(nom, quand, qui): &(&str, &str, &str)| {
        let mut a = json!({"description": quand, "prompt": qui});
        if *nom == "relecture" {
            a["disallowedTools"] =
                json!(["Write", "Edit", "Bash", "mcp__motion-studio__project_write"]);
        }
        ((*nom).to_owned(), a)
    };
    Value::Object(EQUIPE.iter().map(un).collect::<Map<_, _>>())
}

pub fn mene(d: &Demarrage, ordres: Receiver<Ordre>, dit: &Voix) -> Result<(), String> {
    let programme = d.ia.trouve().ok_or(l(
        "Claude Code n'est pas sur ce PC.",
        "Claude Code is not on this PC.",
    ))?;
    let mut args: Vec<String> = [
        "-p",
        "--verbose",
        "--input-format",
        "stream-json",
        "--output-format",
        "stream-json",
        "--include-partial-messages",
        "--permission-mode",
        "acceptEdits",
    ]
    .map(Into::into)
    .into();
    // It reads and writes in the folder of the film; a command of the system stays closed to it.
    args.extend([
        "--allowedTools".into(),
        "Read,Glob,Grep,Write,Edit,WebSearch,WebFetch,Task,mcp__motion-studio".into(),
    ]);
    args.extend([
        "--append-system-prompt".into(),
        d.consigne.clone(),
        "--agents".into(),
        equipe().to_string(),
    ]);
    if let Some(m) = &d.modele {
        args.extend(["--model".into(), m.clone()]);
    }
    if let Some((c, a)) = &d.mcp {
        args.extend([
            "--mcp-config".into(),
            json!({"mcpServers": {"motion-studio": {"command": c, "args": a}}}).to_string(),
            "--strict-mcp-config".into(),
        ]);
    }
    let mut p = Programme::lance(&programme, &args, &d.dossier, ordres)?;
    dit.dis(Evenement::Pret(d.modele.clone()));
    let (mut n, mut jauge, mut pris) = (0u32, Jauge::default(), 0);
    loop {
        match p.recu.recv().unwrap_or(Entree::Quitte) {
            Entree::Quitte => return Ok(()),
            Entree::Mort => return Err(p.derniers_mots()),
            Entree::Ordre(Ordre::Demande(q)) => {
                jauge.parle(&q);
                p.envoie(&json!({"type": "user", "message": {"role": "user", "content": q}}))?
            }
            Entree::Ordre(Ordre::Arrete) => {
                n += 1;
                p.envoie(&json!({"type": "control_request", "request_id": format!("arret-{n}"), "request": {"subtype": "interrupt"}}))?;
            }
            // The window signs in through `porte`, then asks again.
            Entree::Ordre(Ordre::SeConnecte(_) | Ordre::Permet { .. }) => {}
            Entree::Ligne(v) => {
                if let Some(e) = pese(&mut jauge, &mut pris, &v) {
                    dit.dis(e);
                }
                lis(&v).into_iter().for_each(|e| dit.dis(e));
            }
        }
    }
}

/// Asks Claude Code whether the person is signed in. Only yes or no is read.
pub fn connecte(programme: &std::path::Path) -> Option<bool> {
    let mut c = std::process::Command::new(programme);
    c.args(["auth", "status"])
        .stdin(std::process::Stdio::null());
    crate::programme::sans_fenetre(&mut c);
    serde_json::from_slice::<Value>(&c.output().ok()?.stdout).ok()?["loggedIn"].as_bool()
}

/// Signs in through the browser, which Claude Code opens and waits for by itself.
pub fn entre(
    programme: &std::path::Path,
    stop: &AtomicBool,
    dit: &dyn Fn(Avance),
) -> Result<(), String> {
    if connecte(programme) == Some(true) {
        return Ok(());
    }
    let mut c = std::process::Command::new(programme);
    // Its words hold a link of the person: they are not read.
    c.args(["auth", "login"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    crate::programme::sans_fenetre(&mut c);
    let mut p = c.spawn().map_err(|e| e.to_string())?;
    crate::programme::attache(&p);
    dit(Avance::Navigateur);
    loop {
        if stop.load(Ordering::Relaxed) {
            let _ = p.kill();
            let _ = p.wait();
            return Err(String::new());
        }
        if p.try_wait().map_err(|e| e.to_string())?.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    if connecte(programme) == Some(true) {
        Ok(())
    } else {
        Err(l(
            "La connexion n'est pas allée au bout. Tu peux réessayer.",
            "The sign-in did not finish. You can try again.",
        )
        .into())
    }
}

/// The same in its own window, for when the browser does not come back by itself: nothing typed there passes through here.
pub fn ouvre_sa_porte(programme: &std::path::Path) -> Result<(), String> {
    let mut c = std::process::Command::new(programme);
    c.args(["auth", "login"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0000_0010); // CREATE_NEW_CONSOLE
    }
    c.spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_memory_is_the_last_reading_not_the_sum() {
        let (mut j, mut pris) = (Jauge::default(), 0);
        let mut va = |v: Value| pese(&mut j, &mut pris, &v);
        let dit = |n: u64| json!({"type": "assistant", "message": {"content": [], "usage": {"input_tokens": 4, "cache_read_input_tokens": n, "output_tokens": 6}}});
        va(dit(20_000));
        va(
            json!({"type": "user", "message": {"content": [{"type": "tool_result", "content": "a".repeat(7000)}]}}),
        );
        // The specialist reads apart.
        let mut aide = dit(90_000);
        aide["parent_tool_use_id"] = json!("x");
        assert_eq!(va(aide), None);
        va(dit(22_000));
        let fin = va(
            json!({"type": "result", "modelUsage": {"petit": {"inputTokens": 9, "contextWindow": 1}, "grand": {"inputTokens": 99, "contextWindow": 200_000}}}),
        );
        let Some(Evenement::Memoire(m)) = fin else {
            panic!("no memory")
        };
        assert_eq!(
            (m.pris, m.place, m.parts),
            (22_010, Some(200_000), [20_010, 2000, 0])
        );
    }

    #[test]
    fn a_step_then_its_result() {
        let a = lis(
            &json!({"type": "assistant", "message": {"content": [{"type": "text", "text": "x"}, {"type": "tool_use", "id": "t1", "name": "mcp__motion-studio__project_write", "input": {"project": "mercure"}}]}}),
        );
        assert_eq!(
            a,
            [Evenement::Pas {
                id: "t1".into(),
                nom: Some("project_write".into()),
                genre: Some(Genre::Ecrire),
                etat: Etat::EnCours,
                detail: Some("mercure".into()),
                par: None
            }]
        );
        let b = lis(
            &json!({"type": "user", "parent_tool_use_id": "p", "message": {"content": [{"type": "tool_result", "tool_use_id": "t1", "is_error": true, "content": "non"}]}}),
        );
        assert_eq!(
            b,
            [Evenement::Pas {
                id: "t1".into(),
                nom: None,
                genre: None,
                etat: Etat::Rate,
                detail: Some("non".into()),
                par: Some("p".into())
            }]
        );
    }

    #[test]
    fn the_end_tells_the_cost_or_the_door() {
        let f = lis(
            &json!({"type": "result", "is_error": false, "total_cost_usd": 0.02, "usage": {"input_tokens": 10, "output_tokens": 4, "cache_read_input_tokens": 90}}),
        );
        assert_eq!(
            f,
            [
                Evenement::Conso(Conso {
                    entree: 10,
                    sortie: 4,
                    cache: 90,
                    cout: Some(0.02)
                }),
                Evenement::Fini
            ]
        );
        let c = lis(
            &json!({"type": "result", "is_error": true, "result": "Not logged in · Please run /login"}),
        );
        assert!(matches!(&c[..], [Evenement::SeConnecter(m)] if m.len() == 1));
        let e = lis(
            &json!({"type": "result", "is_error": true, "result": "Failed to authenticate: OAuth session expired and could not be refreshed"}),
        );
        assert!(matches!(&e[..], [Evenement::SeConnecter(_)]));
    }
}

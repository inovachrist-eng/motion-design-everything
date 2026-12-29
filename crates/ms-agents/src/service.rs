//! A service that speaks as OpenAI does, on the net with a key or on this computer.
//! It only knows words: the loop here gives it hands, and a team.

use crate::ias::{Ia, Parle, Porte};
use crate::jauge::Jauge;
use crate::{cles, debut, Conso, Demarrage, Etat, Evenement, Genre, Ordre, Voix, EQUIPE};
use ms_core::{dis, langue::l};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::time::Duration;

/// Rounds of tools for one question: a model that turns in circles stops there.
const TOURS: usize = 24;
const CONFIER: &str = "confier";

fn agent() -> ureq::Agent {
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::NativeTls)
        .build();
    let c = ureq::Agent::config_builder()
        .tls_config(tls)
        .http_status_as_error(false)
        .timeout_connect(Some(Duration::from_secs(8)));
    c.build().into()
}
fn base(ia: &Ia) -> &'static str {
    if let Parle::Service { base } = ia.parle {
        base
    } else {
        ""
    }
}
/// Why it said no, in words that say what to do.
fn refus(ia: &Ia, code: u16, corps: &str) -> String {
    let v: Value = serde_json::from_str(corps).unwrap_or_default();
    let mots = v["error"]["message"]
        .as_str()
        .or(v["message"].as_str())
        .unwrap_or(corps);
    match code {
        401 | 403 => dis!(
            "{} refuse la clé. Vérifie-la dans Modèles.",
            "{} refuses the key. Check it in Models.",
            ia.nom
        ),
        402 => dis!("{} n'a plus de crédit.", "{} has no credit left.", ia.nom),
        429 => dis!(
            "{} demande d'attendre : trop de demandes, ou plus de crédit.",
            "{} asks you to wait: too many requests, or no credit left.",
            ia.nom
        ),
        _ => dis!(
            "{} répond {code} : {}",
            "{} answers {code}: {}",
            ia.nom,
            debut(mots.trim(), 220)
        ),
    }
}

/// The models it offers now. Also the way to know that a key works.
pub fn modeles(ia: &Ia, cle: Option<&str>) -> Result<Vec<String>, String> {
    let mut r = agent().get(format!("{}/models", base(ia)));
    if let Some(c) = cle {
        r = r.header("Authorization", format!("Bearer {c}"));
        if base(ia).contains("anthropic") {
            r = r
                .header("x-api-key", c)
                .header("anthropic-version", "2023-06-01");
        }
    }
    let mut r = r.call().map_err(|_| absent(ia))?;
    let corps = r.body_mut().read_to_string().map_err(|e| e.to_string())?;
    if !r.status().is_success() {
        return Err(refus(ia, r.status().as_u16(), &corps));
    }
    let v: Value = serde_json::from_str(&corps).map_err(|e| e.to_string())?;
    let mut m: Vec<String> = v["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| {
            m["id"]
                .as_str()
                .map(|s| s.trim_start_matches("models/").to_owned())
        })
        .collect();
    m.sort();
    Ok(m)
}
/// The size of the memory of a model, when its service says it: each one has its own word for it.
fn place(ia: &Ia, cle: Option<&str>, modele: &str) -> Option<u64> {
    let racine = base(ia).trim_end_matches("/v1");
    let adresses = match ia.porte() {
        // LM Studio, then Ollama: only there is the size really loaded.
        Porte::Ici => vec![
            format!("{racine}/api/v0/models"),
            format!("{racine}/api/ps"),
        ],
        _ => vec![format!("{}/models", base(ia))],
    };
    adresses.iter().find_map(|a| {
        // Never worth a wait: without it, only the share is missing.
        let mut r = agent()
            .get(a)
            .config()
            .timeout_global(Some(Duration::from_secs(3)))
            .build();
        if let Some(c) = cle {
            r = r.header("Authorization", format!("Bearer {c}"));
        }
        place_dite(
            &serde_json::from_str(&r.call().ok()?.body_mut().read_to_string().ok()?).ok()?,
            modele,
        )
    })
}
fn place_dite(v: &Value, modele: &str) -> Option<u64> {
    let l = v["data"].as_array().or(v["models"].as_array())?;
    let m = l
        .iter()
        .find(|m| ["id", "name", "model"].iter().any(|k| m[*k] == modele))?;
    [
        "loaded_context_length",
        "context_length",
        "context_window",
        "max_context_length",
        "max_model_len",
    ]
    .iter()
    .find_map(|k| m[*k].as_u64())
}
fn absent(ia: &Ia) -> String {
    match ia.porte() {
        Porte::Ici => dis!(
            "{} est fermé. Ouvre-le, puis réessaie.",
            "{} is closed. Open it, then try again.",
            ia.nom
        ),
        _ => dis!(
            "{} ne répond pas. Vérifie ta connexion à internet.",
            "{} does not answer. Check your internet connection.",
            ia.nom
        ),
    }
}

#[derive(Default)]
struct Appel {
    id: String,
    nom: String,
    avec: String,
}
/// An answer that arrives in pieces.
#[derive(Default)]
struct Reponse {
    texte: String,
    appels: Vec<Appel>,
    conso: Conso,
}
impl Reponse {
    fn ajoute(&mut self, v: &Value) -> Option<Evenement> {
        let u = &v["usage"];
        if let Some(e) = u["prompt_tokens"].as_u64() {
            let cache = u["prompt_tokens_details"]["cached_tokens"]
                .as_u64()
                .unwrap_or(0);
            self.conso = Conso {
                entree: e.saturating_sub(cache),
                sortie: u["completion_tokens"].as_u64().unwrap_or(0),
                cache,
                cout: u["cost"].as_f64(),
            };
        }
        let d = &v["choices"][0]["delta"];
        for a in d["tool_calls"].as_array().into_iter().flatten() {
            let i = a["index"].as_u64().unwrap_or(0).min(63) as usize;
            while self.appels.len() <= i {
                self.appels.push(Appel::default());
            }
            let c = &mut self.appels[i];
            if let Some(id) = a["id"].as_str().filter(|s| !s.is_empty()) {
                c.id = id.into();
            }
            c.nom
                .push_str(a["function"]["name"].as_str().unwrap_or_default());
            c.avec
                .push_str(a["function"]["arguments"].as_str().unwrap_or_default());
        }
        if let Some(p) = d["reasoning_content"]
            .as_str()
            .or(d["reasoning"].as_str())
            .filter(|p| !p.is_empty())
        {
            return Some(Evenement::Pensee(p.into()));
        }
        let t = d["content"].as_str().filter(|t| !t.is_empty())?;
        self.texte.push_str(t);
        Some(Evenement::Texte(t.into()))
    }
}

struct Fil<'a> {
    d: &'a Demarrage,
    dit: &'a Voix,
    stop: &'a AtomicBool,
    agent: ureq::Agent,
    cle: Option<String>,
    modele: String,
    pas: usize,
    total: Conso,
    /// Size of its memory, asked once.
    place: Option<Option<u64>>,
}
impl Fil<'_> {
    fn outils(&self, role: Option<&str>) -> Vec<Value> {
        let forme = |nom: &str, usage: &str, avec: Value| json!({"type": "function", "function": {"name": nom, "description": usage, "parameters": avec}});
        let voit =
            |nom: &str| role != Some("relecture") || self.d.outils.genre(nom) != Genre::Ecrire;
        let mut l: Vec<Value> = self
            .d
            .outils
            .liste()
            .into_iter()
            .filter(|(n, ..)| voit(n))
            .map(|(n, u, a)| forme(n, u, a))
            .collect();
        if role.is_none() {
            let roles: Vec<&str> = EQUIPE.iter().map(|e| e.0).collect();
            let quoi: Vec<String> = EQUIPE
                .iter()
                .map(|e| format!("{} : {}", e.0, e.1))
                .collect();
            l.push(forme(
                CONFIER,
                &format!("Confie une tâche précise à un spécialiste, qui rend son travail. {}", quoi.join(" ")),
                json!({"type": "object", "properties": {"role": {"type": "string", "enum": roles}, "tache": {"type": "string"}}, "required": ["role", "tache"]}),
            ));
        }
        l
    }
    fn demande(
        &mut self,
        messages: &[Value],
        outils: &[Value],
        par: Option<&str>,
    ) -> Result<Reponse, String> {
        let mut corps = json!({"model": self.modele, "messages": messages, "stream": true, "stream_options": {"include_usage": true}});
        if !outils.is_empty() {
            corps["tools"] = json!(outils);
        }
        let envoie = |corps: &Value| {
            let mut r = self
                .agent
                .post(format!("{}/chat/completions", base(self.d.ia)))
                .header("Content-Type", "application/json");
            if let Some(c) = &self.cle {
                r = r.header("Authorization", format!("Bearer {c}"));
            }
            r.send(corps.to_string()).map_err(|_| absent(self.d.ia))
        };
        let mut r = envoie(&corps)?;
        if matches!(r.status().as_u16(), 400 | 422) {
            // Some services do not know how to count while they speak.
            corps.as_object_mut().map(|c| c.remove("stream_options"));
            r = envoie(&corps)?;
        }
        if !r.status().is_success() {
            let mots = r.body_mut().read_to_string().unwrap_or_default();
            return Err(refus(self.d.ia, r.status().as_u16(), &mots));
        }
        let mut rep = Reponse::default();
        for l in BufReader::new(r.into_body().into_reader()).lines() {
            if self.stop.load(Ordering::Relaxed) {
                break;
            }
            let l = l.map_err(|e| {
                dis!(
                    "La réponse s'est coupée : {e}",
                    "The answer was cut off: {e}"
                )
            })?;
            let Some(v) = l
                .strip_prefix("data:")
                .and_then(|d| serde_json::from_str::<Value>(d.trim()).ok())
            else {
                continue;
            };
            // A sub-agent works out of sight: only its steps are shown.
            if let Some(e) = rep.ajoute(&v).filter(|_| par.is_none()) {
                self.dit.dis(e);
            }
        }
        rep.appels.retain(|a| !a.nom.is_empty());
        self.total.entree += rep.conso.entree;
        self.total.sortie += rep.conso.sortie;
        self.total.cache += rep.conso.cache;
        if let Some(c) = rep.conso.cout {
            *self.total.cout.get_or_insert(0.0) += c;
        }
        Ok(rep)
    }
    fn pese(&mut self, messages: &[Value], rep: &Reponse) {
        let pris = rep.conso.entree + rep.conso.cache + rep.conso.sortie;
        if pris == 0 {
            return;
        }
        let place = *self
            .place
            .get_or_insert_with(|| place(self.d.ia, self.cle.as_deref(), &self.modele));
        let mut j = Jauge::default();
        j.place = place;
        for m in messages {
            let mots = m["content"].as_str().unwrap_or_default();
            match m["role"].as_str() {
                Some("tool") => j.lit(mots),
                Some("user" | "assistant") => j.parle(mots),
                _ => {}
            }
        }
        j.parle(&rep.texte);
        self.dit.dis(Evenement::Memoire(j.mesure(pris)));
    }
    /// One question, up to its answer.
    fn tour(
        &mut self,
        messages: &mut Vec<Value>,
        role: Option<&str>,
        par: Option<&str>,
    ) -> Result<String, String> {
        let outils = self.outils(role);
        for _ in 0..TOURS {
            let rep = self.demande(messages, &outils, par)?;
            if par.is_none() {
                self.pese(messages, &rep);
            }
            if rep.appels.is_empty() || self.stop.load(Ordering::Relaxed) {
                messages.push(json!({"role": "assistant", "content": rep.texte}));
                return Ok(rep.texte);
            }
            let dits: Vec<Value> = rep.appels.iter().map(|a| json!({"id": a.id, "type": "function", "function": {"name": a.nom, "arguments": a.avec}})).collect();
            messages.push(json!({"role": "assistant", "content": rep.texte, "tool_calls": dits}));
            for a in &rep.appels {
                let fin = self.pas(a, par);
                messages.push(json!({"role": "tool", "tool_call_id": a.id, "content": fin}));
            }
        }
        Err(
            l("L'IA tournait en rond : elle a été arrêtée. Précise ta demande, puis recommence.", "The AI was going round in circles: it was stopped. Say more precisely what you want, then try again.")
                .into(),
        )
    }
    fn pas(&mut self, a: &Appel, par: Option<&str>) -> String {
        self.pas += 1;
        let id = format!("pas-{}", self.pas);
        let avec: Value = serde_json::from_str(&a.avec).unwrap_or_default();
        let confie = a.nom == CONFIER && par.is_none();
        let sujet = avec["tache"]
            .as_str()
            .map(|t| debut(t, 160))
            .or_else(|| avec["plan"].as_str().map(str::to_owned))
            .or_else(|| avec["plan"].as_u64().map(|n| format!("plan {n}")));
        let genre = if confie {
            Genre::Agent
        } else {
            self.d.outils.genre(&a.nom)
        };
        let nom = if confie {
            avec["role"].as_str().unwrap_or(CONFIER).to_owned()
        } else {
            a.nom.clone()
        };
        let pas = |nom, detail, etat| Evenement::Pas {
            id: id.clone(),
            nom,
            genre: Some(genre),
            etat,
            detail,
            par: par.map(str::to_owned),
        };
        self.dit.dis(pas(Some(nom), sujet, Etat::EnCours));
        let fin = if confie {
            let role = avec["role"].as_str().unwrap_or_default();
            match EQUIPE.iter().find(|e| e.0 == role) {
                Some((r, _, qui)) => {
                    let mut m = vec![
                        json!({"role": "system", "content": format!("{}\n\n{qui}", self.d.consigne)}),
                        json!({"role": "user", "content": avec["tache"]}),
                    ];
                    self.tour(&mut m, Some(r), Some(&id))
                }
                None => Err(format!("Il n'y a pas de rôle « {role} ».")),
            }
        } else {
            self.d.outils.appelle(&a.nom, &avec)
        };
        let (mots, etat) = match fin {
            Ok(m) => (m, Etat::Fait),
            Err(m) => (m, Etat::Rate),
        };
        self.dit.dis(pas(None, Some(debut(&mots, 1200)), etat));
        mots
    }
}

pub fn mene(
    d: &Demarrage,
    ordres: Receiver<Ordre>,
    dit: &Voix,
    stop: &AtomicBool,
) -> Result<(), String> {
    let cle = cles::lis(d.ia.nom);
    if d.ia.porte() == Porte::Cle && cle.is_none() {
        return Err(dis!(
            "Il manque la clé de {}. Ajoute-la dans Modèles.",
            "The key of {} is missing. Add it in Models.",
            d.ia.nom
        ));
    }
    let modele = match &d.modele {
        Some(m) => m.clone(),
        None => modeles(d.ia, cle.as_deref())?
            .into_iter()
            .next()
            .ok_or_else(|| {
                dis!(
                    "{} n'a aucun modèle. Ajoutes-en un, puis réessaie.",
                    "{} has no model. Add one, then try again.",
                    d.ia.nom
                )
            })?,
    };
    dit.dis(Evenement::Pret(Some(modele.clone())));
    let mut fil = Fil {
        d,
        dit,
        stop,
        agent: agent(),
        cle,
        modele,
        pas: 0,
        total: Conso::default(),
        place: None,
    };
    let mut messages = vec![json!({"role": "system", "content": d.consigne})];
    while let Ok(o) = ordres.recv() {
        let Ordre::Demande(q) = o else { continue };
        stop.store(false, Ordering::Relaxed);
        messages.push(json!({"role": "user", "content": q}));
        let fin = fil.tour(&mut messages, None, None);
        let c = std::mem::take(&mut fil.total);
        if c.entree + c.sortie > 0 {
            dit.dis(Evenement::Conso(c));
        }
        dit.dis(match fin {
            Ok(_) => Evenement::Fini,
            Err(e) => Evenement::Faute(e),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Lien, Outils};

    #[test]
    fn each_service_has_its_word_for_its_size() {
        let v = json!({"data": [{"id": "autre", "context_length": 1}, {"id": "m", "max_context_length": 32_768, "loaded_context_length": 4096}]});
        assert_eq!(place_dite(&v, "m"), Some(4096));
        assert_eq!(
            place_dite(
                &json!({"models": [{"name": "m", "context_length": 8192}]}),
                "m"
            ),
            Some(8192)
        );
        assert_eq!(place_dite(&json!({"data": [{"id": "m"}]}), "m"), None);
    }
    use std::io::{Read, Write};
    use std::sync::{Arc, Mutex};

    #[test]
    fn puts_the_pieces_of_a_call_together() {
        let mut r = Reponse::default();
        r.ajoute(&json!({"choices": [{"delta": {"tool_calls": [{"index": 0, "id": "c", "function": {"name": "lire", "arguments": "{\"pl"}}]}}]}));
        r.ajoute(&json!({"choices": [{"delta": {"tool_calls": [{"index": 0, "function": {"arguments": "an\":2}"}}]}}], "usage": {"prompt_tokens": 9, "completion_tokens": 3}}));
        assert_eq!(
            (r.appels[0].nom.as_str(), r.appels[0].avec.as_str()),
            ("lire", "{\"plan\":2}")
        );
        assert_eq!((r.conso.entree, r.conso.sortie), (9, 3));
    }

    struct Main(Mutex<Vec<String>>);
    impl Outils for Main {
        fn liste(&self) -> Vec<(&'static str, &'static str, Value)> {
            vec![
                ("ecrire", "écrit", json!({"type": "object"})),
                ("lire", "lit", json!({"type": "object"})),
            ]
        }
        fn genre(&self, nom: &str) -> Genre {
            if nom == "ecrire" {
                Genre::Ecrire
            } else {
                Genre::Lire
            }
        }
        fn appelle(&self, nom: &str, avec: &Value) -> Result<String, String> {
            self.0.lock().unwrap().push(format!("{nom} {avec}"));
            Ok("fait".into())
        }
    }

    /// A service that answers what it is told to, and keeps what it was asked.
    fn faux(reponses: Vec<Value>) -> (&'static str, Arc<Mutex<Vec<Value>>>) {
        let ecoute = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base: &'static str = format!("http://{}", ecoute.local_addr().unwrap()).leak();
        let vus = Arc::new(Mutex::new(Vec::new()));
        let garde = vus.clone();
        std::thread::spawn(move || {
            let mut reponses = reponses.into_iter();
            while !reponses.as_slice().is_empty() {
                let (mut s, _) = ecoute.accept().unwrap();
                let mut lu = BufReader::new(s.try_clone().unwrap());
                let (mut long, mut voulu) = (0, String::new());
                lu.read_line(&mut voulu).unwrap();
                // Asked for its size: only the second address knows it.
                let taille = voulu.starts_with("GET");
                loop {
                    let mut l = String::new();
                    lu.read_line(&mut l).unwrap();
                    if let Some(n) = l.to_lowercase().strip_prefix("content-length:") {
                        long = n.trim().parse().unwrap();
                    }
                    if l.trim().is_empty() {
                        break;
                    }
                }
                if taille {
                    let dit = if voulu.contains("/api/ps") {
                        json!({"models": [{"name": "m", "context_length": 8192}]})
                    } else {
                        json!({"error": "?"})
                    };
                    write!(s, "HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n{dit}").unwrap();
                    continue;
                }
                let r = reponses.next().unwrap();
                let mut corps = vec![0; long];
                lu.read_exact(&mut corps).unwrap();
                garde
                    .lock()
                    .unwrap()
                    .push(serde_json::from_slice(&corps).unwrap());
                let dit = json!({"choices": [{"delta": r}], "usage": {"prompt_tokens": 10, "completion_tokens": 1}});
                write!(
                    s,
                    "HTTP/1.1 200 OK\r\nConnection: close\r\n\r\ndata: {dit}\n\ndata: [DONE]\n\n"
                )
                .unwrap();
            }
        });
        (base, vus)
    }

    #[test]
    fn a_task_goes_to_a_specialist_who_uses_the_hands_he_is_given() {
        let appel = |nom: &str, avec: Value| json!({"tool_calls": [{"index": 0, "id": "c", "function": {"name": nom, "arguments": avec.to_string()}}]});
        let (base, vus) = faux(vec![
            appel("confier", json!({"role": "relecture", "tache": "relis"})),
            appel("lire", json!({"plan": 2})),
            json!({"content": "rien à dire"}),
            json!({"content": "C'est bon."}),
        ]);
        let ia: &'static Ia = Box::leak(Box::new(crate::ias::Ia::essai(base)));
        let main = Arc::new(Main(Mutex::new(vec![])));
        let lien = Lien::ouvre(Demarrage {
            ia,
            dossier: ".".into(),
            consigne: "c".into(),
            modele: Some("m".into()),
            mcp: None,
            outils: main.clone(),
            reveille: Arc::new(|| {}),
        });
        lien.ordonne(Ordre::Demande("vas-y".into()));
        let mut e = Vec::new();
        for _ in 0..500 {
            e.extend(std::iter::from_fn(|| lien.suivant()));
            if matches!(e.last(), Some(Evenement::Fini | Evenement::Faute(_))) {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(e.last(), Some(&Evenement::Fini), "{e:?}");
        // The memory of the one who asked, never the one of the specialist.
        let m = e.iter().filter_map(|e| match e {
            Evenement::Memoire(m) => Some((m.pris, m.place)),
            _ => None,
        });
        assert_eq!(m.collect::<Vec<_>>(), [(11, Some(8192)); 2]);
        assert_eq!(*main.0.lock().unwrap(), ["lire {\"plan\":2}"]);
        // The step of the specialist is under the task he was given, and his words stay with the one who asked.
        assert!(e.iter().any(|e| matches!(e, Evenement::Pas { nom: Some(n), par: Some(p), .. } if n == "lire" && p == "pas-1")));
        assert_eq!(
            e.iter()
                .filter(|e| matches!(e, Evenement::Texte(_)))
                .count(),
            1
        );
        assert!(e.contains(&Evenement::Conso(Conso {
            entree: 40,
            sortie: 4,
            cache: 0,
            cout: None
        })));
        // The one who reads again has nothing to write with.
        let relit = vus.lock().unwrap()[1]["tools"].to_string();
        assert!(relit.contains("lire") && !relit.contains("ecrire") && !relit.contains("confier"));
    }
}

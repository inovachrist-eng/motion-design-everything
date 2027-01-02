//! A service that speaks as OpenAI does, on the net with a key or on this computer.
//! It only knows words: the loop here gives it hands, and a team.

use crate::ias::{Ia, Parle, Porte};
use crate::jauge::Jauge;
use crate::reglages;
use crate::{
    cles, debut, Avis, Choix, Conso, Demande, Demarrage, Etat, Evenement, Genre, Image, Modele,
    Ordre, Rendu, Voix, EQUIPE,
};
use ms_core::{dis, langue::l};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::time::Duration;

/// Rounds of tools for one question: a model that turns in circles stops there.
const TOURS: usize = 24;
const CONFIER: &str = "confier";
/// Characters a conversation may hold before it is made lighter, when its AI does not say the size of its memory.
const TROP: usize = 120_000;
/// A result shorter than this is not worth taking out.
const BREF: usize = 400;
/// What one question may use before the person is asked whether it goes on: tokens, then dollars.
const CHER: (u64, f64) = (2_000_000, 2.0);
/// A picture weighs about this many characters in a memory.
const IMAGE: usize = 4_000;
/// Pictures looked at before the last ones leave these words in their place.
const REGARDEES: &str = "(Images déjà regardées, retirées pour alléger.)";
/// The last results stay whole: the AI is working on them.
const RECENTS: usize = 3;
/// Read-only tools whose older duplicate results can safely be elided once re-read.
const OUTILS_LECTURE: &[&str] = &[
    "project_read",
    "get_skill",
    "Read",
    "lire_fichier",
    "voir_film",
];
/// Minimum character count of an older duplicate read result before replacing it with a stub.
const DOUBLON_MIN: usize = 300;
/// Compact stub replacing older duplicate read-only tool results.
const RELU: &str =
    "[Contenu relu plus bas dans la conversation — version précédente retirée pour économiser des tokens]";

fn compte(s: &Value) -> usize {
    s.as_str().map_or(0, |s| s.chars().count())
}
fn poids(messages: &[Value]) -> usize {
    let un = |m: &Value| {
        let appels = m["tool_calls"].as_array().into_iter().flatten();
        let dits = appels.map(|a| compte(&a["function"]["arguments"]));
        let images = m["content"].as_array().map_or(0, |c| c.len() * IMAGE);
        compte(&m["content"]) + compte(&m["reasoning_content"]) + images + dits.sum::<usize>()
    };
    messages.iter().map(un).sum()
}
/// Words of the person, and not pictures a tool gave.
fn est_question(m: &Value) -> bool {
    m["role"] == "user" && m["content"].as_str().is_some_and(|c| c != REGARDEES)
}
/// The pictures of a tool, right after its words: a service takes them only from the one who asks.
fn montre(images: &[Image]) -> Value {
    let une = |i: &Image| json!({"type": "image_url", "image_url": {"url": format!("data:{};base64,{}", i.genre, i.donnees)}});
    let mots = json!({"type": "text", "text": "Voici les images. Regarde-les vraiment avant de continuer."});
    json!({"role": "user", "content": std::iter::once(mots).chain(images.iter().map(une)).collect::<Vec<_>>()})
}
/// Only the last pictures serve: the others are paid at each step for nothing. All of them, for an AI that does not see.
fn retire_images(messages: &mut [Value], garde: usize) -> bool {
    let la: Vec<usize> = (0..messages.len())
        .filter(|i| messages[*i]["role"] == "user" && messages[*i]["content"].is_array())
        .collect();
    let trop = la.len().saturating_sub(garde);
    for i in &la[..trop] {
        // What the person asked with a picture stays.
        let mots = messages[*i]["demande"].as_str().unwrap_or(REGARDEES);
        messages[*i] = json!({"role": "user", "content": mots});
    }
    trop > 0
}
/// Elide older duplicate results for identical read-only tool calls, keeping the newest copy intact.
/// Returns the total number of characters saved.
fn dedupe_repeated_reads(messages: &mut [Value]) -> usize {
    let mut appels: HashMap<String, (String, String)> = HashMap::new();
    let mut par_cle: HashMap<(String, String), Vec<usize>> = HashMap::new();
    for (idx, m) in messages.iter().enumerate() {
        if let Some(tcs) = m["tool_calls"].as_array() {
            for a in tcs {
                let Some(id) = a["id"].as_str().filter(|s| !s.is_empty()) else {
                    continue;
                };
                let nom = a["function"]["name"].as_str().unwrap_or_default();
                if !OUTILS_LECTURE.contains(&nom) {
                    appels.remove(id);
                    continue;
                }
                let raw_args = a["function"]["arguments"].as_str().unwrap_or_default();
                let canon = serde_json::from_str::<Value>(raw_args)
                    .map(|v| v.to_string())
                    .unwrap_or_else(|_| raw_args.trim().to_owned());
                appels.insert(id.to_owned(), (nom.to_owned(), canon));
            }
        } else if m["role"] == "tool" {
            let Some(id) = m["tool_call_id"].as_str().filter(|s| !s.is_empty()) else {
                continue;
            };
            if let Some(cle) = appels.get(id) {
                par_cle.entry(cle.clone()).or_default().push(idx);
            }
        }
    }
    let stub_len = RELU.chars().count();
    let mut economise = 0usize;
    for indices in par_cle.values() {
        if indices.len() < 2 {
            continue;
        }
        for &idx in &indices[..indices.len() - 1] {
            let avant = compte(&messages[idx]["content"]);
            if avant > DOUBLON_MIN {
                messages[idx]["content"] = json!(RELU);
                economise += avant.saturating_sub(stub_len);
            }
        }
    }
    economise
}

/// All is sent again at each step, so what was read long ago is paid each time, and fills a small memory.
/// Done in one go and by half: between two times the start does not change, and a service that keeps it asks less for it.
fn allege(messages: &mut Vec<Value>, max: usize) {
    if poids(messages) <= max {
        return;
    }
    dedupe_repeated_reads(messages);
    if poids(messages) <= max {
        return;
    }
    let vise = max / 2;
    let lus: Vec<usize> = (0..messages.len())
        .filter(|i| messages[*i]["role"] == "tool")
        .collect();
    let garde = lus.len().checked_sub(RECENTS).map_or(0, |n| lus[n]);
    for i in 1..garde {
        if poids(messages) <= vise {
            return;
        }
        let m = &mut messages[i];
        if m["role"] == "tool" && compte(&m["content"]) > BREF {
            let debut: String = m["content"]
                .as_str()
                .unwrap_or_default()
                .chars()
                .take(160)
                .collect();
            m["content"] = json!(format!(
                "{debut}… [Déjà lu, retiré pour alléger. Relis-le s'il sert encore.]"
            ));
        }
        for a in m["tool_calls"].as_array_mut().into_iter().flatten() {
            if compte(&a["function"]["arguments"]) <= BREF {
                continue;
            }
            let mut avec: Value =
                serde_json::from_str(a["function"]["arguments"].as_str().unwrap_or_default())
                    .unwrap_or_default();
            for v in avec
                .as_object_mut()
                .into_iter()
                .flat_map(|o| o.values_mut())
            {
                if compte(v) > BREF {
                    *v = json!("[déjà écrit, retiré pour alléger]");
                }
            }
            a["function"]["arguments"] = json!(avec.to_string());
        }
    }
    // Still too much: the oldest questions leave with their answers, never the one under way.
    while poids(messages) > max {
        let mut questions = (1..messages.len()).filter(|i| est_question(&messages[*i]));
        let (Some(a), Some(b)) = (questions.next(), questions.next()) else {
            return;
        };
        messages.drain(a..b);
    }
}

/// Without the words kept here for ourselves.
fn propres(messages: &[Value]) -> Value {
    let un = |m: &Value| {
        let mut m = m.clone();
        m.as_object_mut().map(|m| m.remove("demande"));
        m
    };
    messages.iter().map(un).collect()
}

/// The certificates of the system, as a browser: an antivirus or a school network that re-signs HTTPS must not cut
/// the AI off (Mozilla's roots alone refused them).
fn agent() -> ureq::Agent {
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::NativeTls)
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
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
    /// What it thought, when its service wants it back: DeepSeek refuses the next step without it.
    pensee: String,
    appels: Vec<Appel>,
    conso: Conso,
}
impl Reponse {
    fn ajoute(&mut self, v: &Value) -> Option<Evenement> {
        let u = &v["usage"];
        if let Some(e) = u["prompt_tokens"].as_u64() {
            let cache = u["prompt_tokens_details"]["cached_tokens"].as_u64();
            let cache = cache.or(u["prompt_cache_hit_tokens"].as_u64()).unwrap_or(0);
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
            if d["reasoning_content"].is_string() {
                self.pensee.push_str(p);
            }
            return Some(Evenement::Pensee(p.into()));
        }
        let t = d["content"].as_str().filter(|t| !t.is_empty())?;
        self.texte.push_str(t);
        Some(Evenement::Texte(t.into()))
    }
    fn message(&self) -> Value {
        let mut m = json!({"role": "assistant", "content": self.texte});
        if !self.pensee.is_empty() {
            m["reasoning_content"] = json!(self.pensee);
        }
        if !self.appels.is_empty() {
            let dits = self.appels.iter().map(|a| json!({"id": a.id, "type": "function", "function": {"name": a.nom, "arguments": a.avec}}));
            m["tool_calls"] = dits.collect();
        }
        m
    }
}

struct Fil<'a> {
    d: &'a Demarrage,
    dit: &'a Voix,
    stop: &'a AtomicBool,
    ordres: &'a Receiver<Ordre>,
    agent: ureq::Agent,
    cle: Option<String>,
    modele: String,
    pas: usize,
    total: Conso,
    /// Size of its memory, asked once.
    place: Option<Option<u64>>,
    /// Its model refused a picture: it is not sent another.
    aveugle: bool,
    /// Tools allowed for the whole conversation.
    ouverts: HashSet<String>,
    /// What this question may still use before the person is asked.
    permis: (u64, f64),
}
impl Fil<'_> {
    fn outils(&self, role: Option<&str>) -> Vec<Value> {
        let forme = |nom: &str, usage: &str, avec: Value| json!({"type": "function", "function": {"name": nom, "description": usage, "parameters": avec}});
        let voit = |nom: &str| {
            role != Some("relecture")
                || !matches!(self.d.outils.genre(nom), Genre::Ecrire | Genre::Lancer)
        };
        let mut l: Vec<Value> = self
            .d
            .outils
            .liste()
            .into_iter()
            .filter(|(n, ..)| voit(n))
            .map(|(n, u, a)| forme(n, &u, a))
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
        messages: &mut [Value],
        outils: &[Value],
        par: Option<&str>,
    ) -> Result<Reponse, String> {
        let mut corps = json!({"model": self.modele, "messages": propres(messages), "stream": true, "stream_options": {"include_usage": true}});
        if !outils.is_empty() {
            corps["tools"] = json!(outils);
        }
        if let Some(e) = &self.d.effort {
            corps["reasoning_effort"] = json!(e);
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
        let refuse = |r: &ureq::http::Response<ureq::Body>| {
            matches!(r.status().as_u16(), 400 | 404 | 415 | 422 | 500)
        };
        if refuse(&r) && retire_images(messages, 0) {
            corps["messages"] = propres(messages);
            r = envoie(&corps)?;
            // It was the pictures, and not something else.
            if r.status().is_success() {
                self.aveugle = true;
                self.dit.dis(Evenement::Note(l("Ce modèle ne voit pas les images : il travaille sans regarder. Choisis-en un qui voit pour qu’il juge le rendu.", "This model does not see pictures: it works without looking. Choose one that sees to have the render judged.").into()));
            }
        }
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
    /// Characters its memory leaves to the conversation, once its instructions, its tools and its answer have their place.
    fn libre(&self) -> usize {
        let place = self.place.flatten().unwrap_or(u64::MAX) as f64;
        ((place * crate::jauge::LETTRES * 0.55) as usize).clamp(4_000, TROP)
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
            retire_images(messages, 2);
            allege(messages, self.libre());
            if !self.continue_t_on() {
                return Err(l(
                    "Arrêté avant de dépenser plus.",
                    "Stopped before spending more.",
                )
                .into());
            }
            let mut rep = self.demande(messages, &outils, par)?;
            if par.is_none() {
                self.pese(messages, &rep);
            }
            if rep.appels.is_empty() || self.stop.load(Ordering::Relaxed) {
                if par.is_none() {
                    if let Some(verified) =
                        crate::verify::inspect_assistant_edit_plan(&rep.texte, None)
                    {
                        if !verified.ok {
                            self.dit.dis(Evenement::Note(format!(
                                "Vérification du plan d'édition IA : {} erreur(s), {} avertissement(s).",
                                verified.errors.len(),
                                verified.warnings.len()
                            )));
                        } else if !verified.warnings.is_empty() {
                            self.dit.dis(Evenement::Note(format!(
                                "Plan d'édition IA vérifié avec {} avertissement(s).",
                                verified.warnings.len()
                            )));
                        }
                    }
                }
                rep.appels.clear();
                messages.push(rep.message());
                return Ok(rep.texte);
            }
            messages.push(rep.message());
            let mut images = Vec::new();
            for a in &rep.appels {
                let rendu = self.pas(a, par);
                images.extend(rendu.images);
                let mut fin = rendu.mots;
                if self.aveugle && !images.is_empty() {
                    fin += "\n(Une image est prête, mais ton modèle ne voit pas les images. Dis-le à la personne.)";
                }
                // One result never fills a small memory by itself.
                let (tout, max) = (fin.chars().count(), self.libre() / 2);
                if tout > max {
                    fin = fin.chars().take(max).collect();
                    fin += &format!("\n[Coupé : il manque {} signes sur {tout}.]", tout - max);
                }
                messages.push(json!({"role": "tool", "tool_call_id": a.id, "content": fin}));
            }
            if !images.is_empty() && !self.aveugle {
                messages.push(montre(&images));
            }
        }
        Err(
            l("L'IA tournait en rond : elle a été arrêtée. Précise ta demande, puis recommence.", "The AI was going round in circles: it was stopped. Say more precisely what you want, then try again.")
                .into(),
        )
    }
    /// Waits for the person. The first answer is « no » when they stop everything.
    fn pose(&self, id: &str, quoi: String, choix: Vec<Choix>) -> Option<String> {
        let id = json!(id);
        self.dit.dis(Evenement::Permission {
            id: id.clone(),
            quoi,
            choix,
        });
        loop {
            match self.ordres.recv() {
                Ok(Ordre::Permet { id: a, choix }) if a == id => return choix,
                Ok(Ordre::Arrete) | Err(_) => return None,
                Ok(_) => {}
            }
        }
    }
    fn autorise(&mut self, id: &str, nom: &str, avec: &Value) -> Result<(), String> {
        let quoi = match self.d.outils.avis(nom, avec) {
            Avis::Oui => return Ok(()),
            Avis::Note(m) => {
                self.dit.dis(Evenement::Note(m));
                return Ok(());
            }
            Avis::Refus(m) => return Err(m),
            Avis::Ecarte(m) | Avis::Demande(m) => m,
        };
        if self.ouverts.contains(&quoi) {
            return Ok(());
        }
        let c = |id: &str, nom: &str, oui| Choix {
            id: id.into(),
            nom: nom.into(),
            oui,
        };
        let choix = vec![
            c("oui", l("Autoriser", "Allow"), true),
            c(
                "toujours",
                l(
                    "Autoriser pour cette discussion",
                    "Allow for this conversation",
                ),
                false,
            ),
            c("non", l("Refuser", "Deny"), false),
        ];
        match self.pose(id, quoi.clone(), choix).as_deref() {
            Some("oui") => Ok(()),
            Some("toujours") => {
                self.ouverts.insert(quoi);
                Ok(())
            }
            _ => Err(
                "La personne a refusé. Fais autrement, ou demande-lui ce qu'elle préfère.".into(),
            ),
        }
    }
    /// A question that costs much more than usual stops to ask.
    fn continue_t_on(&mut self) -> bool {
        let t = &self.total;
        let (jetons, prix) = (t.entree + t.sortie + t.cache, t.cout.unwrap_or(0.0));
        if jetons < self.permis.0 && prix < self.permis.1 {
            return true;
        }
        let dit = if prix > 0.0 {
            format!(" ({prix:.2} $)")
        } else {
            String::new()
        };
        let quoi = dis!(
            "Continuer ? Cette demande a déjà pris {} millions de jetons{dit}.",
            "Go on? This request has already used {} million tokens{dit}.",
            format!("{:.1}", jetons as f64 / 1e6)
        );
        let c = |id: &str, nom: &str, oui| Choix {
            id: id.into(),
            nom: nom.into(),
            oui,
        };
        let choix = vec![
            c("oui", l("Continuer", "Go on"), true),
            c("non", l("Arrêter là", "Stop here"), false),
        ];
        let oui = self.pose("depense", quoi, choix).as_deref() == Some("oui");
        self.permis = (jetons + CHER.0, prix + CHER.1);
        oui
    }
    fn pas(&mut self, a: &Appel, par: Option<&str>) -> Rendu {
        self.pas += 1;
        let id = format!("pas-{}", self.pas);
        let avec: Value = serde_json::from_str(&a.avec).unwrap_or_default();
        let confie = a.nom == CONFIER && par.is_none();
        let sujet = avec["tache"]
            .as_str()
            .map(|t| debut(t, 160))
            .or_else(|| {
                let mut dit = ["plan", "outil", "nom", "serveur"].iter();
                dit.find_map(|c| avec[*c].as_str().map(str::to_owned))
            })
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
        // The task of a specialist is already its subject.
        let regle = if confie { None } else { reglages(&avec) };
        let pas = |nom, detail, etat| Evenement::Pas {
            id: id.clone(),
            nom,
            genre: Some(genre),
            etat,
            detail,
            avec: regle.clone(),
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
                    self.tour(&mut m, Some(r), Some(&id)).map(Rendu::from)
                }
                None => Err(format!("Il n'y a pas de rôle « {role} ».")),
            }
        } else {
            self.autorise(&id, &a.nom, &avec)
                .and_then(|()| self.d.outils.appelle(&a.nom, &avec))
        };
        let (rendu, etat) = match fin {
            Ok(r) => (r, Etat::Fait),
            Err(m) => (m.into(), Etat::Rate),
        };
        self.dit
            .dis(pas(None, Some(debut(&rendu.mots, 1200)), etat));
        rendu
    }
}

fn demande(q: Demande) -> Value {
    let images: Vec<Image> = q.images.iter().filter_map(|f| Image::lis(f)).collect();
    if images.is_empty() {
        return json!({"role": "user", "content": q.mots});
    }
    let mut m = montre(&images);
    m["content"][0]["text"] = json!(q.mots);
    m["demande"] = json!(q.mots);
    m
}

pub fn mene(
    d: &Demarrage,
    ordres: Receiver<Ordre>,
    dit: &Voix,
    stop: &AtomicBool,
) -> Result<(), String> {
    let cle = cles::lis(d.ia.nom);
    if d.ia.porte() == Porte::Cle && cle.is_none() && !d.ia.perso {
        return Err(dis!(
            "Il manque la clé de {}. Ajoute-la dans Modèles.",
            "The key of {} is missing. Add it in Models.",
            d.ia.nom
        ));
    }
    let modele = match &d.modele {
        Some(m) => m.clone(),
        // Its list has models that do not talk: with several, only the person can say which.
        None => match modeles(d.ia, cle.as_deref())?.as_slice() {
            [] => {
                return Err(dis!(
                    "{} n'a aucun modèle. Ajoutes-en un, puis réessaie.",
                    "{} has no model. Add one, then try again.",
                    d.ia.nom
                ))
            }
            [seul] => seul.clone(),
            _ => {
                return Err(dis!(
                    "{} a plusieurs modèles. Choisis le tien dans Modèles.",
                    "{} has several models. Choose yours in Models.",
                    d.ia.nom
                ))
            }
        },
    };
    let nom = |e: &&str| Modele {
        id: (*e).into(),
        nom: (*e).into(),
    };
    dit.dis(Evenement::Efforts {
        liste: d.ia.efforts().iter().map(nom).collect(),
        actuel: d.effort.clone(),
    });
    dit.dis(Evenement::Pret(Some(modele.clone())));
    let mut fil = Fil {
        d,
        dit,
        stop,
        ordres: &ordres,
        agent: agent(),
        cle,
        modele,
        pas: 0,
        total: Conso::default(),
        place: None,
        aveugle: false,
        ouverts: HashSet::new(),
        permis: CHER,
    };
    let mut messages = vec![json!({"role": "system", "content": d.consigne})];
    // Taken up again: it reads what was said, and its long memory starts from there.
    for (q, r) in &d.passe {
        messages.push(json!({"role": "user", "content": q}));
        messages.push(json!({"role": "assistant", "content": r}));
    }
    while let Ok(o) = ordres.recv() {
        let Ordre::Demande(q) = o else { continue };
        stop.store(false, Ordering::Relaxed);
        fil.permis = CHER;
        messages.push(demande(d.complete(q)));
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
    fn dedupe_repeated_reads_elides_older_duplicates_and_keeps_newest() {
        let big_v1 = "a".repeat(1_200);
        let big_v2 = "b".repeat(1_500);
        let big_v3 = "c".repeat(1_100);
        let short_dup = "s".repeat(250);
        let mut messages = vec![
            json!({"role": "system", "content": "consigne"}),
            // 1st read of film.mdsl (key order reversed) -> should be elided
            json!({"role": "assistant", "content": "", "tool_calls": [{"id": "c1", "function": {"name": "project_read", "arguments": "{\"path\":\"film.mdsl\",\"offset\":0}"}}]}),
            json!({"role": "tool", "tool_call_id": "c1", "content": big_v1}),
            // Non-read tool repeated -> must NOT be elided
            json!({"role": "assistant", "content": "", "tool_calls": [{"id": "w1", "function": {"name": "ecrire_plan", "arguments": "{\"plan\":1}"}}]}),
            json!({"role": "tool", "tool_call_id": "w1", "content": "w".repeat(600)}),
            // Short read-only duplicate (<= 300 chars) -> must NOT be elided
            json!({"role": "assistant", "content": "", "tool_calls": [{"id": "s1", "function": {"name": "get_skill", "arguments": "{\"name\":\"mde\"}"}}]}),
            json!({"role": "tool", "tool_call_id": "s1", "content": short_dup}),
            // 2nd read of film.mdsl (different whitespace/key order) -> should be elided
            json!({"role": "assistant", "content": "", "tool_calls": [{"id": "c2", "function": {"name": "project_read", "arguments": "{ \"offset\": 0, \"path\": \"film.mdsl\" }"}}]}),
            json!({"role": "tool", "tool_call_id": "c2", "content": big_v2}),
            // Different args for project_read -> must NOT be elided
            json!({"role": "assistant", "content": "", "tool_calls": [{"id": "d1", "function": {"name": "project_read", "arguments": "{\"path\":\"other.mdsl\"}"}}]}),
            json!({"role": "tool", "tool_call_id": "d1", "content": "d".repeat(800)}),
            // 2nd short read-only duplicate -> newest kept, older still <= 300 so untouched
            json!({"role": "assistant", "content": "", "tool_calls": [{"id": "s2", "function": {"name": "get_skill", "arguments": "{\"name\":\"mde\"}"}}]}),
            json!({"role": "tool", "tool_call_id": "s2", "content": "t".repeat(500)}),
            // 2nd non-read tool -> neither elided
            json!({"role": "assistant", "content": "", "tool_calls": [{"id": "w2", "function": {"name": "ecrire_plan", "arguments": "{\"plan\":1}"}}]}),
            json!({"role": "tool", "tool_call_id": "w2", "content": "x".repeat(600)}),
            // 3rd (newest) read of film.mdsl -> MUST stay intact
            json!({"role": "assistant", "content": "", "tool_calls": [{"id": "c3", "function": {"name": "project_read", "arguments": "{\"path\":\"film.mdsl\",\"offset\":0}"}}]}),
            json!({"role": "tool", "tool_call_id": "c3", "content": big_v3}),
        ];
        let stub_len = RELU.chars().count();
        let expected_saved = (1_200 - stub_len) + (1_500 - stub_len);
        let saved = dedupe_repeated_reads(&mut messages);
        assert_eq!(saved, expected_saved);
        assert_eq!(messages[2]["content"], RELU);
        assert_eq!(messages[8]["content"], RELU);
        assert_eq!(messages[16]["content"], big_v3);
        assert_eq!(messages[4]["content"].as_str().unwrap().len(), 600);
        assert_eq!(messages[6]["content"], short_dup);
        assert_eq!(messages[10]["content"].as_str().unwrap().len(), 800);
        assert_eq!(messages[12]["content"].as_str().unwrap().len(), 500);
        assert_eq!(messages[14]["content"].as_str().unwrap().len(), 600);
        // Idempotent: running again saves 0 chars.
        assert_eq!(dedupe_repeated_reads(&mut messages), 0);
    }

    #[test]
    fn allege_deduplicates_reads_before_hard_truncation() {
        let big = "r".repeat(2_000);
        let mut m = vec![
            json!({"role": "system", "content": "consigne"}),
            json!({"role": "user", "content": "question"}),
            json!({"role": "assistant", "content": "", "tool_calls": [{"id": "a", "function": {"name": "lire_fichier", "arguments": "{\"path\":\"a.mdsl\"}"}}]}),
            json!({"role": "tool", "tool_call_id": "a", "content": "u".repeat(900)}),
            json!({"role": "assistant", "content": "", "tool_calls": [{"id": "b", "function": {"name": "voir_film", "arguments": "{}"}}]}),
            json!({"role": "tool", "tool_call_id": "b", "content": big}),
            json!({"role": "assistant", "content": "", "tool_calls": [{"id": "c", "function": {"name": "voir_film", "arguments": "{}"}}]}),
            json!({"role": "tool", "tool_call_id": "c", "content": "newest_film"}),
        ];
        let before = poids(&m);
        // Limit just below current weight: dedupe alone drops it below max,
        // so the unrelated tool result ("u".repeat(900)) is NOT truncated!
        allege(&mut m, before - 10);
        assert_eq!(m[5]["content"], RELU);
        assert_eq!(m[7]["content"], "newest_film");
        assert_eq!(m[3]["content"].as_str().unwrap().len(), 900);
    }

    #[test]
    fn a_long_conversation_is_made_lighter_and_keeps_what_serves() {
        let tour = |n: usize| {
            let code = json!({"plan": n, "code": "c".repeat(900)}).to_string();
            vec![
                json!({"role": "user", "content": format!("question {n}")}),
                json!({"role": "assistant", "content": "", "tool_calls": [{"id": "x", "function": {"name": "ecrire_plan", "arguments": code}}]}),
                json!({"role": "tool", "tool_call_id": "x", "content": format!("{n}{}", "l".repeat(1000))}),
                json!({"role": "assistant", "content": format!("fait {n}")}),
            ]
        };
        let neuf = || -> Vec<Value> {
            let tete = json!({"role": "system", "content": "consigne"});
            std::iter::once(tete).chain((0..8).flat_map(tour)).collect()
        };
        let mut m = neuf();
        allege(&mut m, 1_000_000);
        assert_eq!(m, neuf(), "nothing moves while there is room");
        let avant = poids(&m);
        allege(&mut m, avant - 1);
        assert!(poids(&m) <= avant / 2 + 1000 && m.len() == neuf().len());
        assert_eq!(
            m[m.len() - 4..],
            neuf()[m.len() - 4..],
            "the last step is whole"
        );
        let vieux: Value = serde_json::from_str(
            m[2]["tool_calls"][0]["function"]["arguments"]
                .as_str()
                .unwrap(),
        )
        .unwrap();
        assert!(vieux["plan"] == 0 && vieux["code"].as_str().unwrap().starts_with("[déjà"));
        // A very small memory: the oldest questions leave, with their calls and results together.
        allege(&mut m, 2_500);
        assert_eq!(m[0]["content"], "consigne");
        assert!(m[1]["role"] == "user" && m.last() == neuf().last());
        assert_eq!(
            m.iter().filter(|m| m["role"] == "tool").count(),
            m.iter().filter(|m| m["tool_calls"].is_array()).count()
        );
    }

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
        fn liste(&self) -> Vec<(&'static str, String, Value)> {
            vec![
                ("ecrire", "écrit".into(), json!({"type": "object"})),
                ("lire", "lit".into(), json!({"type": "object"})),
            ]
        }
        fn genre(&self, nom: &str) -> Genre {
            if nom == "ecrire" {
                Genre::Ecrire
            } else {
                Genre::Lire
            }
        }
        fn appelle(&self, nom: &str, avec: &Value) -> Result<Rendu, String> {
            self.0.lock().unwrap().push(format!("{nom} {avec}"));
            Ok(String::from("fait").into())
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
            effort: None,
            session: None,
            passe: vec![],
            mcp: vec![],
            outils: main.clone(),
            reveille: Arc::new(|| {}),
        });
        lien.ordonne(Ordre::Demande(String::from("vas-y").into()));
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

    /// Asks one question, answers « yes » to what is asked, and gives back all that was said.
    fn parle(
        base: &'static str,
        outils: Arc<dyn Outils>,
        passe: Vec<(String, String)>,
    ) -> Vec<Evenement> {
        let ia: &'static Ia = Box::leak(Box::new(crate::ias::Ia::essai(base)));
        let lien = Lien::ouvre(Demarrage {
            ia,
            dossier: ".".into(),
            consigne: "c".into(),
            modele: Some("m".into()),
            effort: Some("low".into()),
            session: None,
            passe,
            mcp: vec![],
            outils,
            reveille: Arc::new(|| {}),
        });
        lien.ordonne(Ordre::Demande(String::from("vas-y").into()));
        let mut e = Vec::new();
        for _ in 0..500 {
            while let Some(un) = lien.suivant() {
                if let Evenement::Permission { id, choix, .. } = &un {
                    lien.ordonne(Ordre::Permet {
                        id: id.clone(),
                        choix: Some(choix[0].id.clone()),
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
    fn appel(nom: &str) -> Value {
        json!({"tool_calls": [{"index": 0, "id": "c", "function": {"name": nom, "arguments": "{}"}}]})
    }

    #[test]
    fn a_service_that_thinks_gets_its_thought_back_and_remembers_the_past() {
        let mut pense = appel("lire");
        pense["reasoning_content"] = json!("je lis");
        let (base, vus) = faux(vec![pense, json!({"content": "voilà"})]);
        let passe = vec![("avant".to_owned(), "réponse".to_owned())];
        let e = parle(base, Arc::new(Main(Mutex::new(vec![]))), passe);
        assert_eq!(e.last(), Some(&Evenement::Fini), "{e:?}");
        let vus = vus.lock().unwrap();
        let m = &vus[1]["messages"];
        assert_eq!(m[1]["content"], "avant");
        assert_eq!(
            m[4]["reasoning_content"], "je lis",
            "DeepSeek refuses without it"
        );
        assert_eq!(vus[0]["reasoning_effort"], "low");
    }

    /// Gives a picture, and wants to be allowed first.
    struct Oeil;
    impl Outils for Oeil {
        fn liste(&self) -> Vec<(&'static str, String, Value)> {
            vec![("regarde", "r".into(), json!({"type": "object"}))]
        }
        fn genre(&self, _: &str) -> Genre {
            Genre::Lire
        }
        fn appelle(&self, _: &str, _: &Value) -> Result<Rendu, String> {
            let i = Image {
                genre: "image/png".into(),
                donnees: "AAAA".into(),
            };
            Ok(Rendu {
                mots: "vu".into(),
                images: vec![i],
            })
        }
        fn avis(&self, _: &str, _: &Value) -> Avis {
            Avis::Demande("regarder".into())
        }
    }

    #[test]
    fn a_picture_reaches_the_ai_and_the_old_ones_leave() {
        let (base, vus) = faux(vec![
            appel("regarde"),
            appel("regarde"),
            appel("regarde"),
            json!({"content": "bien"}),
        ]);
        let e = parle(base, Arc::new(Oeil), vec![]);
        assert_eq!(e.last(), Some(&Evenement::Fini), "{e:?}");
        assert_eq!(
            e.iter()
                .filter(|e| matches!(e, Evenement::Permission { .. }))
                .count(),
            3
        );
        let vus = vus.lock().unwrap();
        let image = |m: &Value| m["content"][1]["image_url"]["url"] == "data:image/png;base64,AAAA";
        let combien = |i: usize| {
            vus[i]["messages"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|m| image(m))
                .count()
        };
        assert_eq!([combien(0), combien(1), combien(3)], [0, 1, 2]);
    }
}

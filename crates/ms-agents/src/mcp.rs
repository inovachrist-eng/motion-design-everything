//! A server of tools, started by its command and spoken to line by line: https://modelcontextprotocol.io.
//! For the AIs that have no program of their own. The others start their servers themselves.

use crate::ias::programme;
use crate::programme::{Entree, Programme};
use crate::{Image, Ordre, Rendu};
use ms_core::{dis, langue::l};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::mpsc::{channel, Sender};
use std::time::{Duration, Instant};

/// How a server starts. The values of `env` can be secrets: they are never written nor shown.
#[derive(Clone, PartialEq)]
pub struct Greffe {
    pub nom: String,
    pub commande: String,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
}
impl Greffe {
    /// As a program that speaks ACP receives it. It wants the whole path of the command.
    pub(crate) fn acp(&self) -> Value {
        let env: Vec<Value> = self
            .env
            .iter()
            .map(|(n, v)| json!({"name": n, "value": v}))
            .collect();
        let commande = programme(&self.commande)
            .map_or_else(|| self.commande.clone(), |p| p.display().to_string());
        json!({"name": self.nom, "command": commande, "args": self.args, "env": env})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Outil {
    pub nom: String,
    pub usage: String,
    pub forme: Value,
}
pub struct Serveur {
    p: Programme,
    suivante: u64,
    pub outils: Vec<Outil>,
    /// Held: letting it go would say that the conversation is over.
    _ordres: Sender<Ordre>,
}

impl Serveur {
    /// Starts it and reads its tools.
    pub fn ouvre(g: &Greffe, dossier: &Path) -> Result<Self, String> {
        let chemin = programme(&g.commande).ok_or_else(|| {
            dis!(
                "« {} » n’est pas installé sur ce PC.",
                "“{}” is not installed on this PC.",
                g.commande
            )
        })?;
        let (ordres, a_faire) = channel();
        let mut s = Self {
            p: Programme::lance(&chemin, &g.args, dossier, &g.env, a_faire)?,
            suivante: 0,
            outils: Vec::new(),
            _ordres: ordres,
        };
        // The first time, a server can be fetched by its command before it answers.
        s.demande(
            "initialize",
            json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "motion-studio", "version": env!("CARGO_PKG_VERSION")}}),
            90,
        )?;
        s.p.envoie(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))?;
        let mut page = json!({});
        for _ in 0..20 {
            let r = s.demande("tools/list", page, 30)?;
            let un = |o: &Value| {
                Some(Outil {
                    nom: o["name"].as_str()?.into(),
                    usage: o["description"].as_str().unwrap_or_default().into(),
                    forme: o["inputSchema"].clone(),
                })
            };
            s.outils
                .extend(r["tools"].as_array().into_iter().flatten().filter_map(un));
            let Some(c) = r["nextCursor"].as_str() else {
                break;
            };
            page = json!({"cursor": c});
        }
        Ok(s)
    }

    fn demande(&mut self, methode: &str, params: Value, secondes: u64) -> Result<Value, String> {
        self.suivante += 1;
        let id = self.suivante;
        self.p
            .envoie(&json!({"jsonrpc": "2.0", "id": id, "method": methode, "params": params}))?;
        let fin = Instant::now() + Duration::from_secs(secondes);
        while Instant::now() < fin {
            let v = match self.p.recu.recv_timeout(Duration::from_millis(200)) {
                Ok(Entree::Ligne(v)) => v,
                Ok(Entree::Mort | Entree::Quitte) => return Err(self.p.derniers_mots()),
                _ => continue,
            };
            if let Some(m) = v["method"].as_str() {
                // It asks something back: only « are you there » has an answer here.
                if !v["id"].is_null() {
                    let r = if m == "ping" {
                        json!({"jsonrpc": "2.0", "id": v["id"], "result": {}})
                    } else {
                        json!({"jsonrpc": "2.0", "id": v["id"], "error": {"code": -32601, "message": "Method not found"}})
                    };
                    self.p.envoie(&r)?;
                }
                continue;
            }
            if v["id"] == id {
                return match v["error"]["message"].as_str() {
                    Some(m) => Err(m.into()),
                    None => Ok(v["result"].clone()),
                };
            }
        }
        Err(l("Ce serveur ne répond pas.", "This server does not answer.").into())
    }

    pub fn appelle(&mut self, outil: &str, avec: &Value) -> Result<Rendu, String> {
        let avec = if avec.is_object() {
            avec.clone()
        } else {
            json!({})
        };
        let r = self.demande("tools/call", json!({"name": outil, "arguments": avec}), 600)?;
        let contenu = || r["content"].as_array().into_iter().flatten();
        let mots: Vec<&str> = contenu().filter_map(|c| c["text"].as_str()).collect();
        let mots = mots.join("\n");
        if r["isError"] == true {
            return Err(mots);
        }
        let images = contenu().filter(|c| c["type"] == "image").filter_map(|c| {
            Some(Image {
                genre: c["mimeType"].as_str()?.into(),
                donnees: c["data"].as_str()?.into(),
            })
        });
        Ok(Rendu {
            mots,
            images: images.collect(),
        })
    }
}

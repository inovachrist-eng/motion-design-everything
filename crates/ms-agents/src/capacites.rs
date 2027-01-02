//! What the person adds to their AI: skills, MCP servers, plugins, and what Motion Studio does by itself.
//!
//! Everything added is copied under the data folder, and only read there. A plugin brings skills and servers; its
//! hooks and its commands are left aside, and nothing it holds runs before the person switches its server on.

use crate::{cles, Greffe};
use ms_core::{dis, langue::l};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub enum De {
    MotionStudio,
    Toi,
    Plugin(String),
}
#[derive(Clone, Debug)]
pub struct Skill {
    pub id: String,
    pub nom: String,
    pub dit: String,
    pub dossier: PathBuf,
    pub de: De,
    pub active: bool,
}
#[derive(Clone, Debug)]
pub struct Mcp {
    pub nom: String,
    commande: String,
    args: Vec<String>,
    /// `None`: the value is in the credential store.
    env: Vec<(String, Option<String>)>,
    pub de: De,
    pub active: bool,
}
impl Mcp {
    /// What it starts, for a person. No value of `env`.
    pub fn ligne(&self) -> String {
        std::iter::once(&self.commande)
            .chain(&self.args)
            .cloned()
            .collect::<Vec<_>>()
            .join(" ")
    }
    pub fn greffe(&self) -> Greffe {
        let env = self.env.iter().filter_map(|(n, v)| {
            let v = v.clone().or_else(|| cles::lis(&coffre(&self.nom, n)))?;
            Some((n.clone(), v))
        });
        Greffe {
            nom: self.nom.clone(),
            commande: self.commande.clone(),
            args: self.args.clone(),
            env: env.collect(),
        }
    }
}
#[derive(Clone, Debug)]
pub struct Plugin {
    pub id: String,
    pub nom: String,
    pub dit: String,
    pub skills: usize,
    pub serveurs: usize,
    /// It has hooks or commands, that are not used here.
    pub reste: bool,
    pub active: bool,
}
/// What Motion Studio does without being asked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Auto {
    /// Checks the film after each change of the AI, and gives it back what is wrong.
    pub controle: bool,
    /// Hands a video that failed to the AI.
    pub repare: bool,
    /// Shows the AI real pictures of its film, then of the finished video, and asks it to judge them.
    pub relit: bool,
}
pub struct Capacites {
    donnees: PathBuf,
    moteur: PathBuf,
    /// Only what the person changed: the rest keeps its usual state.
    allume: BTreeMap<String, bool>,
    ajoutes: Vec<Mcp>,
    catalogue_url: Option<String>,
    pub skills: Vec<Skill>,
    pub serveurs: Vec<Mcp>,
    pub plugins: Vec<Plugin>,
    pub auto: Auto,
    /// The servers in use, their keys read from the store once: the window asks at each picture.
    pub greffes: Vec<Greffe>,
}

fn coffre(serveur: &str, variable: &str) -> String {
    format!("mcp/{serveur}/{variable}")
}
/// A name that is also a folder, on every system.
fn sage(nom: &str) -> String {
    let s: String = nom
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    s.trim_matches('-').to_lowercase()
}
fn sous_dossiers(d: &Path) -> Vec<PathBuf> {
    let mut l: Vec<PathBuf> = std::fs::read_dir(d)
        .into_iter()
        .flatten()
        .filter_map(|e| Some(e.ok()?.path()))
        .filter(|p| p.is_dir())
        .collect();
    l.sort();
    l
}
fn json_de(f: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(f).ok()?).ok()
}

/// The name and the use written at the top of a SKILL.md.
fn entete(texte: &str) -> Option<(String, String)> {
    let texte = texte.trim_start_matches('\u{feff}').replace('\r', "");
    let tete = texte
        .strip_prefix("---\n")?
        .split("\n---")
        .next()?
        .to_owned();
    let champ = |cle: &str| {
        let mut lignes = tete.lines().skip_while(|l| !l.starts_with(cle));
        let ici = lignes.next()?[cle.len()..].trim().to_owned();
        // Written on the lines below, when the first one only says so.
        let suite = lignes
            .take_while(|l| l.starts_with(' '))
            .map(str::trim)
            .collect::<Vec<_>>()
            .join(" ");
        let v = match ici.chars().next() {
            None | Some('>' | '|') => suite,
            _ if suite.is_empty() => ici,
            _ => format!("{ici} {suite}"),
        };
        Some(v.trim_matches(['"', '\'']).to_owned())
    };
    Some((champ("name:")?, champ("description:").unwrap_or_default()))
}

/// Copies a folder, without what belongs to git nor what leads outside.
fn copie(de: &Path, vers: &Path, reste: &mut (u32, u64)) -> Result<(), String> {
    let faute = |e: std::io::Error| e.to_string();
    std::fs::create_dir_all(vers).map_err(faute)?;
    for e in std::fs::read_dir(de).map_err(faute)? {
        let e = e.map_err(faute)?;
        let (genre, nom) = (e.file_type().map_err(faute)?, e.file_name());
        if genre.is_symlink() || nom == ".git" {
            continue;
        }
        if genre.is_dir() {
            copie(&e.path(), &vers.join(nom), reste)?;
            continue;
        }
        let taille = e.metadata().map_err(faute)?.len();
        let (Some(f), Some(t)) = (reste.0.checked_sub(1), reste.1.checked_sub(taille)) else {
            return Err(l(
                "Ce dossier est trop gros : 100 Mo et 5 000 fichiers au plus.",
                "This folder is too big: 100 MB and 5,000 files at most.",
            )
            .into());
        };
        *reste = (f, t);
        std::fs::copy(e.path(), vers.join(nom)).map_err(faute)?;
    }
    Ok(())
}

/// The servers written in a text, as every AI program writes them.
fn serveurs_de(v: &Value) -> Vec<(&String, &Map<String, Value>)> {
    let carte = v["mcpServers"]
        .as_object()
        .or(v["servers"].as_object())
        .or(v.as_object());
    carte
        .into_iter()
        .flatten()
        .filter_map(|(n, s)| Some((n, s.as_object()?)))
        .collect()
}
fn mots(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|a| a.as_str().map(str::to_owned))
        .collect()
}
/// A key given among the words of a command would be written in a file.
fn secret(args: &[String]) -> bool {
    args.iter().any(|a| {
        let a = a.to_lowercase();
        a.starts_with('-')
            && ["key", "token", "secret", "password"]
                .iter()
                .any(|m| a.contains(m))
    })
}

impl Capacites {
    pub fn lis(donnees: &Path, moteur: &Path) -> Self {
        let v = json_de(&donnees.join("capacites.json")).unwrap_or_default();
        let oui = |cle: &str, usuel: bool| v["auto"][cle].as_bool().unwrap_or(usuel);
        let ajoutes = v["serveurs"].as_array().into_iter().flatten();
        let mut c = Self {
            donnees: donnees.into(),
            moteur: moteur.into(),
            allume: v["allume"]
                .as_object()
                .into_iter()
                .flatten()
                .filter_map(|(n, b)| Some((n.clone(), b.as_bool()?)))
                .collect(),
            ajoutes: ajoutes
                .filter_map(|s| {
                    Some(Mcp {
                        nom: s["nom"].as_str()?.into(),
                        commande: s["commande"].as_str()?.into(),
                        args: mots(s.get("args")),
                        env: mots(s.get("env")).into_iter().map(|n| (n, None)).collect(),
                        de: De::Toi,
                        active: true,
                    })
                })
                .collect(),
            catalogue_url: v["catalogue_url"]
                .as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned),
            skills: vec![],
            serveurs: vec![],
            plugins: vec![],
            auto: Auto {
                controle: oui("controle", true),
                repare: oui("repare", false),
                relit: oui("regarde", true),
            },
            greffes: vec![],
        };
        c.relis();
        c
    }
    pub fn garde(&self) -> Result<(), String> {
        let serveurs: Vec<Value> = self
            .ajoutes
            .iter()
            .map(|s| {
                let env: Vec<&String> = s.env.iter().map(|e| &e.0).collect();
                json!({"nom": s.nom, "commande": s.commande, "args": s.args, "env": env})
            })
            .collect();
        let a = self.auto;
        let v = json!({"allume": self.allume, "serveurs": serveurs,
            "catalogue_url": self.catalogue_url,
            "auto": {"controle": a.controle, "repare": a.repare, "regarde": a.relit}});
        std::fs::create_dir_all(&self.donnees)
            .and_then(|()| std::fs::write(self.donnees.join("capacites.json"), v.to_string()))
            .map_err(|e| e.to_string())
    }
    pub fn donnees(&self) -> &Path {
        &self.donnees
    }
    pub fn plugins_dir(&self) -> PathBuf {
        self.donnees.join("plugins")
    }
    pub fn catalogue_url(&self) -> Option<&str> {
        self.catalogue_url.as_deref()
    }
    pub fn set_catalogue_url(&mut self, url: Option<String>) -> Result<(), String> {
        self.catalogue_url = url.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
        self.garde()
    }
    fn vif(&self, cle: &str, usuel: bool) -> bool {
        self.allume.get(cle).copied().unwrap_or(usuel)
    }
    /// `quoi`: `skill`, `mcp` or `plugin`.
    pub fn allume(&mut self, quoi: &str, id: &str, oui: bool) -> Result<(), String> {
        self.allume.insert(format!("{quoi}:{id}"), oui);
        self.relis();
        self.garde()
    }

    fn skill(&self, dossier: &Path, de: &De) -> Option<Skill> {
        let (nom, dit) = entete(&std::fs::read_to_string(dossier.join("SKILL.md")).ok()?)?;
        let court = dossier.file_name()?.to_string_lossy().into_owned();
        let id = match de {
            De::Plugin(p) => format!("{p}/{court}"),
            _ => court,
        };
        Some(Skill {
            active: self.vif(&format!("skill:{id}"), true),
            id,
            nom,
            dit,
            dossier: dossier.into(),
            de: de.clone(),
        })
    }
    pub fn relis(&mut self) {
        let mut skills: Vec<Skill> = self
            .skill(&self.moteur.join(".agents/skills/mde"), &De::MotionStudio)
            .into_iter()
            .collect();
        for d in sous_dossiers(&self.donnees.join("skills")) {
            skills.extend(self.skill(&d, &De::Toi));
        }
        let mut serveurs = self.ajoutes.clone();
        for s in &mut serveurs {
            s.active = self.vif(&format!("mcp:{}", s.nom), true);
        }
        let mut plugins = Vec::new();
        for d in sous_dossiers(&self.donnees.join("plugins")) {
            let Some(p) = json_de(&d.join(".claude-plugin/plugin.json")) else {
                continue;
            };
            let id = d
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            let (de, active) = (
                De::Plugin(id.clone()),
                self.vif(&format!("plugin:{id}"), true),
            );
            let siens: Vec<Skill> = sous_dossiers(&d.join("skills"))
                .iter()
                .filter_map(|s| self.skill(s, &de))
                .collect();
            let a_part = json_de(&d.join(".mcp.json")).unwrap_or_default();
            let decrits = if p["mcpServers"].is_object() {
                &p["mcpServers"]
            } else {
                &a_part
            };
            let ici = |s: &str| s.replace("${CLAUDE_PLUGIN_ROOT}", &d.to_string_lossy());
            let ses_serveurs: Vec<Mcp> = serveurs_de(decrits)
                .into_iter()
                .filter_map(|(n, s)| {
                    let nom = format!("{id}-{n}");
                    let env = s.get("env").and_then(Value::as_object);
                    let env = env.into_iter().flatten().filter_map(|(n, v)| {
                        let v = ici(v.as_str()?);
                        // « ${NAME} »: the person has it on this computer.
                        let v = match v.strip_prefix("${").and_then(|v| v.strip_suffix('}')) {
                            Some(x) => std::env::var(x).ok()?,
                            None => v,
                        };
                        Some((n.clone(), Some(v)))
                    });
                    Some(Mcp {
                        commande: ici(s.get("command")?.as_str()?),
                        args: mots(s.get("args")).iter().map(|a| ici(a)).collect(),
                        env: env.collect(),
                        de: de.clone(),
                        // It starts a program that came with something else: the person says yes first.
                        active: self.vif(&format!("mcp:{nom}"), false),
                        nom,
                    })
                })
                .collect();
            plugins.push(Plugin {
                nom: p["name"].as_str().unwrap_or(&id).into(),
                dit: p["description"].as_str().unwrap_or_default().into(),
                skills: siens.len(),
                serveurs: ses_serveurs.len(),
                reste: ["hooks", "commands", "agents"]
                    .iter()
                    .any(|n| d.join(n).is_dir()),
                active,
                id,
            });
            if active {
                skills.extend(siens);
                serveurs.extend(ses_serveurs);
            }
        }
        let actifs = serveurs.iter().filter(|s| s.active);
        self.greffes = actifs.map(Mcp::greffe).collect();
        (self.skills, self.serveurs, self.plugins) = (skills, serveurs, plugins);
    }

    /// A skill or a plugin, whichever the folder holds. Gives its name.
    pub fn ajoute_dossier(&mut self, d: &Path) -> Result<String, String> {
        let plugin = json_de(&d.join(".claude-plugin/plugin.json"));
        let (chez, nom) = match &plugin {
            Some(p) => ("plugins", p["name"].as_str().unwrap_or_default().to_owned()),
            None => {
                let t = std::fs::read_to_string(d.join("SKILL.md")).map_err(|_| {
                    l(
                        "Ce dossier n’a ni SKILL.md ni .claude-plugin/plugin.json : ce n’est ni un skill ni un plugin.",
                        "This folder has neither SKILL.md nor .claude-plugin/plugin.json: it is neither a skill nor a plugin.",
                    )
                })?;
                let (nom, _) = entete(&t).ok_or(l(
                    "Son SKILL.md ne dit pas son nom : il manque « name: » en haut.",
                    "Its SKILL.md does not say its name: “name:” is missing at the top.",
                ))?;
                ("skills", nom)
            }
        };
        let id = sage(&nom);
        if id.is_empty() {
            return Err(l("Il n’a pas de nom.", "It has no name.").into());
        }
        let vers = self.donnees.join(chez).join(&id);
        if vers.exists() {
            return Err(dis!(
                "« {nom} » est déjà là. Retire-le d’abord pour le remplacer.",
                "“{nom}” is already here. Remove it first to replace it."
            ));
        }
        copie(d, &vers, &mut (5000, 100_000_000)).inspect_err(|_| {
            let _ = std::fs::remove_dir_all(&vers);
        })?;
        self.relis();
        Ok(nom)
    }

    /// The text of an mcp.json file, or the command alone. Gives the names added.
    pub fn ajoute_serveurs(&mut self, texte: &str) -> Result<Vec<String>, String> {
        let texte = texte.trim();
        let v: Value = if texte.starts_with('{') {
            serde_json::from_str(texte).map_err(|e| {
                dis!(
                    "Ce texte ne se lit pas : {e}",
                    "This text cannot be read: {e}"
                )
            })?
        } else {
            let mut m = texte.split_whitespace().map(|m| m.trim_matches('"'));
            let commande = m.next().unwrap_or_default();
            let args: Vec<&str> = m.collect();
            let quoi = args.iter().rfind(|a| !a.starts_with('-'));
            let court = quoi.unwrap_or(&commande).rsplit(['/', '\\']).next();
            let nom = sage(
                court
                    .unwrap_or_default()
                    .split('@')
                    .next()
                    .unwrap_or_default(),
            );
            json!({ nom: {"command": commande, "args": args} })
        };
        let mut neufs = Vec::new();
        for (nom, s) in serveurs_de(&v) {
            let Some(commande) = s.get("command").and_then(Value::as_str) else {
                return Err(dis!(
                    "« {nom} » n’a pas de commande. Les serveurs à une adresse internet ne sont pas encore pris ici.",
                    "“{nom}” has no command. Servers at an internet address are not taken here yet."
                ));
            };
            let args = mots(s.get("args"));
            if secret(&args) {
                return Err(dis!(
                    "« {nom} » a une clé dans sa commande. Mets-la dans « env » : Windows la gardera à l’abri.",
                    "“{nom}” has a key in its command. Put it in “env”: Windows will keep it safe."
                ));
            }
            if nom == "motion-studio" || self.ajoutes.iter().any(|a| a.nom == *nom) {
                return Err(dis!("« {nom} » est déjà là.", "“{nom}” is already here."));
            }
            neufs.push((nom.clone(), commande.to_owned(), args, s.get("env")));
        }
        if neufs.is_empty() || neufs.iter().any(|n| n.0.is_empty() || n.1.is_empty()) {
            return Err(l("Aucun serveur dans ce texte.", "No server in this text.").into());
        }
        let noms = neufs.iter().map(|n| n.0.clone()).collect();
        for (nom, commande, args, env) in neufs {
            let mut siennes = Vec::new();
            for (n, v) in env.and_then(Value::as_object).into_iter().flatten() {
                let v = v.as_str().map_or_else(|| v.to_string(), str::to_owned);
                cles::garde(&coffre(&nom, n), &v)?;
                siennes.push((n.clone(), None));
            }
            self.allume.remove(&format!("mcp:{nom}"));
            self.ajoutes.push(Mcp {
                nom,
                commande,
                args,
                env: siennes,
                de: De::Toi,
                active: true,
            });
        }
        self.relis();
        self.garde()?;
        Ok(noms)
    }

    /// Takes away what the person added. What they had elsewhere stays.
    pub fn retire(&mut self, quoi: &str, id: &str) -> Result<(), String> {
        if quoi == "mcp" {
            for s in self.ajoutes.iter().filter(|s| s.nom == id) {
                for (n, _) in &s.env {
                    cles::oublie(&coffre(&s.nom, n));
                }
            }
            self.ajoutes.retain(|s| s.nom != id);
        } else {
            let simple = matches!(
                Path::new(id).components().collect::<Vec<_>>()[..],
                [Component::Normal(_)]
            );
            if !simple {
                return Err(id.into());
            }
            let d = self.donnees.join(format!("{quoi}s")).join(id);
            std::fs::remove_dir_all(d).map_err(|e| e.to_string())?;
        }
        self.allume.remove(&format!("{quoi}:{id}"));
        self.relis();
        self.garde()
    }

    /// The skills in use, but the one of Motion Studio: its own tools already give it.
    pub fn a_dire(&self) -> Vec<Skill> {
        let actifs = self.skills.iter().filter(|s| s.active);
        actifs
            .filter(|s| s.de != De::MotionStudio)
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn neuf(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ms-capacites-{nom}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    fn ecris(f: PathBuf, t: &str) {
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, t).unwrap();
    }

    #[test]
    fn a_skill_says_its_name_and_its_use() {
        let lu = |t: &str| entete(t).unwrap();
        assert_eq!(
            lu("---\r\nname: a\r\ndescription: \"b: c\"\r\n---\r\n# A"),
            ("a".into(), "b: c".into())
        );
        assert_eq!(
            lu("---\nname: a\ndescription: >\n  b\n  c\nversion: 1\n---\n"),
            ("a".into(), "b c".into())
        );
        assert_eq!(entete("# A"), None);
    }

    #[test]
    fn a_plugin_brings_its_skills_and_starts_nothing_by_itself() {
        let (la, chez) = (neuf("plugin"), neuf("donnees"));
        ecris(
            la.join(".claude-plugin/plugin.json"),
            r#"{"name": "Mon Plugin", "description": "d"}"#,
        );
        ecris(
            la.join("skills/ton/SKILL.md"),
            "---\nname: ton\ndescription: x\n---\n",
        );
        ecris(la.join("hooks/a.sh"), "");
        ecris(
            la.join(".mcp.json"),
            r#"{"mcpServers": {"s": {"command": "node", "args": ["${CLAUDE_PLUGIN_ROOT}/s.js"]}}}"#,
        );
        let mut c = Capacites::lis(&chez, Path::new("."));
        assert_eq!(c.ajoute_dossier(&la).unwrap(), "Mon Plugin");
        assert!(c.ajoute_dossier(&la).is_err(), "never written over");
        let p = &c.plugins[0];
        assert_eq!((p.skills, p.serveurs, p.reste), (1, 1, true));
        assert!(c.a_dire().iter().any(|s| s.id == "mon-plugin/ton"));
        assert!(c.greffes.is_empty(), "its server waits for the person");
        c.allume("mcp", "mon-plugin-s", true).unwrap();
        let mut c = Capacites::lis(&chez, Path::new("."));
        assert!(c.greffes[0].args[0].ends_with("mon-plugin/s.js"));
        c.allume("plugin", "mon-plugin", false).unwrap();
        assert!(c.a_dire().is_empty() && c.greffes.is_empty());
        assert!(c.retire("plugin", "../x").is_err());
        c.retire("plugin", "mon-plugin").unwrap();
        assert!(c.plugins.is_empty() && la.join("skills/ton/SKILL.md").is_file());
        for d in [la, chez] {
            std::fs::remove_dir_all(d).unwrap();
        }
    }

    #[test]
    fn a_server_is_added_from_what_people_paste() {
        let chez = neuf("serveurs");
        let mut c = Capacites::lis(&chez, Path::new("."));
        assert_eq!(
            c.ajoute_serveurs("npx -y @acme/meteo-mcp@latest").unwrap(),
            ["meteo-mcp"]
        );
        assert_eq!(
            c.ajoute_serveurs(r#"{"mcpServers": {"b": {"command": "uvx", "args": ["b"]}}}"#)
                .unwrap(),
            ["b"]
        );
        for t in [
            "",
            "{",
            r#"{"b": {"command": "x"}}"#,
            r#"{"c": {"url": "https://x"}}"#,
            r#"{"d": {"command": "x", "args": ["--api-key", "abc"]}}"#,
        ] {
            assert!(c.ajoute_serveurs(t).is_err(), "{t}");
        }
        let c = Capacites::lis(&chez, Path::new("."));
        assert_eq!(c.greffes[0].args, ["-y", "@acme/meteo-mcp@latest"]);
        assert_eq!(c.greffes.len(), 2);
        std::fs::remove_dir_all(chez).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn a_key_of_a_server_is_never_in_the_file() {
        let chez = neuf("cles");
        let mut c = Capacites::lis(&chez, Path::new("."));
        let nom = format!("essai-{}", std::process::id());
        let t = json!({ &nom: {"command": "x", "env": {"CLE": "pas-une-vraie"}} });
        c.ajoute_serveurs(&t.to_string()).unwrap();
        let ecrit = std::fs::read_to_string(chez.join("capacites.json")).unwrap();
        assert!(ecrit.contains("CLE") && !ecrit.contains("pas-une-vraie"));
        assert_eq!(c.greffes[0].env[0].1, "pas-une-vraie");
        c.retire("mcp", &nom).unwrap();
        assert_eq!(cles::lis(&coffre(&nom, "CLE")), None);
        std::fs::remove_dir_all(chez).unwrap();
    }
}

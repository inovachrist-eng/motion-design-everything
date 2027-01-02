//! The AIs a person can put to work, and those this computer already has.

use crate::pose::{self, Paquet};
use ms_core::{dis, langue::l};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::RwLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Porte {
    /// Its own program, with the account of the person.
    Compte,
    /// A model that runs here.
    Ici,
    /// A key, paid by use.
    Cle,
}
#[derive(Clone, Copy, Debug)]
pub enum Parle {
    /// The words that make its program speak ACP.
    Acp(&'static [&'static str]),
    /// The address of a service that speaks as OpenAI does.
    Service { base: &'static str },
}
#[derive(Debug)]
pub struct Ia {
    pub nom: &'static str,
    pub maison: &'static str,
    pub parle: Parle,
    /// Names of its program.
    programmes: &'static [&'static str],
    /// Where the brand publishes that program, when Motion Studio can fetch it.
    pub paquet: Option<Paquet>,
    /// Where the person gets the program or the key.
    pub page: &'static str,
    /// Added by the person: its key is theirs to give or not.
    pub perso: bool,
}

const fn acp(
    nom: &'static str,
    maison: &'static str,
    programme: &'static [&'static str],
    args: &'static [&'static str],
    page: &'static str,
) -> Ia {
    Ia {
        nom,
        maison,
        parle: Parle::Acp(args),
        programmes: programme,
        paquet: None,
        page,
        perso: false,
    }
}
const fn cle(
    nom: &'static str,
    maison: &'static str,
    base: &'static str,
    page: &'static str,
) -> Ia {
    Ia {
        nom,
        maison,
        parle: Parle::Service { base },
        programmes: &[],
        paquet: None,
        page,
        perso: false,
    }
}

/// Claude is here by its key only: Anthropic does not let other programs offer the sign-in of claude.ai. With a
/// subscription, the person keeps their own Claude Code, which reaches Motion Studio by its MCP server.
pub static TOUTES: [Ia; 29] = [
    acp(
        "Antigravity",
        "Google",
        &["agy"],
        &["acp"],
        "https://antigravity.google",
    ),
    acp(
        "Gemini",
        "Google",
        &["gemini"],
        &["--acp"],
        "https://geminicli.com",
    ),
    acp(
        "ChatGPT",
        "OpenAI",
        &["codex-acp"],
        &[],
        "https://github.com/zed-industries/codex-acp",
    )
    .publie(
        "@zed-industries/codex-acp",
        "@zed-industries/codex-acp-win32-x64",
    ),
    acp(
        "Copilot",
        "GitHub",
        &["copilot"],
        &["--acp", "--stdio"],
        "https://github.com/features/copilot/cli",
    )
    .publie("@github/copilot", "@github/copilot-win32-x64"),
    acp(
        "Cursor",
        "Anysphere",
        &["cursor-agent"],
        &["acp"],
        "https://cursor.com/cli",
    ),
    acp(
        "Grok",
        "xAI",
        &["grok"],
        &["agent", "stdio"],
        "https://x.ai/cli",
    )
    .publie("@xai-official/grok", "@xai-official/grok-win32-x64"),
    acp(
        "Kimi",
        "Moonshot AI",
        &["kimi"],
        &["acp"],
        "https://www.kimi.com/code",
    ),
    acp(
        "Mistral Vibe",
        "Mistral AI",
        &["vibe-acp"],
        &[],
        "https://github.com/mistralai/mistral-vibe",
    ),
    acp(
        "Qwen Code",
        "Alibaba",
        &["qwen"],
        &["--acp"],
        "https://github.com/QwenLM/qwen-code",
    ),
    acp(
        "OpenCode",
        "OpenCode",
        &["opencode"],
        &["acp"],
        "https://opencode.ai",
    )
    .publie("opencode-ai", "opencode-windows-x64-baseline"),
    Ia {
        nom: "Ollama",
        maison: "Modèles ouverts",
        parle: Parle::Service {
            base: "http://127.0.0.1:11434/v1",
        },
        programmes: &["ollama"],
        paquet: None,
        page: "https://ollama.com",
        perso: false,
    },
    Ia {
        nom: "LM Studio",
        maison: "Modèles ouverts",
        parle: Parle::Service {
            base: "http://127.0.0.1:1234/v1",
        },
        programmes: &["lms"],
        paquet: None,
        page: "https://lmstudio.ai",
        perso: false,
    },
    cle(
        "API Claude",
        "Anthropic",
        "https://api.anthropic.com/v1",
        "https://platform.claude.com/settings/keys",
    ),
    cle(
        "API OpenAI",
        "OpenAI",
        "https://api.openai.com/v1",
        "https://platform.openai.com/api-keys",
    ),
    cle(
        "API Gemini",
        "Google",
        "https://generativelanguage.googleapis.com/v1beta/openai",
        "https://aistudio.google.com/apikey",
    ),
    cle(
        "DeepSeek",
        "DeepSeek",
        "https://api.deepseek.com",
        "https://platform.deepseek.com/api_keys",
    ),
    cle(
        "API Qwen",
        "Alibaba",
        "https://dashscope-intl.aliyuncs.com/compatible-mode/v1",
        "https://modelstudio.console.alibabacloud.com",
    ),
    cle(
        "API Kimi",
        "Moonshot AI",
        "https://api.moonshot.ai/v1",
        "https://platform.moonshot.ai/console/api-keys",
    ),
    cle(
        "GLM",
        "Z.ai",
        "https://api.z.ai/api/paas/v4",
        "https://z.ai/manage-apikey/apikey-list",
    ),
    cle(
        "MiniMax",
        "MiniMax",
        "https://api.minimax.io/v1",
        "https://platform.minimax.io",
    ),
    cle(
        "API Mistral",
        "Mistral AI",
        "https://api.mistral.ai/v1",
        "https://console.mistral.ai/api-keys",
    ),
    cle(
        "API Grok",
        "xAI",
        "https://api.x.ai/v1",
        "https://console.x.ai",
    ),
    cle(
        "Llama",
        "Meta",
        "https://api.meta.ai/v1",
        "https://dev.meta.ai",
    ),
    cle(
        "Command",
        "Cohere",
        "https://api.cohere.ai/compatibility/v1",
        "https://dashboard.cohere.com/api-keys",
    ),
    cle(
        "Nemotron",
        "NVIDIA",
        "https://integrate.api.nvidia.com/v1",
        "https://build.nvidia.com",
    ),
    cle(
        "Groq",
        "Groq",
        "https://api.groq.com/openai/v1",
        "https://console.groq.com/keys",
    ),
    cle(
        "Together",
        "Together AI",
        "https://api.together.xyz/v1",
        "https://api.together.ai/settings/api-keys",
    ),
    cle(
        "Hugging Face",
        "Hugging Face",
        "https://router.huggingface.co/v1",
        "https://huggingface.co/settings/tokens",
    ),
    cle(
        "OpenRouter",
        "OpenRouter",
        "https://openrouter.ai/api/v1",
        "https://openrouter.ai/settings/keys",
    ),
];

fn dans(dossiers: &[PathBuf], nom: &str) -> Option<PathBuf> {
    let formes: &[&str] = if cfg!(windows) {
        &["exe", "cmd"]
    } else {
        &[""]
    };
    dossiers
        .iter()
        // A shortcut of VS Code that only offers to install Copilot.
        .filter(|d| !d.ends_with("copilot-shim"))
        .flat_map(|d| formes.iter().map(move |f| d.join(nom).with_extension(f)))
        .find(|p| p.is_file())
}
fn dossiers() -> Vec<PathBuf> {
    let mut d: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    if let Some(chez) = std::env::var_os("USERPROFILE").or(std::env::var_os("HOME")) {
        d.push(Path::new(&chez).join(".local/bin"));
    }
    d
}
/// A program by its name, as a terminal finds it, or by its whole path.
pub fn programme(nom: &str) -> Option<PathBuf> {
    let p = Path::new(nom);
    if p.is_absolute() {
        return p.is_file().then(|| p.into());
    }
    dans(&dossiers(), nom)
}
impl Ia {
    /// Who makes it, for a person.
    pub fn chez(&self) -> &'static str {
        match self.maison {
            "Modèles ouverts" => ms_core::langue::l(self.maison, "Open models"),
            m => m,
        }
    }
    const fn publie(mut self, principal: &'static str, windows: &'static str) -> Self {
        if cfg!(all(windows, target_arch = "x86_64")) {
            self.paquet = Some(Paquet { principal, windows });
        }
        self
    }
    pub(crate) fn programme(&self) -> &'static str {
        self.programmes.first().copied().unwrap_or(self.nom)
    }
    #[cfg(test)]
    pub(crate) fn essai_programme(p: &'static str, args: &'static [&'static str]) -> Self {
        let noms: &'static [&'static str] = Box::leak(Box::new([p]));
        acp("essai", "", noms, args, "")
    }
    #[cfg(test)]
    pub(crate) fn essai(base: &'static str) -> Self {
        Self {
            nom: "essai",
            maison: "",
            parle: Parle::Service { base },
            programmes: &[],
            paquet: None,
            page: "",
            perso: false,
        }
    }
    /// How hard it can be asked to think, by the words of its own documentation.
    pub fn efforts(&self) -> &'static [&'static str] {
        match self.nom {
            "DeepSeek" => &["low", "high", "max"],
            "API OpenAI" | "API Gemini" | "Groq" | "OpenRouter" => &["low", "medium", "high"],
            "API Grok" => &["low", "high"],
            _ => &[],
        }
    }
    /// The address the person gave, for one of theirs.
    pub fn adresse_dite(&self) -> &'static str {
        match self.parle {
            Parle::Service { base } => base,
            Parle::Acp(_) => "",
        }
    }
    pub fn porte(&self) -> Porte {
        match self.parle {
            Parle::Service { base } if base.starts_with("https") => Porte::Cle,
            Parle::Service { .. } => Porte::Ici,
            _ => Porte::Compte,
        }
    }
    /// Its program, when it is here. Nothing is started to know it.
    pub fn trouve(&self) -> Option<PathBuf> {
        let d = dossiers();
        self.programmes
            .iter()
            .find_map(|p| dans(&d, p))
            .or_else(|| pose::deja(self.programme()))
    }
}
/// Services the person added by their address. They live as long as the program: there are never many.
static PERSO: RwLock<Vec<&'static Ia>> = RwLock::new(Vec::new());

/// Those of Motion Studio, then those of the person.
pub fn toutes() -> Vec<&'static Ia> {
    let a_elle = PERSO.read().map(|p| p.clone()).unwrap_or_default();
    TOUTES.iter().chain(a_elle).collect()
}
pub fn nommee(nom: &str) -> Option<&'static Ia> {
    toutes().into_iter().find(|i| i.nom == nom)
}

fn fichier(donnees: &Path) -> PathBuf {
    donnees.join("ia-services.json")
}
fn a_elle(nom: &str, base: &str) -> &'static Ia {
    Box::leak(Box::new(Ia {
        nom: nom.to_owned().leak(),
        maison: "",
        parle: Parle::Service {
            base: base.to_owned().leak(),
        },
        programmes: &[],
        paquet: None,
        page: "",
        perso: true,
    }))
}
/// Reads the services of the person again.
pub fn charge(donnees: &Path) {
    let v: Value = std::fs::read(fichier(donnees))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    let un = |s: &Value| {
        let (nom, base) = (s["nom"].as_str()?, adresse(s["base"].as_str()?).ok()?);
        Some(a_elle(nom, &base))
    };
    let l = v.as_array().into_iter().flatten().filter_map(un).collect();
    if let Ok(mut p) = PERSO.write() {
        *p = l;
    }
}
fn ecris(donnees: &Path, l: &[&'static Ia]) -> Result<(), String> {
    let un = |i: &&'static Ia| match i.parle {
        Parle::Service { base } => json!({"nom": i.nom, "base": base}),
        Parle::Acp(_) => Value::Null,
    };
    let v: Vec<Value> = l.iter().map(un).collect();
    std::fs::create_dir_all(donnees)
        .and_then(|()| std::fs::write(fichier(donnees), json!(v).to_string()))
        .map_err(|e| e.to_string())
}

/// The address of a service, as the person typed it, made into the one that is called.
pub fn adresse(dite: &str) -> Result<String, String> {
    let d = dite.trim().trim_end_matches('/');
    let d = ["/chat/completions", "/models"]
        .iter()
        .find_map(|f| d.strip_suffix(f))
        .unwrap_or(d);
    let (sur, reste) = match (d.strip_prefix("https://"), d.strip_prefix("http://")) {
        (Some(r), _) => (true, r),
        (_, Some(r)) => (false, r),
        _ => {
            return Err(l(
                "L’adresse commence par https:// ou http://.",
                "The address starts with https:// or http://.",
            )
            .into())
        }
    };
    let hote = reste.split('/').next().unwrap_or_default();
    if hote.is_empty() || hote.contains(['@', ' ']) {
        return Err(l(
            "Cette adresse ne se lit pas.",
            "This address does not read.",
        )
        .into());
    }
    let nu = hote.rsplit_once(':').map_or(hote, |(h, _)| h);
    // Without encryption, a key and a film would travel in the open: only at home.
    let maison = nu == "localhost"
        || nu.ends_with(".local")
        || nu
            .parse::<std::net::Ipv4Addr>()
            .is_ok_and(|a| a.is_loopback() || a.is_private())
        || nu == "[::1]";
    if !sur && !maison {
        return Err(l(
            "Hors de chez toi, l’adresse doit commencer par https://.",
            "Outside your home, the address must start with https://.",
        )
        .into());
    }
    Ok(d.to_owned())
}
pub fn ajoute(donnees: &Path, nom: &str, base: &str) -> Result<&'static Ia, String> {
    let (nom, base) = (nom.trim(), adresse(base)?);
    if nom.is_empty() || nom.chars().count() > 40 {
        return Err(l("Donne-lui un nom court.", "Give it a short name.").into());
    }
    if nommee(nom).is_some() {
        return Err(dis!("« {} » existe déjà.", "“{}” already exists.", nom));
    }
    let ia = a_elle(nom, &base);
    let mut p = PERSO.write().map_err(|e| e.to_string())?;
    let mut neuf = p.clone();
    neuf.push(ia);
    ecris(donnees, &neuf)?;
    *p = neuf;
    Ok(ia)
}
/// Its key goes with it.
pub fn retire(donnees: &Path, nom: &str) -> Result<(), String> {
    let mut p = PERSO.write().map_err(|e| e.to_string())?;
    let neuf: Vec<_> = p.iter().copied().filter(|i| i.nom != nom).collect();
    if neuf.len() < p.len() {
        ecris(donnees, &neuf)?;
        *p = neuf;
        crate::cles::oublie(nom);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_program_only_where_it_is() {
        let d = std::env::temp_dir().join(format!("ms-agents-{}", std::process::id()));
        std::fs::create_dir_all(d.join("copilot-shim")).unwrap();
        let nom = if cfg!(windows) { "essai.cmd" } else { "essai" };
        std::fs::write(d.join(nom), "").unwrap();
        std::fs::write(d.join("copilot-shim").join(nom), "").unwrap();
        assert_eq!(dans(std::slice::from_ref(&d), "essai"), Some(d.join(nom)));
        assert_eq!(dans(&[d.join("copilot-shim")], "essai"), None);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_service_of_the_person_is_kept_and_a_key_never_travels_in_the_open() {
        let d = std::env::temp_dir().join(format!("ms-agents-perso-{}", std::process::id()));
        for (dite, vraie) in [
            (
                "http://localhost:8000/v1/",
                Some("http://localhost:8000/v1"),
            ),
            (
                " https://a.test/v1/chat/completions ",
                Some("https://a.test/v1"),
            ),
            (
                "http://192.168.1.20:8080/v1/models",
                Some("http://192.168.1.20:8080/v1"),
            ),
            ("http://a.test/v1", None),
            ("http://localhost@a.test/v1", None),
            ("a.test", None),
        ] {
            assert_eq!(adresse(dite).ok().as_deref(), vraie, "{dite}");
        }
        let nom = "Essai à moi";
        ajoute(&d, nom, "http://localhost:8000/v1").unwrap();
        assert!(ajoute(&d, nom, "http://localhost:8001/v1").is_err());
        assert!(ajoute(&d, "DeepSeek", "http://localhost:8001/v1").is_err());
        charge(&d);
        assert!(nommee(nom).is_some_and(|i| i.perso && i.porte() == Porte::Ici));
        retire(&d, nom).unwrap();
        charge(&d);
        assert!(nommee(nom).is_none());
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn every_name_is_its_own() {
        for i in &TOUTES {
            assert_eq!(
                TOUTES.iter().filter(|j| j.nom == i.nom).count(),
                1,
                "{}",
                i.nom
            );
        }
    }
}

//! The AIs a person can put to work, and those this computer already has.

use crate::pose::{self, Paquet};
use std::path::{Path, PathBuf};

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
    Claude,
    /// The address of a service that speaks as OpenAI does.
    Service {
        base: &'static str,
    },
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
    }
}

pub static TOUTES: [Ia; 30] = [
    Ia {
        nom: "Claude",
        maison: "Anthropic",
        parle: Parle::Claude,
        programmes: &["claude"],
        paquet: None,
        page: "https://claude.com/claude-code",
    }
    .publie(
        "@anthropic-ai/claude-code",
        "@anthropic-ai/claude-code-win32-x64",
    ),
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
/// Claude Code as the Claude application of the person keeps it, the newest first.
fn claude_du_bureau() -> Option<PathBuf> {
    let sous = |d: PathBuf| {
        std::fs::read_dir(d)
            .into_iter()
            .flatten()
            .filter_map(|e| Some(e.ok()?.path()))
    };
    let mut vus: Vec<PathBuf> =
        sous(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Claude-Data"))
            .flat_map(|c| sous(c.join("claude-code")))
            .flat_map(sous)
            .map(|d| d.join("claude.exe"))
            .filter(|p| p.is_file())
            .collect();
    vus.sort_by_key(|p| p.metadata().and_then(|m| m.modified()).ok());
    vus.pop()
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
    pub(crate) fn essai(base: &'static str) -> Self {
        Self {
            nom: "essai",
            maison: "",
            parle: Parle::Service { base },
            programmes: &[],
            paquet: None,
            page: "",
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
        let vu = self
            .programmes
            .iter()
            .find_map(|p| dans(&d, p))
            .or_else(|| pose::deja(self.programme()));
        if matches!(self.parle, Parle::Claude) {
            vu.or_else(claude_du_bureau)
        } else {
            vu
        }
    }
}
pub fn nommee(nom: &str) -> Option<&'static Ia> {
    TOUTES.iter().find(|i| i.nom == nom)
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

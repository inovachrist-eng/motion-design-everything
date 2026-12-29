//! A program of the person, spoken to line by line.

use crate::Ordre;
use ms_core::{dis, langue::l};
use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex};

pub enum Entree {
    Ligne(Value),
    Ordre(Ordre),
    /// The window let the conversation go.
    Quitte,
    Mort,
}
pub struct Programme {
    enfant: Child,
    vers: ChildStdin,
    pub recu: Receiver<Entree>,
    plainte: Arc<Mutex<String>>,
}

pub fn sans_fenetre(c: &mut Command) {
    // Started from Claude Code itself, which only happens while Motion Studio is being made: what belongs to that
    // session, its sign-in included, is not handed on.
    if std::env::var_os("CLAUDECODE").is_some() {
        for (nom, _) in std::env::vars_os() {
            if nom.to_string_lossy().starts_with("CLAUDE") || nom == "ANTHROPIC_BASE_URL" {
                c.env_remove(nom);
            }
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    #[cfg(not(windows))]
    let _ = c;
}

/// The program ends with this one, even when this one is stopped short. What it opened itself, such as the browser of
/// the person, stays.
pub fn attache(enfant: &Child) {
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::System::JobObjects::*;
        static GROUPE: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        // SAFETY: the structure is plain numbers, and the group is kept for the life of the program: Windows closes it
        // at the end, which is what stops those inside.
        unsafe {
            let g = *GROUPE.get_or_init(|| {
                let g = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                let mut l: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                l.BasicLimitInformation.LimitFlags =
                    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK;
                SetInformationJobObject(
                    g,
                    JobObjectExtendedLimitInformation,
                    (&raw const l).cast(),
                    size_of_val(&l) as u32,
                );
                g as usize
            });
            AssignProcessToJobObject(g as _, enfant.as_raw_handle() as _);
        }
    }
    #[cfg(not(windows))]
    let _ = enfant;
}

impl Programme {
    pub fn lance(
        programme: &Path,
        args: &[String],
        dossier: &Path,
        env: &[(String, String)],
        ordres: Receiver<Ordre>,
    ) -> Result<Self, String> {
        let mut c = Command::new(programme);
        c.args(args)
            .current_dir(dossier)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        sans_fenetre(&mut c);
        c.envs(env.iter().map(|(n, v)| (n, v)));
        let mut enfant = c.spawn().map_err(|e| {
            dis!(
                "{} ne démarre pas : {e}",
                "{} does not start: {e}",
                programme.display()
            )
        })?;
        attache(&enfant);
        let (vers, de, erreurs) = (
            enfant.stdin.take(),
            enfant.stdout.take(),
            enfant.stderr.take(),
        );
        let (Some(vers), Some(de), Some(erreurs)) = (vers, de, erreurs) else {
            return Err(l(
                "Le programme de l'IA ne se laisse pas parler.",
                "The program of the AI cannot be spoken to.",
            )
            .into());
        };
        let (envoi, recu) = channel();
        let lignes = envoi.clone();
        std::thread::spawn(move || {
            for l in BufReader::new(de).lines().map_while(Result::ok) {
                if let Ok(v) = serde_json::from_str(&l) {
                    if lignes.send(Entree::Ligne(v)).is_err() {
                        return;
                    }
                }
            }
            let _ = lignes.send(Entree::Mort);
        });
        std::thread::spawn(move || {
            while let Ok(o) = ordres.recv() {
                if envoi.send(Entree::Ordre(o)).is_err() {
                    return;
                }
            }
            let _ = envoi.send(Entree::Quitte);
        });
        let plainte = Arc::new(Mutex::new(String::new()));
        let garde = plainte.clone();
        std::thread::spawn(move || {
            let mut erreurs = BufReader::new(erreurs);
            let mut b = [0u8; 2048];
            // Read to the end, or the program would wait on it; only the last words are kept.
            while let Ok(n @ 1..) = erreurs.read(&mut b) {
                if let Ok(mut g) = garde.lock() {
                    g.push_str(&String::from_utf8_lossy(&b[..n]));
                    let trop = g.chars().count().saturating_sub(600);
                    *g = g.chars().skip(trop).collect();
                }
            }
        });
        Ok(Self {
            enfant,
            vers,
            recu,
            plainte,
        })
    }
    pub fn envoie(&mut self, v: &Value) -> Result<(), String> {
        writeln!(self.vers, "{v}")
            .and_then(|_| self.vers.flush())
            .map_err(|_| self.derniers_mots())
    }
    pub fn derniers_mots(&self) -> String {
        let p = self
            .plainte
            .lock()
            .map(|p| p.trim().to_owned())
            .unwrap_or_default();
        if p.is_empty() {
            l(
                "Le programme de l'IA s'est arrêté.",
                "The program of the AI stopped.",
            )
            .into()
        } else {
            dis!(
                "Le programme de l'IA s'est arrêté : {p}",
                "The program of the AI stopped: {p}"
            )
        }
    }
}
impl Drop for Programme {
    fn drop(&mut self) {
        let _ = self.enfant.kill();
        let _ = self.enfant.wait();
    }
}

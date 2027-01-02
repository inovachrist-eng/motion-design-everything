//! Where things are: the engine, its tools, the projects, and what only the program needs.
//! Projects live in the workspace, one folder each. Drafts, caches and the database live apart,
//! in the application data folder of the system, so that a project folder stays clean.
//! Nothing depends on the folder the program was started from.

use crate::types::{SystemState, Tool};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const USUAL_CHROME: [&str; 2] = [
    r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    "/usr/bin/google-chrome",
];

#[derive(Debug, Clone)]
pub struct Places {
    /// Folder that holds `scripts/mde8.mjs` and the engine packages.
    pub engine: PathBuf,
    /// Database, caches and drafts: `%LOCALAPPDATA%\MotionStudio` or `~/.local/share/MotionStudio`.
    pub data: PathBuf,
    /// Where projects are created until the person chooses another folder.
    pub workspace: PathBuf,
    /// What is kept from one project to the next. The same for every workspace.
    pub atelier: PathBuf,
    /// Folders that are read too, never written to by a new project.
    pub others: Vec<PathBuf>,
    /// `outils/` of the downloadable package; `None` inside the repository.
    pub tools: Option<PathBuf>,
}

/// The engine script that proves a folder is the right one.
const PROOF: &str = "scripts/mde8.mjs";

fn exe_name(name: &str) -> String {
    format!("{name}{}", std::env::consts::EXE_SUFFIX)
}

impl Places {
    /// `exe` is the running program. `data` and `workspace` come from the command line.
    pub fn find(exe: &Path, data: Option<PathBuf>, workspace: Option<PathBuf>) -> Self {
        let home = exe.parent().unwrap_or(Path::new(".")).to_path_buf();
        let packaged = home.join("moteur");
        let (engine, tools) = if packaged.join(PROOF).is_file() {
            (packaged, Some(home.join("outils")))
        } else {
            let repo = home
                .ancestors()
                .find(|d| d.join(PROOF).is_file())
                .map(Path::to_path_buf)
                .or_else(|| {
                    std::env::current_dir()
                        .ok()
                        .filter(|d| d.join(PROOF).is_file())
                })
                .unwrap_or_else(|| home.clone());
            (repo, None)
        };
        let (usual, others) = if tools.is_some() {
            let videos = dirs::video_dir().or_else(dirs::home_dir);
            (videos.unwrap_or(home).join("Motion Studio"), vec![])
        } else {
            (engine.join("films"), vec![engine.join("entrainement")])
        };
        // A chosen data folder is a program apart: a test never writes in the person's own memory.
        let atelier = match &data {
            Some(data) => data.join("atelier"),
            None => dirs::document_dir()
                .or_else(dirs::home_dir)
                .unwrap_or_else(std::env::temp_dir)
                .join("Motion Studio")
                .join("Atelier"),
        };
        Self {
            atelier,
            data: data.unwrap_or_else(|| {
                dirs::data_local_dir()
                    .unwrap_or_else(std::env::temp_dir)
                    .join("MotionStudio")
            }),
            workspace: workspace.unwrap_or(usual),
            others,
            engine,
            tools,
        }
    }

    /// The packaged tool, or its bare name for the PATH to resolve.
    pub fn tool(&self, name: &str) -> PathBuf {
        let file = exe_name(name);
        self.tools
            .iter()
            .flat_map(|t| {
                [
                    t.join("node").join(&file),
                    t.join("node/bin").join(&file),
                    t.join("ffmpeg/bin").join(&file),
                ]
            })
            .find(|p| p.is_file())
            .unwrap_or_else(|| PathBuf::from(name))
    }

    /// The browser that draws the pictures. The downloaded program only takes the one it fetched:
    /// the same version draws the same film on every computer.
    pub fn browser(&self) -> Option<PathBuf> {
        let named = std::env::var_os("CHROME_PATH").map(PathBuf::from);
        let fetched = std::fs::read_to_string(self.data.join("navigateur/chemin.txt"))
            .ok()
            .map(|p| self.data.join("navigateur").join(p.trim()));
        named
            .into_iter()
            .chain(fetched)
            .chain(
                USUAL_CHROME
                    .iter()
                    .filter(|_| self.tools.is_none())
                    .map(PathBuf::from),
            )
            .find(|p| p.is_file())
    }

    /// The folders of the packaged tools, for the PATH of what is started from here.
    fn path_with_tools(&self) -> Option<std::ffi::OsString> {
        let mut path: Vec<PathBuf> = ["node", "ffmpeg"]
            .iter()
            .filter_map(|t| self.tool(t).parent().map(Path::to_path_buf))
            .filter(|p| !p.as_os_str().is_empty())
            .collect();
        path.extend(std::env::split_paths(
            &std::env::var_os("PATH").unwrap_or_default(),
        ));
        std::env::join_paths(path).ok()
    }

    /// Makes the packaged tools those of the whole program. Call it before any thread starts.
    pub fn use_tools(&self) {
        if let Some(path) = self.path_with_tools() {
            std::env::set_var("PATH", path);
        }
    }

    /// Fetches the browser that draws the pictures, when this computer has none.
    pub async fn fetch_browser(&self) -> Result<(), String> {
        static ONE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
        let _turn = ONE.lock().await;
        if self.browser().is_some() {
            return Ok(());
        }
        let done = self
            .command("node")
            .args(["scripts/get-browser.mjs", "--to"])
            .arg(self.data.join("navigateur"))
            .output()
            .await
            .map_err(|e| format!("Node ne démarre pas : {e}"))?;
        if done.status.success() {
            return Ok(());
        }
        Err(String::from_utf8_lossy(&done.stderr).trim().to_owned())
    }

    /// A child process that finds the packaged tools first and never opens a console.
    pub fn command(&self, tool: &str) -> tokio::process::Command {
        let mut cmd = tokio::process::Command::new(self.tool(tool));
        if let Some(path) = self.path_with_tools() {
            cmd.env("PATH", path);
        }
        // The Chrome of a developer is not imposed: the engine may know a lighter one.
        if let Some(browser) = self
            .browser()
            .filter(|b| !USUAL_CHROME.iter().any(|u| b == Path::new(u)))
        {
            cmd.env("CHROME_PATH", browser);
        }
        cmd.env("MDE_CACHE_DIR", self.data.join("cache/moteur"));
        cmd.current_dir(&self.engine).kill_on_drop(true);
        #[cfg(windows)]
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        #[cfg(unix)]
        cmd.process_group(0);
        cmd
    }

    async fn known_tool(&self, name: &str, flag: &str) -> Tool {
        /// Starting a tool to ask its version takes up to a second on a small PC: once is enough.
        static KNOWN: Mutex<BTreeMap<PathBuf, String>> = Mutex::new(BTreeMap::new());
        let path = self.tool(name);
        let known = KNOWN.lock().ok().and_then(|k| k.get(&path).cloned());
        let version = match known {
            Some(v) => Some(v),
            None => {
                let said = self.command(name).arg(flag).output().await.ok();
                let version = said.filter(|o| o.status.success()).and_then(|o| {
                    let text = String::from_utf8_lossy(&o.stdout).into_owned();
                    let first = text.lines().next()?.trim_start_matches("ffmpeg version ");
                    first.split_whitespace().next().map(str::to_owned)
                });
                // A tool that did not answer is asked again: it may be on its way.
                if let (Some(v), Ok(mut k)) = (&version, KNOWN.lock()) {
                    k.insert(path.clone(), v.clone());
                }
                version
            }
        };
        Tool {
            name: name.into(),
            version,
            path: Some(path.to_string_lossy().into_owned()),
        }
    }

    /// The release writes its number beside the program, once the program has been tried.
    pub fn version(&self) -> String {
        self.tools
            .as_ref()
            .and_then(|t| std::fs::read_to_string(t.with_file_name("version.txt")).ok())
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| ms_core::APP_VERSION.into())
    }

    /// Files that remember where the program ran from: at this start, and before it moved.
    fn started_from(&self) -> (PathBuf, PathBuf) {
        (
            self.data.join("dernier-dossier.txt"),
            self.data.join("dossier-quitte.txt"),
        )
    }

    /// To call once at the start. The commands given to an AI hold the full path of the engine:
    /// when the folder moved, they lead nowhere, and only the program can know it.
    pub fn remember_place(&self) -> std::io::Result<()> {
        let (last, left) = self.started_from();
        let now = self.engine.to_string_lossy();
        if let Ok(before) = std::fs::read_to_string(&last) {
            if before == now {
                return Ok(());
            }
            std::fs::write(&left, before)?;
        }
        std::fs::create_dir_all(&self.data)?;
        std::fs::write(&last, now.as_bytes())
    }

    /// Said until an AI has connected again from the new folder.
    fn moved_from(&self) -> Option<String> {
        let before = std::fs::read_to_string(self.started_from().1).ok()?;
        (before != self.engine.to_string_lossy()).then_some(before)
    }

    /// The connection was made again: nothing more to say.
    pub fn forget_former_place(&self) {
        let _ = std::fs::remove_file(self.started_from().1);
    }

    pub async fn system_state(&self) -> SystemState {
        let (node, ffmpeg) = tokio::join!(
            self.known_tool("node", "--version"),
            self.known_tool("ffmpeg", "-version")
        );
        let mut tools = vec![node, ffmpeg];
        let browser = self.browser().map(|p| p.to_string_lossy().into_owned());
        let ready = tools.iter().all(|t| t.version.is_some()) && browser.is_some();
        tools.push(Tool {
            name: "navigateur".into(),
            version: None,
            path: browser,
        });
        SystemState {
            version: self.version(),
            portable: self.tools.is_some(),
            tools,
            data_folder: self.data.to_string_lossy().into_owned(),
            engine_folder: self.engine.to_string_lossy().into_owned(),
            moved_from: self.moved_from(),
            ready,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_package_is_found_from_the_program_even_with_spaces_and_accents() {
        let home = std::env::temp_dir().join(format!("Vidéos été {}", ms_core::new_id()));
        std::fs::create_dir_all(home.join("moteur/scripts")).unwrap();
        std::fs::write(home.join("moteur").join(PROOF), "").unwrap();
        let node = home.join("outils/node").join(exe_name("node"));
        std::fs::create_dir_all(node.parent().unwrap()).unwrap();
        std::fs::write(&node, "").unwrap();

        let p = Places::find(&home.join("MotionStudio"), None, None);
        assert_eq!(p.engine, home.join("moteur"));
        assert!(p.data.ends_with("MotionStudio") && !p.data.starts_with(&home));
        assert!(p.workspace.ends_with("Motion Studio") && p.others.is_empty());
        assert_eq!(p.version(), ms_core::APP_VERSION);
        std::fs::write(home.join("version.txt"), "1.2.3\n").unwrap();
        assert_eq!(p.version(), "1.2.3");
        assert_eq!(p.tool("node"), node);
        assert_eq!(p.tool("ffmpeg"), PathBuf::from("ffmpeg"));
        std::fs::remove_dir_all(&home).unwrap();
    }

    #[test]
    fn the_repository_is_found_from_its_build_folder() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let repo = repo.canonicalize().unwrap();
        let p = Places::find(&repo.join("target/debug/MotionStudio"), None, None);
        assert_eq!(p.engine, repo);
        assert_eq!(p.workspace, repo.join("films"));
        assert!(p.tools.is_none());
    }

    #[test]
    fn a_moved_folder_is_noticed_until_the_connection_is_made_again() {
        let home = std::env::temp_dir().join(format!("demenage-{}", ms_core::new_id()));
        let at = |engine: &str| Places {
            engine: home.join(engine),
            ..Places::find(&home.join("x"), Some(home.join("data")), None)
        };
        at("ancien").remember_place().unwrap();
        at("ancien").remember_place().unwrap();
        assert_eq!(at("ancien").moved_from(), None);
        at("nouveau").remember_place().unwrap();
        at("nouveau").remember_place().unwrap();
        let before = at("nouveau").moved_from();
        assert!(before.is_some_and(|p| p.ends_with("ancien")));
        // Put back where it was: the old commands work again.
        assert_eq!(at("ancien").moved_from(), None);
        at("nouveau").forget_former_place();
        assert_eq!(at("nouveau").moved_from(), None);
        std::fs::remove_dir_all(&home).unwrap();
    }
}

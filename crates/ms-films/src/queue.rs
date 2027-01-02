//! One persisted queue, whoever asks. It never starts more renders than this computer can bear,
//! and takes back after a restart what was not finished.

use crate::journal::Journal;
use crate::library::{Entry, Library};
use crate::source::{self, Script};
use crate::types::*;
use ms_core::{new_id, now_utc_iso, CoreError};
use ms_db::Database;
use sqlx::sqlite::SqliteRow;
use sqlx::Row;
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::{broadcast, watch};

pub const PROFILES: [&str; 3] = ["draft", "preview", "production"];
const MOST: u8 = 4;
const SHOWN: i64 = 60;
const WORKSPACE: &str = "films.workspace";
const STOPPED: &str = "stopped";

struct Running {
    stop: watch::Sender<bool>,
    slot: u16,
}

#[derive(Clone)]
pub struct RenderQueue {
    db: Database,
    library: Library,
    running: Arc<Mutex<HashMap<String, Running>>>,
    /// One pass at a time over the waiting renders.
    turn: Arc<tokio::sync::Mutex<()>>,
    live: broadcast::Sender<LiveMessage>,
    journal: Journal,
    advised: u8,
    pub(crate) exports: crate::export::Exports,
}

fn sql(e: sqlx::Error) -> CoreError {
    CoreError::Internal(format!("film queue: {e}"))
}

/// Measured on this project: one render takes about two threads and four gigabytes with its browser.
pub fn advised_renders(threads: usize, ram_gb: f64) -> u8 {
    let by_cpu = threads / 4;
    let by_ram = (ram_gb / 6.0) as usize;
    by_cpu.min(by_ram).clamp(1, 3) as u8
}

fn status_name(s: &RenderStatus) -> &'static str {
    match s {
        RenderStatus::Queued => "queued",
        RenderStatus::Running => "running",
        RenderStatus::Done => "done",
        RenderStatus::Failed => "failed",
        RenderStatus::Cancelled => "cancelled",
    }
}

fn to_render(r: &SqliteRow) -> Render {
    Render {
        id: r.get("id"),
        film_id: r.get("film_id"),
        film_title: r.get("film_title"),
        profile: r.get("profile"),
        status: match r.get::<String, _>("status").as_str() {
            "queued" => RenderStatus::Queued,
            "running" => RenderStatus::Running,
            "done" => RenderStatus::Done,
            "cancelled" => RenderStatus::Cancelled,
            _ => RenderStatus::Failed,
        },
        priority: r.get("priority"),
        progress: r.get::<i64, _>("progress").clamp(0, 100) as u8,
        step: r.get("step"),
        scene: r.get("scene"),
        frame_index: None,
        avg_ms_per_frame: None,
        eta_sec: None,
        output_name: r.get("output_name"),
        error: r.get("error"),
        created_at: r.get("created_at"),
        started_at: r.get("started_at"),
        finished_at: r.get("finished_at"),
    }
}

fn images_in_all(line: &str) -> Option<u64> {
    let (_, total) = line.strip_prefix("image ")?.split_once('/')?;
    total.split_whitespace().next()?.parse().ok()
}

/// `image 12/300`, `segment 2/9 (déjà fait)` or `etape montage`, as the engines write them.
fn read_progress(line: &str) -> Option<(&'static str, u8)> {
    if line == "etape montage" {
        return Some(("montage", 93));
    }
    let rest = line
        .strip_prefix("image ")
        .or_else(|| line.strip_prefix("segment "))?;
    let (done, total) = rest.split_whitespace().next()?.split_once('/')?;
    let (done, total): (u64, u64) = (done.parse().ok()?, total.parse().ok()?);
    (total > 0).then(|| ("images", (5 + done.min(total) * 87 / total) as u8))
}

/// What the engine says of its scenes: `scene ouverture` when it starts one, `scene-prete ouverture` when it has it.
fn read_scene(line: &str) -> Option<(&'static str, &str)> {
    let (step, key) = line.split_once(' ')?;
    let step = ["scene", "scene-prete"].into_iter().find(|s| *s == step)?;
    let key = key.trim();
    (!key.is_empty()).then_some((step, key))
}

/// The picture being drawn, shown while the render goes on.
const LIVE_PICTURE: &str = "direct.jpg";

/// The narration a voice-led film needs: the only sound of the folder, or the one named for it.
fn narration(dir: &Path) -> Result<PathBuf, String> {
    let mut sounds: Vec<PathBuf> = ["", "voix", "audio"]
        .iter()
        .filter_map(|d| std::fs::read_dir(dir.join(d)).ok())
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension().is_some_and(|e| {
                ["wav", "mp3", "m4a"]
                    .iter()
                    .any(|x| e.eq_ignore_ascii_case(x))
            })
        })
        .collect();
    if sounds.len() > 1 {
        sounds.retain(|p| {
            let n = p
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .to_lowercase();
            ["voix", "narration", "master"].contains(&n.as_str())
        });
    }
    match sounds.as_slice() {
        [one] => Ok(one.clone()),
        [] => {
            Err("Aucune voix trouvée. Range la narration dans voix/voix.wav, puis relance.".into())
        }
        _ => Err("Plusieurs voix possibles. Garde une seule voix/voix.wav, puis relance.".into()),
    }
}

fn next_output(entry: &Entry) -> PathBuf {
    let dir = entry.dir.join("sorties");
    let last = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n.strip_prefix('v')?
                .strip_suffix(".mp4")?
                .parse::<u32>()
                .ok()
        })
        .max()
        .unwrap_or(0);
    dir.join(format!("v{:02}.mp4", last + 1))
}

/// The draft folder of one render, gone with it whatever the end.
struct Clean(PathBuf);
impl Drop for Clean {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The projects may be on another drive, where a file cannot simply be renamed: it is copied
/// under a waiting name, then shown whole.
fn put_away(from: &Path, to: &Path) -> std::io::Result<()> {
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    let part = to.with_extension("part");
    std::fs::copy(from, &part)?;
    std::fs::rename(&part, to)
}

/// Ends the engine with its browser and FFmpeg, which would otherwise go on alone.
async fn end_family(pid: Option<u32>) {
    let Some(pid) = pid else { return };
    #[cfg(windows)]
    let mut kill = {
        let mut c = Command::new("taskkill");
        c.args(["/PID", &pid.to_string(), "/T", "/F"])
            .creation_flags(0x0800_0000);
        c
    };
    #[cfg(not(windows))]
    let mut kill = {
        let mut c = Command::new("kill");
        c.args(["-KILL", "--", &format!("-{pid}")]);
        c
    };
    let _ = kill
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await;
}

impl RenderQueue {
    /// Takes back the renders a stopped program left, then starts the queue.
    pub async fn open(db: Database, library: Library) -> Result<Self, CoreError> {
        let mut sys = sysinfo::System::new();
        sys.refresh_memory();
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
        let ram_gb = sys.total_memory() as f64 / 1_073_741_824.0;
        sqlx::query("UPDATE film_renders SET status='queued', progress=0, step='attente', scene='' WHERE status='running'")
            .execute(db.pool())
            .await
            .map_err(sql)?;
        let live = broadcast::channel(256).0;
        let queue = Self {
            journal: Journal::new(db.clone(), live.clone()),
            db,
            library,
            running: Arc::default(),
            turn: Arc::default(),
            live,
            advised: advised_renders(threads, ram_gb),
            exports: Default::default(),
        };
        if let Some(dir) = queue.setting(WORKSPACE).await? {
            // A drive that is not plugged in must not stop the program.
            if let Err(e) = queue.library.set_workspace(&dir) {
                tracing::warn!(folder = %dir, error = %e, "workspace not found, using the usual one");
            }
        }
        queue.wake();
        Ok(queue)
    }

    pub fn library(&self) -> &Library {
        &self.library
    }

    pub fn journal(&self) -> &Journal {
        &self.journal
    }

    pub(crate) fn tell_all(&self, message: LiveMessage) {
        let _ = self.live.send(message);
    }

    pub fn is_drawing(&self) -> bool {
        !self.running.lock().unwrap().is_empty()
    }

    /// Where the engine leaves the picture it has just drawn; there only while the render goes on.
    pub fn live_picture(&self, id: &str) -> Result<PathBuf, CoreError> {
        let known = self.running.lock().unwrap().contains_key(id);
        let file = self
            .library
            .places()
            .data
            .join("tmp")
            .join(id)
            .join(LIVE_PICTURE);
        (known && file.is_file())
            .then_some(file)
            .ok_or_else(|| CoreError::NotFound(format!("live picture of render {id}")))
    }

    pub fn watch(&self) -> broadcast::Receiver<LiveMessage> {
        self.live.subscribe()
    }

    pub(crate) async fn setting(&self, key: &str) -> Result<Option<String>, CoreError> {
        sqlx::query_scalar("SELECT value FROM settings WHERE key = ?")
            .bind(key)
            .fetch_optional(self.db.pool())
            .await
            .map_err(sql)
    }

    pub(crate) async fn keep_setting(&self, key: &str, value: &str) -> Result<(), CoreError> {
        sqlx::query("INSERT INTO settings(key, value) VALUES(?, ?) ON CONFLICT(key) DO UPDATE SET value = excluded.value")
            .bind(key)
            .bind(value)
            .execute(self.db.pool())
            .await
            .map_err(sql)?;
        Ok(())
    }

    /// Changes the workspace, and remembers it for the next start.
    pub async fn set_workspace(&self, path: &str) -> Result<FilmWorkspace, CoreError> {
        self.library.set_workspace(path)?;
        let now = self.library.workspace();
        self.keep_setting(WORKSPACE, &now.path).await?;
        Ok(now)
    }

    async fn limits(&self) -> Result<(bool, u8), CoreError> {
        let paused = self.setting("queue.paused").await?.as_deref() == Some("1");
        let max = self
            .setting("queue.max")
            .await?
            .and_then(|v| v.parse().ok())
            .filter(|n| (1..=MOST).contains(n))
            .unwrap_or(self.advised);
        Ok((paused, max))
    }

    pub async fn state(&self) -> Result<QueueState, CoreError> {
        let (paused, max_renders) = self.limits().await?;
        let rows = sqlx::query(
            "SELECT * FROM film_renders ORDER BY
               CASE status WHEN 'running' THEN 0 WHEN 'queued' THEN 1 ELSE 2 END,
               CASE WHEN status = 'queued' THEN -priority ELSE 0 END,
               CASE WHEN status IN ('running', 'queued') THEN created_at END,
               created_at DESC LIMIT ?",
        )
        .bind(SHOWN)
        .fetch_all(self.db.pool())
        .await
        .map_err(sql)?;
        Ok(QueueState {
            paused,
            max_renders,
            advised_renders: self.advised,
            renders: rows.iter().map(to_render).collect(),
        })
    }

    pub async fn change(&self, s: QueueSettings) -> Result<QueueState, CoreError> {
        if s.max_renders.is_some_and(|n| n > MOST) {
            return Err(CoreError::Validation(format!(
                "max_renders must be 0 to {MOST}"
            )));
        }
        if let Some(p) = s.paused {
            self.keep_setting("queue.paused", if p { "1" } else { "0" })
                .await?;
        }
        if let Some(n) = s.max_renders {
            self.keep_setting("queue.max", &n.to_string()).await?;
        }
        let state = self.state().await?;
        let _ = self.live.send(LiveMessage::Queue(state.clone()));
        self.wake();
        Ok(state)
    }

    pub async fn of_film(&self, film_id: &str) -> Result<Vec<Render>, CoreError> {
        let rows = sqlx::query(
            "SELECT * FROM film_renders WHERE film_id = ? ORDER BY created_at DESC LIMIT ?",
        )
        .bind(film_id)
        .bind(SHOWN)
        .fetch_all(self.db.pool())
        .await
        .map_err(sql)?;
        Ok(rows.iter().map(to_render).collect())
    }

    /// Persists a montage cut plan in the film folder before rendering.
    pub async fn apply_montage_cuts(
        &self,
        film_id: &str,
        timeline: &crate::montage::MontageTimeline,
    ) -> Result<PathBuf, CoreError> {
        let entry = self.library.entry(film_id).await?;
        crate::montage::save_montage_cuts(&entry.dir, timeline)
            .map_err(|e| CoreError::Internal(format!("montage cuts: {e}")))
    }

    async fn get(&self, id: &str) -> Result<Render, CoreError> {
        sqlx::query("SELECT * FROM film_renders WHERE id = ?")
            .bind(id)
            .fetch_optional(self.db.pool())
            .await
            .map_err(sql)?
            .map(|r| to_render(&r))
            .ok_or_else(|| CoreError::NotFound(format!("render {id}")))
    }

    pub async fn detail(&self, id: &str) -> Result<RenderDetail, CoreError> {
        let render = self.get(id).await?;
        let rows = sqlx::query(
            "SELECT at, step, detail FROM film_render_events WHERE render_id = ? ORDER BY rowid",
        )
        .bind(id)
        .fetch_all(self.db.pool())
        .await
        .map_err(sql)?;
        Ok(RenderDetail {
            render,
            events: rows
                .iter()
                .map(|r| RenderEvent {
                    at: r.get("at"),
                    step: r.get("step"),
                    detail: r.get("detail"),
                })
                .collect(),
        })
    }

    async fn note(&self, id: &str, step: &str, detail: Option<&str>) -> Result<(), CoreError> {
        sqlx::query(
            "INSERT INTO film_render_events(render_id, at, step, detail) VALUES(?, ?, ?, ?)",
        )
        .bind(id)
        .bind(now_utc_iso())
        .bind(step)
        .bind(detail)
        .execute(self.db.pool())
        .await
        .map_err(sql)?;
        Ok(())
    }

    async fn tell(&self, id: &str) -> Result<Render, CoreError> {
        let render = self.get(id).await?;
        let _ = self.live.send(LiveMessage::Render(render.clone()));
        Ok(render)
    }

    pub async fn add(&self, film_id: &str, ask: StartFilmRender) -> Result<Render, CoreError> {
        let profile = match ask.profile {
            Some(profile) => profile,
            None => self.preferences().await?.profile,
        };
        if !PROFILES.contains(&profile.as_str()) {
            return Err(CoreError::Validation(format!(
                "profile must be one of {}",
                PROFILES.join(", ")
            )));
        }
        let entry = self.library.entry(film_id).await?;
        let Some(film) = &entry.project else {
            return Err(CoreError::Validation(source::missing(&entry.dir)));
        };
        source::drawable(film)?;
        let id = new_id();
        let film_id = entry.film.id.as_str();
        sqlx::query("INSERT INTO film_renders(id, film_id, film_title, profile, priority, created_at) VALUES(?, ?, ?, ?, ?, ?)")
            .bind(&id)
            .bind(film_id)
            .bind(&entry.film.title)
            .bind(&profile)
            .bind(ask.priority.unwrap_or(0).clamp(-9, 9))
            .bind(now_utc_iso())
            .execute(self.db.pool())
            .await
            .map_err(sql)?;
        self.note(&id, "attente", None).await?;
        let render = self.tell(&id).await?;
        self.wake();
        Ok(render)
    }

    pub async fn cancel(&self, id: &str) -> Result<Render, CoreError> {
        let _turn = self.turn.lock().await;
        if let Some(r) = self.running.lock().unwrap().get(id) {
            let _ = r.stop.send(true);
        }
        let changed = sqlx::query("UPDATE film_renders SET status='cancelled', finished_at=? WHERE id=? AND status='queued'")
            .bind(now_utc_iso())
            .bind(id)
            .execute(self.db.pool())
            .await
            .map_err(sql)?;
        if changed.rows_affected() > 0 {
            self.note(id, "annule", None).await?;
        }
        self.tell(id).await
    }

    /// Stops everything before the program ends; the renders come back at the next start.
    pub async fn close(&self) {
        let _turn = self.turn.lock().await;
        for r in self.running.lock().unwrap().values() {
            let _ = r.stop.send(true);
        }
        for e in self.exports().iter().filter(|e| !e.finished()) {
            let _ = self.stop_export(&e.id);
        }
        let _ = sqlx::query("UPDATE film_renders SET status='queued', progress=0, step='attente', scene='' WHERE status='running'")
            .execute(self.db.pool())
            .await;
        for _ in 0..50 {
            if self.running.lock().unwrap().is_empty() {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
    }

    fn wake(&self) {
        let queue = self.clone();
        tokio::spawn(async move {
            if let Err(e) = queue.start_waiting().await {
                tracing::error!(error = %e, "film queue");
            }
        });
    }

    async fn start_waiting(&self) -> Result<(), CoreError> {
        let _turn = self.turn.lock().await;
        loop {
            let (paused, max) = self.limits().await?;
            if paused || self.running.lock().unwrap().len() >= max as usize {
                return Ok(());
            }
            let next: Option<String> = sqlx::query_scalar(
                "SELECT id FROM film_renders WHERE status='queued' ORDER BY priority DESC, created_at LIMIT 1",
            )
            .fetch_optional(self.db.pool())
            .await
            .map_err(sql)?;
            let Some(id) = next else { return Ok(()) };
            let (stop, stopped) = watch::channel(false);
            let slot = {
                let mut running = self.running.lock().unwrap();
                let slot = (0..)
                    .find(|s| running.values().all(|r| r.slot != *s))
                    .unwrap_or(0);
                running.insert(id.clone(), Running { stop, slot });
                slot
            };
            sqlx::query("UPDATE film_renders SET status='running', step='preparation', progress=2, started_at=? WHERE id=?")
                .bind(now_utc_iso())
                .bind(&id)
                .execute(self.db.pool())
                .await
                .map_err(sql)?;
            self.note(&id, "preparation", None).await?;
            self.tell(&id).await?;
            let queue = self.clone();
            tokio::spawn(async move { queue.run(id, slot, stopped).await });
        }
    }

    async fn run(self, id: String, slot: u16, stopped: watch::Receiver<bool>) {
        let end = self.draw(&id, slot, stopped).await;
        let (status, step, output, error) = match end {
            Ok(name) => (RenderStatus::Done, "termine", name, None),
            Err(e) if e == STOPPED => (RenderStatus::Cancelled, "annule", String::new(), None),
            Err(e) => (RenderStatus::Failed, "echec", String::new(), Some(e)),
        };
        // A render put back in the queue by `close` keeps its place.
        let ended = sqlx::query(
            "UPDATE film_renders SET status=?, step=?, output_name=?, error=?, finished_at=?,
               progress=CASE WHEN ?='done' THEN 100 ELSE progress END WHERE id=? AND status='running'",
        )
        .bind(status_name(&status))
        .bind(step)
        .bind(&output)
        .bind(&error)
        .bind(now_utc_iso())
        .bind(status_name(&status))
        .bind(&id)
        .execute(self.db.pool())
        .await
        .is_ok_and(|r| r.rows_affected() > 0);
        self.library.refresh();
        self.running.lock().unwrap().remove(&id);
        if ended {
            let _ = self.note(&id, step, error.as_deref()).await;
            let _ = self.tell(&id).await;
            self.wake();
        }
    }

    /// Draws in the data folder of the program: a video in `sorties` is always a finished one.
    async fn draw(
        &self,
        id: &str,
        slot: u16,
        mut stopped: watch::Receiver<bool>,
    ) -> Result<String, String> {
        let render = self.get(id).await.map_err(|e| e.to_string())?;
        let entry = self
            .library
            .entry(&render.film_id)
            .await
            .map_err(|e| e.to_string())?;
        let project = entry
            .project
            .as_deref()
            .ok_or_else(|| source::missing(&entry.dir))?;
        // Before the browser and the engine: a fault in the text is said at once.
        let project = Script::open(project)?.make(project)?;
        let places = self.library.places();
        let wanted = self.preferences().await.unwrap_or_default();
        let tmp = places.data.join("tmp").join(id);
        std::fs::create_dir_all(&tmp).map_err(|e| format!("dossier temporaire : {e}"))?;
        let _clean = Clean(tmp.clone());
        let draft = tmp.join("film.mp4");

        if places.browser().is_none() {
            let _ = self.note(id, "navigateur", None).await;
            let _ = sqlx::query("UPDATE film_renders SET step='navigateur' WHERE id=?")
                .bind(id)
                .execute(self.db.pool())
                .await;
            let _ = self.tell(id).await;
            tokio::select! {
                got = places.fetch_browser() => got?,
                _ = stopped.changed() => return Err(STOPPED.into()),
            }
        }
        let mut cmd = places.command("node");
        cmd.args(["--experimental-strip-types", "--no-warnings"]);
        if entry.film.engine == Some(FilmEngine::Voix) {
            cmd.args(["scripts/mde8.mjs", "render"])
                .arg(&project)
                .arg("--audio")
                .arg(narration(&entry.dir)?)
                .arg("--out")
                .arg(&draft);
        } else {
            cmd.args(["scripts/render-artistique.mjs", "--spec"])
                .arg(&project)
                .arg("--out")
                .arg(&draft)
                .arg("--cache-dir")
                .arg(places.data.join("cache/scenes-web"))
                .args(["--max-cache-mb", &(wanted.cache_gb * 1024).to_string()])
                .args(["--port", &(9331 + slot * 10).to_string()]);
        }
        cmd.env("MDE_LIVE_PICTURE", tmp.join(LIVE_PICTURE)).env(
            "MDE_POWER",
            match wanted.power {
                Power::Discret => "discret",
                Power::Normal => "normal",
                Power::Maximum => "maximum",
            },
        );
        cmd.args(["--profile", &render.profile])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = cmd
            .spawn()
            .map_err(|e| format!("Node ne démarre pas : {e}"))?;
        let pid = child.id();
        let mut lines = BufReader::new(child.stderr.take().ok_or("sortie du moteur")?).lines();
        let mut out = child.stdout.take().ok_or("sortie du moteur")?;
        let answer = tokio::spawn(async move {
            let mut text = Vec::new();
            let _ = out.read_to_end(&mut text).await;
            String::from_utf8_lossy(&text).into_owned()
        });

        let mut said: VecDeque<String> = VecDeque::new();
        let mut before = ("preparation", 2);
        let (mut images, mut since, mut drawing) = (0, None, 0);
        loop {
            let line = tokio::select! {
                l = lines.next_line() => l,
                _ = stopped.changed() => {
                    end_family(pid).await;
                    let _ = child.wait().await;
                    return Err(STOPPED.into());
                }
            };
            let line = match line {
                Ok(Some(l)) => l,
                Ok(None) => break,
                Err(_) => continue,
            };
            if let Some((step, key)) = read_scene(line.trim()) {
                let _ = self.note(id, step, Some(key)).await;
                if step == "scene" {
                    let _ = sqlx::query("UPDATE film_renders SET scene=? WHERE id=?")
                        .bind(key)
                        .bind(id)
                        .execute(self.db.pool())
                        .await;
                }
                let _ = self.tell(id).await;
                continue;
            }
            if let Some(total) = images_in_all(line.trim()) {
                images = total;
            }
            match read_progress(line.trim()) {
                Some(now) if now != before => {
                    if now.0 != before.0 {
                        match now.0 {
                            "images" => since = Some(std::time::Instant::now()),
                            _ => drawing = since.map_or(0, |t| t.elapsed().as_millis() as u64),
                        }
                        let _ = self.note(id, now.0, None).await;
                    }
                    before = now;
                    let _ = sqlx::query("UPDATE film_renders SET step=?, progress=? WHERE id=? AND status='running'")
                        .bind(now.0)
                        .bind(now.1)
                        .bind(id)
                        .execute(self.db.pool())
                        .await;
                    let _ = self.tell(id).await;
                }
                Some(_) => {}
                None => {
                    said.push_back(line);
                    if said.len() > 14 {
                        said.pop_front();
                    }
                }
            }
        }
        let status = child.wait().await.map_err(|e| format!("moteur : {e}"))?;
        let answer = answer.await.unwrap_or_default();
        if !status.success() || !draft.is_file() {
            let words = Vec::from(said).join("\n");
            let words = if words.trim().is_empty() {
                answer
            } else {
                words
            };
            return Err(words.trim().chars().take(1500).collect());
        }
        let out = next_output(&entry);
        std::fs::create_dir_all(entry.dir.join("sorties"))
            .map_err(|e| format!("dossier sorties : {e}"))?;
        put_away(&draft, &out).map_err(|e| format!("ranger la vidéo : {e}"))?;
        let bytes = std::fs::metadata(&out).map_or(0, |m| m.len());
        // For the journal of the use: measures, never the film.
        tracing::info!(
            target: "mesure",
            duration_ms = drawing,
            drawing_ms = drawing,
            images,
            frames_rendered = images,
            bytes,
            output_bytes = bytes,
            "video"
        );
        let subtitles = draft.with_extension("srt");
        if subtitles.is_file() {
            put_away(&subtitles, &out.with_extension("srt"))
                .map_err(|e| format!("ranger les sous-titres : {e}"))?;
        }
        Ok(out
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::places::Places;

    #[test]
    fn progress_lines_are_read_and_other_words_are_kept() {
        assert_eq!(read_progress("image 50/100"), Some(("images", 48)));
        assert_eq!(
            read_progress("segment 9/9 (déjà fait)"),
            Some(("images", 92))
        );
        assert_eq!(read_progress("etape montage"), Some(("montage", 93)));
        assert_eq!(read_progress("image introuvable : a/b.jpg"), None);
        assert_eq!(images_in_all("image 50/100"), Some(100));
        assert_eq!(images_in_all("image introuvable : a/b.jpg"), None);
        assert_eq!(
            read_scene("scene-prete le port"),
            Some(("scene-prete", "le port"))
        );
        assert_eq!(read_scene("scene introuvable").map(|s| s.0), Some("scene"));
        assert_eq!(read_scene("scenes 3"), None);
    }

    #[test]
    fn a_small_computer_draws_one_film_at_a_time() {
        assert_eq!(advised_renders(4, 7.9), 1);
        assert_eq!(advised_renders(8, 16.0), 2);
        assert_eq!(advised_renders(32, 64.0), 3);
    }

    /// The engine is replaced by a tiny script: the queue is what is tested here.
    async fn queue_with(script: &str) -> (RenderQueue, PathBuf, Database) {
        let root = std::env::temp_dir().join(format!("file {}", new_id()));
        std::fs::create_dir_all(root.join("moteur/scripts")).unwrap();
        std::fs::write(root.join("moteur/scripts/mde8.mjs"), "").unwrap();
        std::fs::write(root.join("moteur/scripts/render-artistique.mjs"), script).unwrap();
        for n in ["un", "deux"] {
            std::fs::create_dir_all(root.join("films").join(n)).unwrap();
            std::fs::write(
                root.join("films").join(n).join("film.mdsl"),
                format!("mde 5\ntitle {n}\nscene a 1s\n"),
            )
            .unwrap();
        }
        // As after a first start: the browser is already there.
        std::fs::create_dir_all(root.join("donnees/navigateur")).unwrap();
        std::fs::write(root.join("donnees/navigateur/chemin.txt"), "chrome").unwrap();
        std::fs::write(root.join("donnees/navigateur/chrome"), "").unwrap();
        let places = Places::find(
            &root.join("MotionStudio"),
            Some(root.join("donnees")),
            Some(root.join("films")),
        );
        let db = Database::connect_in_memory().await.unwrap();
        let queue = RenderQueue::open(db.clone(), Library::new(Arc::new(places)))
            .await
            .unwrap();
        (queue, root, db)
    }

    async fn wait_for(queue: &RenderQueue, id: &str, status: RenderStatus) -> Render {
        for _ in 0..150 {
            let r = queue.get(id).await.unwrap();
            if r.status == status {
                return r;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        panic!("{:?}", queue.detail(id).await);
    }

    #[tokio::test]
    async fn two_films_asked_together_both_finish() {
        let (queue, root, _db) = queue_with(
            "import fs from 'node:fs'; const a = process.argv; process.stderr.write('scene un\\nimage 1/2\\nscene-prete un\\n'); fs.writeFileSync(a[a.indexOf('--out') + 1], 'film');",
        )
        .await;
        let films = queue.library().list().await.unwrap();
        let ask = StartFilmRender {
            profile: None,
            priority: None,
        };
        let a = queue.add(&films[0].id, ask.clone()).await.unwrap();
        let b = queue.add(&films[1].id, ask).await.unwrap();
        for id in [&a.id, &b.id] {
            let r = wait_for(&queue, id, RenderStatus::Done).await;
            assert_eq!((r.output_name.as_str(), r.progress), ("v01.mp4", 100));
        }
        assert_eq!(queue.library().list().await.unwrap()[0].videos.len(), 1);
        let steps = queue.detail(&a.id).await.unwrap().events;
        let ready: Vec<_> = steps.iter().filter(|e| e.step == "scene-prete").collect();
        assert_eq!(ready[0].detail.as_deref(), Some("un"));
        assert!(queue.live_picture(&a.id).is_err());

        // What a person says of the video stays with the project.
        let say = AddRemark {
            at_sec: Some(1.5),
            x: Some(1.4),
            y: Some(0.5),
            scene: None,
            video: Some("v01.mp4".into()),
            text: " trop sombre ".into(),
        };
        let film = &films[0].id;
        let told = queue.add_remark(film, say.clone()).await.unwrap();
        assert_eq!((told.text.as_str(), told.x), ("trop sombre", Some(1.0)));
        let answer = ChangeRemark {
            done: Some(true),
            answer: Some("lampe plus forte".into()),
        };
        queue.change_remark(film, &told.id, answer).await.unwrap();
        let kept = queue.library().detail(film, vec![]).await.unwrap().remarks;
        assert_eq!((kept.len(), kept[0].done), (1, true));
        let silent = AddRemark {
            text: " ".into(),
            ..say
        };
        assert!(queue.add_remark(film, silent).await.is_err());
        queue.remove_remark(film, &told.id).await.unwrap();
        assert!(queue.remove_remark(film, &told.id).await.is_err());

        // One choice changes, the others stay.
        let only = |ask: &str| serde_json::from_str::<ChangePreferences>(ask).unwrap();
        let now = queue
            .change_preferences(only(r#"{"language":"en"}"#))
            .await
            .unwrap();
        assert_eq!((now.language.as_str(), now.cache_gb), ("en", 4));
        queue
            .change_preferences(only(r#"{"profile":"draft"}"#))
            .await
            .unwrap();
        assert_eq!(queue.preferences().await.unwrap().language, "en");
        assert!(queue
            .change_preferences(only(r#"{"language":"xx"}"#))
            .await
            .is_err());
        assert!(queue.clear_cache().await.is_ok());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[tokio::test]
    async fn a_failure_says_why_and_a_render_can_be_paused_stopped_and_resumed() {
        let (queue, root, db) =
            queue_with("console.error('police absente'); process.exit(1);").await;
        let film = queue.library().list().await.unwrap()[0].id.clone();
        let ask = StartFilmRender {
            profile: Some("draft".into()),
            priority: None,
        };
        let r = queue.add(&film, ask.clone()).await.unwrap();
        let r = wait_for(&queue, &r.id, RenderStatus::Failed).await;
        assert_eq!(r.error.as_deref(), Some("police absente"));

        std::fs::write(
            root.join("moteur/scripts/render-artistique.mjs"),
            "setTimeout(() => {}, 60000);",
        )
        .unwrap();
        queue
            .change(QueueSettings {
                paused: Some(true),
                max_renders: None,
            })
            .await
            .unwrap();
        let slow = queue.add(&film, ask).await.unwrap();
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        assert_eq!(
            queue.get(&slow.id).await.unwrap().status,
            RenderStatus::Queued
        );
        queue
            .change(QueueSettings {
                paused: Some(false),
                max_renders: None,
            })
            .await
            .unwrap();
        wait_for(&queue, &slow.id, RenderStatus::Running).await;

        // The program stops: the render goes back in the queue, and another start takes it again.
        queue.close().await;
        assert_eq!(
            queue.get(&slow.id).await.unwrap().status,
            RenderStatus::Queued
        );
        let again = RenderQueue::open(db, queue.library().clone())
            .await
            .unwrap();
        wait_for(&again, &slow.id, RenderStatus::Running).await;
        again.cancel(&slow.id).await.unwrap();
        wait_for(&again, &slow.id, RenderStatus::Cancelled).await;
        std::fs::remove_dir_all(&root).unwrap();
    }
}

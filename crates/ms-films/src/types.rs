//! What the portal receives. The TypeScript twins are written by `cargo test` (ts-rs):
//! the portal cannot drift from this file.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

macro_rules! portal_types {
    ($($item:item)*) => {
        $(
            #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
            #[ts(export, export_to = "../../../portail/src/services/api/types/")]
            $item
        )*
    };
}

portal_types! {
    /// The engine that draws a film.
    #[serde(rename_all = "lowercase")]
    pub enum FilmEngine { Page, Voix }

    pub struct FilmVideo {
        pub index: usize,
        pub name: String,
        #[ts(type = "number")]
        pub size_bytes: u64,
        #[ts(type = "number")]
        pub updated_ms: u64,
    }

    pub struct Film {
        pub id: String,
        pub title: String,
        /// Folder of the film, from the library folder that holds it.
        pub folder: String,
        pub engine: Option<FilmEngine>,
        /// False when only a video is left: it can be watched, not rendered again.
        pub can_render: bool,
        pub scene_count: usize,
        /// Known once the pictures of the film have been drawn.
        pub duration_sec: Option<f64>,
        #[ts(type = "number")]
        pub updated_ms: u64,
        /// Newest first.
        pub videos: Vec<FilmVideo>,
    }

    pub struct FilmScene {
        pub key: String,
        pub title: String,
        pub start_sec: Option<f64>,
        pub duration_sec: Option<f64>,
    }

    pub struct FilmFile {
        pub path: String,
        pub is_dir: bool,
        #[ts(type = "number")]
        pub size_bytes: u64,
    }

    pub struct FilmDetail {
        pub film: Film,
        /// Full path on this computer.
        pub path: String,
        pub scenes: Vec<FilmScene>,
        pub files: Vec<FilmFile>,
        /// True when the folder holds more files than the list.
        pub files_cut: bool,
        pub renders: Vec<Render>,
    }

    #[serde(rename_all = "lowercase")]
    pub enum RenderStatus { Queued, Running, Done, Failed, Cancelled }

    pub struct Render {
        pub id: String,
        pub film_id: String,
        pub film_title: String,
        pub profile: String,
        pub status: RenderStatus,
        pub priority: i32,
        pub progress: u8,
        /// Code of the current step: `attente`, `navigateur`, `preparation`, `images`, `montage`, `termine`.
        pub step: String,
        pub output_name: String,
        /// Words of the engine, for the person who must fix the film.
        pub error: Option<String>,
        pub created_at: String,
        pub started_at: Option<String>,
        pub finished_at: Option<String>,
    }

    pub struct RenderEvent {
        pub at: String,
        pub step: String,
        pub detail: Option<String>,
    }

    pub struct RenderDetail {
        pub render: Render,
        pub events: Vec<RenderEvent>,
    }

    pub struct QueueState {
        pub paused: bool,
        pub max_renders: u8,
        /// Computed for this computer; `max_renders` follows it until it is set by hand.
        pub advised_renders: u8,
        pub renders: Vec<Render>,
    }

    pub struct Tool {
        /// `node`, `ffmpeg` or `navigateur`.
        pub name: String,
        pub version: Option<String>,
        pub path: Option<String>,
    }

    pub struct SystemState {
        pub version: String,
        pub portable: bool,
        pub tools: Vec<Tool>,
        /// Database, caches and drafts of the program.
        pub data_folder: String,
        /// Folder of the engine, where the AI server is started from.
        pub engine_folder: String,
        pub ready: bool,
    }

    pub struct Load {
        pub cpu_pct: f32,
        #[ts(type = "number")]
        pub ram_used_mb: u64,
        #[ts(type = "number")]
        pub ram_total_mb: u64,
    }

    /// What the WebSocket sends.
    /// One at a time on the line: its size in memory does not matter.
    #[allow(clippy::large_enum_variant)]
    #[serde(tag = "type", content = "data", rename_all = "lowercase")]
    pub enum LiveMessage { Metrics(Load), Render(Render), Queue(QueueState) }

    /// The folder that holds the projects: one project is one folder.
    pub struct FilmWorkspace {
        pub path: String,
        /// Folders whose films are shown too.
        pub others: Vec<String>,
    }

    pub struct ChangeWorkspace {
        pub path: String,
    }

    pub struct CreateFilm {
        pub title: String,
        /// What the person wants, in their words; kept in `VISION.md`.
        pub idea: Option<String>,
    }

    pub struct CreatedFilm {
        pub id: String,
        pub path: String,
    }

    pub struct StartFilmRender {
        /// `draft`, `preview` or `production`.
        pub profile: Option<String>,
        pub priority: Option<i32>,
    }

    pub struct QueueSettings {
        pub paused: Option<bool>,
        /// 0 goes back to the advised number.
        pub max_renders: Option<u8>,
    }
}

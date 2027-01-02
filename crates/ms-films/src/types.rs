//! What the window, the local API and the AIs receive.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

macro_rules! formes {
    ($($item:item)*) => {
        $(
            #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
            $item
        )*
    };
}

formes! {
    /// The engine that draws a film.
    #[serde(rename_all = "lowercase")]
    pub enum FilmEngine { Page, Voix }

    pub struct FilmVideo {
        pub index: usize,
        pub name: String,
        pub size_bytes: u64,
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
        pub remarks: Vec<Remark>,
    }

    /// A moment of a video, a place in its picture, and what the person thinks of it.
    pub struct Remark {
        pub id: String,
        /// Second of the video; absent for a word on the whole.
        pub at_sec: Option<f64>,
        /// From 0 at the left to 1 at the right.
        pub x: Option<f64>,
        /// From 0 at the top to 1 at the bottom.
        pub y: Option<f64>,
        /// Key of the scene.
        pub scene: Option<String>,
        /// Name of the video that was watched.
        pub video: Option<String>,
        pub text: String,
        /// What the AI did about it.
        pub answer: Option<String>,
        pub done: bool,
        pub created_at: String,
    }

    pub struct AddRemark {
        pub at_sec: Option<f64>,
        pub x: Option<f64>,
        pub y: Option<f64>,
        pub scene: Option<String>,
        pub video: Option<String>,
        pub text: String,
    }

    pub struct ChangeRemark {
        pub done: Option<bool>,
        pub answer: Option<String>,
    }

    /// One step of the AI: the tool it used, on what, and what it found.
    pub struct Activity {
        pub id: i64,
        pub ms: u64,
        /// Program the AI works from, as it names itself.
        pub client: String,
        pub tool: String,
        pub film_id: Option<String>,
        pub words: String,
        /// Items of the atelier it touched, the closest first.
        pub items: Vec<String>,
        pub ok: bool,
    }

    pub struct AddActivity {
        pub client: Option<String>,
        pub tool: String,
        /// Id of the project, or full path of its folder.
        pub project: Option<String>,
        pub words: Option<String>,
        pub items: Option<Vec<String>>,
        pub ok: Option<bool>,
    }

    /// How much of the computer a render may take.
    #[derive(Copy)]
    #[serde(rename_all = "lowercase")]
    pub enum Power { Discret, Normal, Maximum }

    pub struct Preferences {
        /// `fr` or `en`.
        pub language: String,
        pub power: Power,
        /// Quality used when none is asked.
        pub profile: String,
        /// Room left to the scenes already drawn.
        pub cache_gb: u32,
        /// Opens the window when the program starts. The name is older than the window.
        pub open_portal: bool,
        /// The AI looks at smaller pictures and groups its corrections.
        pub ai_saving: bool,
    }

    /// What is absent stays as it is.
    pub struct ChangePreferences {
        pub language: Option<String>,
        pub power: Option<Power>,
        pub profile: Option<String>,
        pub cache_gb: Option<u32>,
        pub open_portal: Option<bool>,
        pub ai_saving: Option<bool>,
    }

    pub struct CacheState {
        pub bytes: u64,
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
        /// Key of the scene being drawn.
        pub scene: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub frame_index: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub avg_ms_per_frame: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub eta_sec: Option<u32>,
        pub output_name: String,
        /// Words of the engine, for the person who must fix the film.
        pub error: Option<String>,
        pub created_at: String,
        pub started_at: Option<String>,
        pub finished_at: Option<String>,
    }

    #[derive(Copy, Eq)]
    #[serde(rename_all = "lowercase")]
    pub enum ExportKind { Gif, Mp4, Projet }

    pub struct StartExport {
        /// `gif`, `mp4`, or `projet`: the whole project in one file.
        pub kind: ExportKind,
        /// Name in `sorties/`. The newest by default.
        pub video: Option<String>,
        /// Of a GIF: 800 by default, never wider than the video.
        pub width: Option<u32>,
        /// Of a GIF: 15 by default.
        pub fps: Option<u32>,
        /// Of an MP4: the size it must fit in. Without it, the video is copied as it is.
        pub megabytes: Option<f64>,
    }

    pub struct Export {
        pub id: String,
        pub film_id: String,
        pub kind: ExportKind,
        pub status: RenderStatus,
        pub progress: u8,
        /// Full path of the file, once it is made. In `partage/` of the project.
        pub output: String,
        pub size_bytes: u64,
        pub error: Option<String>,
        pub created_at: String,
    }

    /// What to read in a still picture. Places go from 0 to 1, areas are `[x, y, width, height]`.
    #[derive(Default)]
    #[serde(default)]
    pub struct StudyPicture {
        /// In the project: `medias/portrait.jpg`.
        pub path: String,
        /// Of the folder that receives everything. That of the picture by default.
        pub name: Option<String>,
        /// All of the subject is in there; the rest is behind it.
        pub subject: Option<[f32; 4]>,
        /// Points that are on the subject for sure, and points that are not.
        pub keep: Vec<[f32; 2]>,
        pub leave: Vec<[f32; 2]>,
        /// Nothing may cover it.
        pub face: Option<[f32; 4]>,
        pub joints: BTreeMap<String, [f32; 2]>,
        /// For a subject that is not a person: which joints hold together.
        pub bones: Vec<[String; 2]>,
        pub features: Vec<Feature>,
        /// 6 by default.
        pub colors: Option<u8>,
        /// `image` or `subject`.
        pub palette_of: Option<String>,
    }

    pub struct Feature {
        pub name: String,
        pub area: [f32; 4],
        /// The detail alone, enlarged.
        pub file: Option<String>,
    }

    pub struct Swatch {
        pub hex: String,
        pub percent: f32,
        /// A place that has this colour.
        pub at: [f32; 2],
    }

    pub struct Mesh {
        pub points: Vec<[f32; 2]>,
        /// Places in `points`.
        pub triangles: Vec<[usize; 3]>,
    }

    pub struct Angle {
        pub joint: String,
        pub degrees: f32,
    }

    pub struct Skeleton {
        pub joints: BTreeMap<String, [f32; 2]>,
        pub bones: Vec<[String; 2]>,
        pub angles: Vec<Angle>,
    }

    /// Room for a panel. `busy`: 0 is bare.
    pub struct Quiet {
        pub area: [f32; 4],
        pub busy: f32,
    }

    /// Kept as `etude.json` beside `sujet.png`, `silhouette.png`, `traits.png`, `fond.png` and `reperes.jpg`.
    pub struct PictureStudy {
        /// In the project: `medias/portrait`.
        pub folder: String,
        pub width: u32,
        pub height: u32,
        pub subject: [f32; 4],
        /// Share of the picture the subject takes.
        pub covers: f32,
        /// The largest first.
        pub outlines: Vec<Vec<[f32; 2]>>,
        pub mesh: Mesh,
        pub skeleton: Option<Skeleton>,
        /// The most present first.
        pub palette: Vec<Swatch>,
        pub features: Vec<Feature>,
        pub face: Option<[f32; 4]>,
        pub quiet: Vec<Quiet>,
        /// What to know before using it.
        pub said: Vec<String>,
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
        /// Folder of the engine at the last start, when it was another one: an AI connected then no longer finds it.
        pub moved_from: Option<String>,
        pub ready: bool,
    }

    pub struct Load {
        pub cpu_pct: f32,
        pub ram_used_mb: u64,
        pub ram_total_mb: u64,
    }

    /// What the WebSocket sends.
    /// One at a time on the line: its size in memory does not matter.
    #[allow(clippy::large_enum_variant)]
    #[serde(tag = "type", content = "data", rename_all = "lowercase")]
    pub enum LiveMessage {
        Metrics(Load),
        Render(Render),
        Queue(QueueState),
        Activity(Activity),
        /// Id of the project whose remarks changed.
        Remarks(String),
        /// Id of the project an AI wants on screen.
        Open(String),
        Preferences(Preferences),
        Export(Export),
    }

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

    #[derive(Copy, Eq)]
    #[serde(rename_all = "lowercase")]
    pub enum AtelierKind { Composant, Script, Skill, Son, Image, Style, Lecon, Modele }

    #[derive(Copy, Eq)]
    #[serde(rename_all = "lowercase")]
    /// `candidat`: seen in a project, nobody has made it general yet.
    pub enum AtelierState { Candidat, Essai, Valide, Archive }

    /// One thing kept from a project for the next ones.
    pub struct AtelierCard {
        pub id: String,
        pub kind: AtelierKind,
        pub name: String,
        /// What it does and when to use it.
        pub summary: String,
        /// The same in English, when its note says them.
        pub name_en: Option<String>,
        pub summary_en: Option<String>,
        pub conditions_en: Option<String>,
        pub limits_en: Option<String>,
        pub proof_en: Option<String>,
        pub words: Vec<String>,
        pub state: AtelierState,
        pub version: u32,
        /// Items copied with it.
        pub needs: Vec<String>,
        pub links: Vec<String>,
        pub linked_by: Vec<String>,
        pub uses: u32,
        pub good: u32,
        pub bad: u32,
        pub last_ms: u64,
        /// 1 serves now, 0 is forgotten.
        pub life: f64,
        /// A component set from the JSON of a film, without code to write.
        pub adjustable: bool,
        pub licence: Option<String>,
        pub origin: Option<String>,
        /// When to use it, and when not to.
        pub conditions: Option<String>,
        pub limits: Option<String>,
        /// What was seen or measured: without it, nothing is called trusted.
        pub proof: Option<String>,
        /// Comes with the program: it was not learnt here.
        pub given: bool,
        /// Projects where it was born or served.
        pub films: Vec<String>,
        /// The file that shows it best, in its folder: its picture, its sound, else its code.
        pub show: Option<String>,
        /// Colours of a style, by role: `fond`, `texte`, `accent`…
        pub colours: BTreeMap<String, String>,
    }

    /// A project as the memory sees it.
    pub struct AtelierFilm {
        pub id: String,
        pub title: String,
        pub updated_ms: u64,
        pub has_video: bool,
        /// Written by hand for it.
        pub made: Vec<String>,
        /// Taken from elsewhere, and really shown.
        pub used: Vec<String>,
    }

    /// Two items that served together. The more often, the stronger.
    pub struct AtelierBond {
        pub a: String,
        pub b: String,
        pub force: f64,
    }

    /// Looked for, and still not found.
    pub struct AtelierGap {
        pub words: String,
        pub ms: u64,
        pub times: u32,
    }

    pub struct AtelierView {
        pub path: String,
        pub cards: Vec<AtelierCard>,
        pub films: Vec<AtelierFilm>,
        pub bonds: Vec<AtelierBond>,
        pub gaps: Vec<AtelierGap>,
    }

    pub struct AtelierFound {
        pub card: AtelierCard,
        pub score: f64,
        pub why: String,
    }

    pub struct AtelierEvent {
        pub ms: u64,
        pub act: String,
        pub project: Option<String>,
        pub note: Option<String>,
    }

    pub struct AtelierItem {
        pub card: AtelierCard,
        pub path: String,
        pub body: String,
        /// What a component accepts, from its `reglages.json`.
        pub settings: Option<serde_json::Value>,
        pub files: Vec<String>,
        pub history: Vec<AtelierEvent>,
    }

    pub struct AtelierFile {
        pub path: String,
        /// The text of the file, or
        pub content: Option<String>,
        /// the full path of a file of a project, to copy.
        pub from: Option<String>,
    }

    pub struct SaveAtelier {
        /// Given: a new version of this item.
        pub id: Option<String>,
        pub kind: AtelierKind,
        pub name: String,
        pub summary: String,
        #[serde(default)]
        pub words: Vec<String>,
        #[serde(default)]
        pub needs: Vec<String>,
        #[serde(default)]
        pub body: String,
        #[serde(default)]
        pub files: Vec<AtelierFile>,
        pub licence: Option<String>,
        pub origin: Option<String>,
        pub project: Option<String>,
        /// When to use it, and when not to.
        pub conditions: Option<String>,
        pub limits: Option<String>,
        /// What was seen or measured: without it, nothing is called trusted.
        pub proof: Option<String>,
    }

    pub struct AtelierSaved {
        pub id: String,
        pub path: String,
        pub version: u32,
        /// Items that say nearly the same: link them, or make one better instead.
        pub near: Vec<String>,
    }

    pub struct TakeAtelier {
        /// Id of the project.
        pub project: String,
    }

    pub struct AtelierCopy {
        pub id: String,
        pub version: u32,
        /// From the project folder.
        pub files: Vec<String>,
        /// What a component accepts in `props`.
        pub settings: Option<serde_json::Value>,
        /// The project had its own copy: it was left as it is.
        pub already_there: bool,
    }

    pub struct AtelierTaken {
        pub project: String,
        pub items: Vec<AtelierCopy>,
    }

    pub struct AtelierFeedback {
        pub good: bool,
        pub note: Option<String>,
        pub project: Option<String>,
    }

    pub struct ArchiveAtelier {
        pub archive: bool,
        pub note: Option<String>,
    }

    pub struct AtelierAdvice {
        pub ids: Vec<String>,
        pub problem: String,
        pub advice: String,
    }
}

impl AtelierKind {
    pub const ALL: [Self; 8] = [
        Self::Composant,
        Self::Script,
        Self::Skill,
        Self::Son,
        Self::Image,
        Self::Style,
        Self::Lecon,
        Self::Modele,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Composant => "composant",
            Self::Script => "script",
            Self::Skill => "skill",
            Self::Son => "son",
            Self::Image => "image",
            Self::Style => "style",
            Self::Lecon => "lecon",
            Self::Modele => "modele",
        }
    }
    pub fn folder(self) -> String {
        format!("{}s", self.name())
    }
}

impl AtelierState {
    pub fn name(self) -> &'static str {
        match self {
            Self::Candidat => "candidat",
            Self::Essai => "essai",
            Self::Valide => "valide",
            Self::Archive => "archive",
        }
    }
    pub fn from_name(name: Option<&str>) -> Self {
        match name {
            Some("valide") => Self::Valide,
            Some("archive") => Self::Archive,
            _ => Self::Essai,
        }
    }
}

impl Export {
    pub fn finished(&self) -> bool {
        !matches!(self.status, RenderStatus::Queued | RenderStatus::Running)
    }
}

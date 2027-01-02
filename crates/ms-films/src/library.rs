//! Finds the films: a folder that holds an MDE project, or videos an earlier project left.

use crate::places::Places;
use crate::source::{self, Script};
use crate::types::*;
use ms_core::CoreError;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant, UNIX_EPOCH};

const DEPTH: usize = 4;
const MAX_FILES: usize = 400;
/// Folders that hold the material of a film, never another film.
const MATERIAL: [&str; 15] = [
    "atelier",
    "node_modules",
    "tmp",
    "media",
    "medias",
    "sources",
    "assets",
    "audio",
    "voix",
    "donnees",
    "data",
    "cache",
    "preview",
    "previews",
    "clips",
];
/// The idea of a project, written before its film exists.
const VISION: &str = "VISION.md";
const OUTPUTS: [&str; 3] = ["sorties", "renders", "output"];

/// A film and the paths the browser never sees.
#[derive(Debug, Clone)]
pub struct Entry {
    pub film: Film,
    pub dir: PathBuf,
    pub project: Option<PathBuf>,
    pub videos: Vec<PathBuf>,
}

pub(crate) type Scan = Arc<Vec<Entry>>;

#[derive(Clone)]
pub struct Library {
    places: Arc<Places>,
    workspace: Arc<Mutex<PathBuf>>,
    last: Arc<Mutex<Option<(Instant, Scan)>>>,
    /// Length of videos already measured, by picture key.
    pub(crate) lengths: Arc<Mutex<HashMap<String, f64>>>,
}

fn stamp(p: &Path) -> (u64, u64) {
    let Ok(m) = p.metadata() else { return (0, 0) };
    let ms = m
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_millis() as u64);
    (m.len(), ms)
}

fn short_hash(text: &str) -> String {
    hex::encode(Sha256::digest(text.as_bytes()))[..16].to_string()
}

/// When a film was last written: its film.mdsl, or a drawing beside it. A film can change without its film.mdsl.
pub fn written(film: &Path) -> Option<std::time::SystemTime> {
    const DRAWN: [&str; 10] = [
        "mdsl", "tsx", "ts", "jsx", "js", "css", "html", "wgsl", "glsl", "json",
    ];
    // What the program makes itself, or what is not a drawing.
    const ASIDE: [&str; 7] = [
        "tmp",
        "sorties",
        "partage",
        "medias",
        "voix",
        "atelier",
        "node_modules",
    ];
    fn newest(dir: &Path, deep: u8) -> Option<std::time::SystemTime> {
        let all = std::fs::read_dir(dir).ok()?.flatten();
        all.filter_map(|e| {
            let (path, m) = (e.path(), e.metadata().ok()?);
            if m.is_dir() {
                let name = e.file_name();
                let aside = ASIDE.iter().any(|a| name == *a);
                return if aside || deep == 0 {
                    None
                } else {
                    newest(&path, deep - 1)
                };
            }
            // Made from the film: it comes after it.
            if source::is_made(&name_of(&path)) {
                return None;
            }
            let kind = path.extension()?.to_str()?;
            DRAWN.contains(&kind).then(|| m.modified().ok())?
        })
        .max()
    }
    let own = film.metadata().ok()?.modified().ok();
    own.max(film.parent().and_then(|d| newest(d, 2)))
}

/// The id of the project of this folder.
pub fn id_of(dir: &Path) -> String {
    short_hash(&dir.to_string_lossy())
}

/// Copies a file of the person in `medias/` of a project, under a plain name that takes the place of no other.
pub fn bring(dir: &Path, file: &Path) -> std::io::Result<PathBuf> {
    let folder = dir.join("medias");
    if file.parent() == Some(folder.as_path()) {
        return Ok(file.to_owned());
    }
    std::fs::create_dir_all(&folder)?;
    let ext = file.extension().unwrap_or_default().to_string_lossy();
    let name = ms_core::slugify(&file.file_stem().unwrap_or_default().to_string_lossy());
    let name = if name.is_empty() {
        "fichier".into()
    } else {
        name
    };
    let place = (1..)
        .map(|k| match k {
            1 => folder.join(format!("{name}.{}", ext.to_lowercase())),
            k => folder.join(format!("{name}-{k}.{}", ext.to_lowercase())),
        })
        .find(|p| !p.exists())
        .unwrap_or_default();
    std::fs::copy(file, &place)?;
    Ok(place)
}

/// Changes with the file: an old picture is never shown for a new video.
pub fn picture_key(video: &Path) -> String {
    let (size, ms) = stamp(video);
    short_hash(&format!("{}|{size}|{ms}", video.display()))
}

fn has_ext(p: &Path, ext: &str) -> bool {
    p.extension().is_some_and(|e| e.eq_ignore_ascii_case(ext))
}

/// What a film gives, and whether it reads without a fault.
type Read = (Value, bool);
type Known = HashMap<PathBuf, ((u64, u64), (u64, u64), Arc<Read>)>;

/// Compiled once for each version of its text: the list of the films is read every few seconds.
fn read_project(p: &Path) -> Option<Arc<Read>> {
    static KNOWN: LazyLock<Mutex<Known>> = LazyLock::new(Mutex::default);
    // The second one changes when a file the film includes has changed it.
    let now = (stamp(p), stamp(&source::made_file(p)));
    if let Some((a, b, read)) = KNOWN.lock().unwrap().get(p) {
        if (*a, *b) == now {
            return Some(read.clone());
        }
    }
    let s = Script::open(p).ok()?;
    let read = Arc::new((s.film, s.faults.is_empty()));
    let mut known = KNOWN.lock().unwrap();
    known.insert(p.into(), (now.0, now.1, read.clone()));
    Some(read)
}

/// The film of a folder: film.mdsl, or else the first file of the language that has scenes.
fn project_of(files: &[PathBuf]) -> Option<(PathBuf, Arc<Read>)> {
    let mut all: Vec<&PathBuf> = files
        .iter()
        .filter(|p| source::is_film(p) && stamp(p).0 < 20_000_000)
        .collect();
    all.sort_by_key(|p| {
        let n = name_of(p);
        (n != source::FILM, n.contains("pilot"), n)
    });
    all.into_iter().find_map(|p| {
        let v = read_project(p)?;
        let film = name_of(p) == source::FILM || !scenes_of(&v.0).is_empty();
        film.then(|| (p.clone(), v))
    })
}

fn text_of(v: &Value, names: &[&str]) -> Option<String> {
    names
        .iter()
        .find_map(|n| v.get(n)?.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

pub(crate) fn scenes_of(v: &Value) -> Vec<FilmScene> {
    fn list<'a>(v: &'a Value, name: &str) -> impl Iterator<Item = &'a Value> {
        v.get(name).and_then(Value::as_array).into_iter().flatten()
    }
    // Scenes sit at the top, or inside acts or chapters, directly or by sequences.
    let raw: Vec<&Value> = list(v, "scenes")
        .chain(list(v, "chapters").chain(list(v, "acts")).flat_map(|part| {
            list(part, "scenes").chain(list(part, "sequences").flat_map(|s| list(s, "scenes")))
        }))
        .collect();
    let mut at = Some(0.0);
    raw.iter()
        .enumerate()
        .map(|(i, s)| {
            let key = text_of(s, &["key", "id"]).unwrap_or_else(|| format!("scene-{}", i + 1));
            let duration = s.get("durationSec").and_then(Value::as_f64);
            let start = at;
            at = at.zip(duration).map(|(a, d)| a + d);
            FilmScene {
                title: text_of(s, &["title", "idea", "name"]).unwrap_or_else(|| key.clone()),
                key,
                start_sec: start.filter(|_| duration.is_some()),
                duration_sec: duration,
            }
        })
        .collect()
}

/// Two ways to write one folder, brought to the same text.
fn same_text(p: &Path) -> String {
    let text = p.to_string_lossy().replace('\\', "/");
    let text = text.trim_start_matches("//?/").trim_end_matches('/');
    if cfg!(windows) {
        text.to_lowercase()
    } else {
        text.to_owned()
    }
}

fn vision_title(p: &Path) -> Option<String> {
    let text = std::fs::read_to_string(p).ok()?;
    let title = text.lines().find_map(|l| l.strip_prefix("# "))?.trim();
    (!title.is_empty()).then(|| title.to_owned())
}

/// `tailwind-v8` becomes `Tailwind v8`.
fn title_from(name: &str) -> String {
    let mut t = name.replace(['-', '_'], " ");
    if let Some(first) = t.get(..1) {
        t = first.to_uppercase() + &t[1..];
    }
    t
}

pub(crate) fn list_dir(dir: &Path) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    all.sort();
    all
}

pub(crate) fn name_of(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn visit(root: &Path, dir: &Path, depth: usize, out: &mut Vec<Entry>) {
    let all = list_dir(dir);
    let (dirs, files): (Vec<_>, Vec<_>) = all.into_iter().partition(|p| p.is_dir());

    let mut videos: Vec<PathBuf> = files
        .iter()
        .cloned()
        .chain(
            dirs.iter()
                .filter(|d| OUTPUTS.contains(&name_of(d).as_str()))
                .flat_map(|d| list_dir(d)),
        )
        .filter(|p| has_ext(p, "mp4") && stamp(p).0 > 0)
        .collect();
    videos.sort_by_key(|p| std::cmp::Reverse((stamp(p).1, stamp(p).0)));

    let project = project_of(&files);
    // Written before the language: its folder stays in the list, and the film says why it does not open.
    let old = files.iter().find(|p| name_of(p) == source::MADE);
    let vision = files.iter().find(|p| name_of(p) == VISION);
    if dir != root && (project.is_some() || old.is_some() || !videos.is_empty() || vision.is_some())
    {
        let schema = project
            .as_ref()
            .and_then(|(_, v)| v.0.get("$schema")?.as_str().map(str::to_owned));
        let scene_count = project.as_ref().map_or(0, |(_, v)| scenes_of(&v.0).len());
        let folder = dir
            .strip_prefix(root)
            .unwrap_or(dir)
            .to_string_lossy()
            .replace('\\', "/");
        out.push(Entry {
            film: Film {
                id: id_of(dir),
                title: project
                    .as_ref()
                    .and_then(|(_, v)| text_of(&v.0, &["title", "name"]))
                    .or_else(|| vision_title(vision?))
                    .or_else(|| {
                        videos
                            .first()
                            .and_then(|p| p.file_stem())
                            .map(|s| title_from(&s.to_string_lossy()))
                    })
                    .unwrap_or_else(|| title_from(&name_of(dir))),
                folder,
                engine: schema.as_deref().map(|s| {
                    if matches!(s, "mde/v8" | "mde/v9") {
                        FilmEngine::Voix
                    } else {
                        FilmEngine::Page
                    }
                }),
                // One with a fault can be asked for: the answer says where the fault is.
                can_render: scene_count > 0 || project.as_ref().is_some_and(|(_, v)| !v.1),
                scene_count,
                duration_sec: None,
                updated_ms: videos
                    .iter()
                    .chain(project.iter().map(|(p, _)| p))
                    .chain(vision)
                    .map(|p| stamp(p).1)
                    .max()
                    .unwrap_or(0),
                videos: videos
                    .iter()
                    .enumerate()
                    .map(|(index, p)| FilmVideo {
                        index,
                        name: name_of(p),
                        size_bytes: stamp(p).0,
                        updated_ms: stamp(p).1,
                    })
                    .collect(),
            },
            dir: dir.to_path_buf(),
            project: project.map(|(p, _)| p),
            videos,
        });
    }
    if depth == 0 {
        return;
    }
    for d in dirs {
        let n = name_of(&d);
        let skip = n.starts_with('.')
            || MATERIAL.contains(&n.to_lowercase().as_str())
            || OUTPUTS.contains(&n.as_str());
        if !skip {
            visit(root, &d, depth - 1, out);
        }
    }
}

fn list_files(
    root: &Path,
    dir: &Path,
    depth: usize,
    include_atelier: bool,
    out: &mut Vec<FilmFile>,
) {
    for p in list_dir(dir) {
        if out.len() > MAX_FILES {
            return;
        }
        let n = name_of(&p);
        if n.starts_with('.') || n == "node_modules" || n == "tmp" || n == "partage" {
            continue;
        }
        let is_dir = p.is_dir();
        if !include_atelier && is_dir && n == "atelier" && dir == root {
            out.push(FilmFile {
                path: "atelier".into(),
                is_dir: true,
                size_bytes: 0,
            });
            continue;
        }
        out.push(FilmFile {
            path: p
                .strip_prefix(root)
                .unwrap_or(&p)
                .to_string_lossy()
                .replace('\\', "/"),
            is_dir,
            size_bytes: if is_dir { 0 } else { stamp(&p).0 },
        });
        if is_dir && depth > 0 {
            list_files(root, &p, depth - 1, include_atelier, out);
        }
    }
}

impl Library {
    pub fn new(places: Arc<Places>) -> Self {
        Self {
            workspace: Arc::new(Mutex::new(places.workspace.clone())),
            places,
            last: Arc::default(),
            lengths: Arc::default(),
        }
    }

    pub fn places(&self) -> &Places {
        &self.places
    }

    pub fn workspace(&self) -> FilmWorkspace {
        FilmWorkspace {
            path: self
                .workspace
                .lock()
                .unwrap()
                .to_string_lossy()
                .into_owned(),
            others: self
                .places
                .others
                .iter()
                .filter(|p| p.is_dir())
                .map(|p| p.to_string_lossy().into_owned())
                .collect(),
        }
    }

    /// A file of a project, by its full path; anything else on the computer is refused.
    pub fn own_file(&self, path: &str) -> Result<PathBuf, CoreError> {
        let refused = || CoreError::PathNotAllowed(path.into());
        let file = self.within(path)?;
        file.is_file().then_some(file).ok_or_else(refused)
    }

    /// A project by its id, or by its folder even before its first file: where it is, and its name.
    pub async fn folder(&self, project: &str) -> Result<(PathBuf, String), CoreError> {
        if !Path::new(project).is_absolute() {
            let e = self.entry(project).await?;
            return Ok((e.dir, e.film.title));
        }
        let dir = self.within(project)?;
        if !dir.is_dir() {
            return Err(CoreError::PathNotAllowed(project.into()));
        }
        let name = title_from(&name_of(&dir));
        // As it was given: the checked path has a form that Windows programs do not read well.
        Ok((Path::new(project).components().collect(), name))
    }

    /// Inside one of the folders of projects, links followed; the folder itself is not a project.
    fn within(&self, path: &str) -> Result<PathBuf, CoreError> {
        let refused = || CoreError::PathNotAllowed(path.into());
        let file = Path::new(path).canonicalize().map_err(|_| refused())?;
        let mut roots = vec![self.workspace.lock().unwrap().clone()];
        roots.extend(self.places.others.iter().cloned());
        let own = roots
            .iter()
            .filter_map(|r| r.canonicalize().ok())
            .any(|r| file.starts_with(&r) && file != r);
        own.then_some(file).ok_or_else(refused)
    }

    /// Another folder for the projects. Those of the old one stay where they are.
    pub fn set_workspace(&self, path: &str) -> Result<(), CoreError> {
        // Rebuilt piece by piece: one kind of separator, whoever wrote the path.
        let dir: PathBuf = Path::new(path.trim()).components().collect();
        if !dir.is_absolute() || dir.parent().is_none() {
            return Err(CoreError::Validation(
                "the workspace must be the full path of a folder, not of a whole drive".into(),
            ));
        }
        if dir
            .components()
            .any(|c| c == std::path::Component::ParentDir)
        {
            return Err(CoreError::PathTraversal(path.into()));
        }
        // Written to once, so that a protected folder is refused now and not at the first film.
        let trial = dir.join(format!(".essai-{}", ms_core::new_id()));
        std::fs::create_dir_all(&dir)
            .and_then(|()| std::fs::write(&trial, ""))
            .and_then(|()| std::fs::remove_file(&trial))
            .map_err(|e| CoreError::Validation(format!("cannot write in this folder: {e}")))?;
        *self.workspace.lock().unwrap() = dir;
        self.refresh();
        Ok(())
    }

    /// One project is one folder: everything it needs is inside, everything temporary is not.
    pub fn create(&self, ask: &CreateFilm) -> Result<CreatedFilm, CoreError> {
        let title = ask.title.split_whitespace().collect::<Vec<_>>().join(" ");
        let name = ms_core::slugify(&title);
        if name.is_empty() || title.chars().count() > 120 {
            return Err(CoreError::Validation(
                "a title of 1 to 120 characters is needed".into(),
            ));
        }
        let root = self.workspace.lock().unwrap().clone();
        let io = |e: std::io::Error| CoreError::Internal(format!("create project: {e}"));
        std::fs::create_dir_all(&root).map_err(io)?;
        let dir = (1..)
            .map(|n| {
                root.join(if n == 1 {
                    name.clone()
                } else {
                    format!("{name}-{n}")
                })
            })
            .find(|d| !d.exists())
            .ok_or_else(|| CoreError::Internal("no free folder name".into()))?;
        std::fs::create_dir(&dir).map_err(io)?;
        for d in ["medias", "voix", "sorties"] {
            std::fs::create_dir(dir.join(d)).map_err(io)?;
        }
        let idea = ask.idea.as_deref().unwrap_or_default().trim();
        std::fs::write(dir.join(VISION), format!("# {title}\n\n{idea}\n")).map_err(io)?;
        std::fs::write(dir.join(source::FILM), source::first(&title)).map_err(io)?;
        self.refresh();
        Ok(CreatedFilm {
            id: id_of(&dir),
            path: dir.to_string_lossy().into_owned(),
        })
    }

    /// Forget the last reading: a render has just added a video.
    pub fn refresh(&self) {
        *self.last.lock().unwrap() = None;
    }

    async fn scan(&self) -> Result<Scan, CoreError> {
        if let Some((at, scan)) = self.last.lock().unwrap().as_ref() {
            if at.elapsed() < Duration::from_secs(5) {
                return Ok(scan.clone());
            }
        }
        let mut roots = vec![self.workspace.lock().unwrap().clone()];
        roots.extend(self.places.others.iter().cloned());
        roots.dedup();
        let scan = tokio::task::spawn_blocking(move || {
            let mut out = Vec::new();
            for root in roots.iter().filter(|r| r.is_dir()) {
                visit(root, root, DEPTH, &mut out);
            }
            // A folder reached from two roots is one film.
            let mut seen = std::collections::HashSet::new();
            out.retain(|e| seen.insert(e.film.id.clone()));
            out.sort_by_key(|e| std::cmp::Reverse(e.film.updated_ms));
            Arc::new(out)
        })
        .await
        .map_err(|e| CoreError::Internal(format!("read films: {e}")))?;
        *self.last.lock().unwrap() = Some((Instant::now(), scan.clone()));
        Ok(scan)
    }

    /// Every project with its folders, for what learns from them.
    pub(crate) async fn entries(&self) -> Result<Scan, CoreError> {
        self.scan().await
    }

    fn with_length(&self, e: &Entry) -> Film {
        let mut film = e.film.clone();
        film.duration_sec = e
            .videos
            .first()
            .and_then(|v| self.known_length(&picture_key(v)));
        film
    }

    pub async fn list(&self) -> Result<Vec<Film>, CoreError> {
        Ok(self
            .scan()
            .await?
            .iter()
            .map(|e| self.with_length(e))
            .collect())
    }

    /// One project, by its id or by the path of its folder: an AI often knows only the folder.
    pub async fn entry(&self, project: &str) -> Result<Entry, CoreError> {
        let folder = same_text(Path::new(project));
        self.scan()
            .await?
            .iter()
            .find(|e| e.film.id == project || same_text(&e.dir) == folder)
            .cloned()
            .ok_or_else(|| {
                CoreError::NotFound(format!(
                    "no project {project}: project_list gives the id and the folder of each one"
                ))
            })
    }

    /// The id of a project given by its id or by the path of its folder.
    pub async fn known(&self, project: &str) -> Option<String> {
        self.entry(project).await.ok().map(|e| e.film.id)
    }

    pub async fn detail(&self, id: &str, renders: Vec<Render>) -> Result<FilmDetail, CoreError> {
        let e = self.entry(id).await?;
        self.detail_of_entry(e, renders, true).await
    }

    pub async fn detail_of_entry(
        &self,
        e: Entry,
        renders: Vec<Render>,
        include_files: bool,
    ) -> Result<FilmDetail, CoreError> {
        let film = self.with_length(&e);
        tokio::task::spawn_blocking(move || {
            let mut files = Vec::new();
            list_files(&e.dir, &e.dir, 3, include_files, &mut files);
            let files_cut = files.len() > MAX_FILES;
            files.truncate(MAX_FILES);
            FilmDetail {
                film,
                path: e.dir.to_string_lossy().into_owned(),
                scenes: e
                    .project
                    .as_deref()
                    .and_then(read_project)
                    .map_or_else(Vec::new, |v| scenes_of(&v.0)),
                files,
                files_cut,
                renders,
                remarks: crate::remarks::read(&e.dir),
            }
        })
        .await
        .map_err(|e| CoreError::Internal(format!("read film: {e}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drawing_changed_alone_changes_the_film() {
        let dir = std::env::temp_dir().join(format!("written-{}", ms_core::new_id()));
        std::fs::create_dir_all(dir.join("sorties")).unwrap();
        let film = dir.join("film.mdsl");
        std::fs::write(&film, "mde 5").unwrap();
        let first = written(&film);
        assert!(first.is_some());
        let later = first.unwrap() + Duration::from_secs(60);
        let date = |name: &str| {
            let f = std::fs::File::create(dir.join(name)).unwrap();
            f.set_modified(later).unwrap();
        };
        date("sorties/v01.json");
        date("photo.jpg");
        date("film.json");
        assert_eq!(written(&film), first, "what is made from the film");
        date("scene.tsx");
        assert_eq!(written(&film), Some(later));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn a_folder_with_a_project_is_a_film_and_its_material_is_not() {
        let root = std::env::temp_dir().join(format!("films-{}", ms_core::new_id()));
        let dir = root.join("ma boulangerie");
        std::fs::create_dir_all(dir.join("sorties")).unwrap();
        std::fs::create_dir_all(dir.join("medias/pain")).unwrap();
        std::fs::write(
            dir.join("film.mdsl"),
            "mde 5\ntitle \"Le pain\"\nscene a \"Pétrir\" 4s\nscene b 6s\n",
        )
        .unwrap();
        std::fs::write(dir.join("autre.json"), r#"{"x":1}"#).unwrap();
        std::fs::write(dir.join("film.promises.mdsl"), "scene c 1s").unwrap();
        std::fs::write(dir.join("sorties/v01.mp4"), "x").unwrap();
        std::fs::write(dir.join("medias/pain/four.mp4"), "x").unwrap();

        let places = Places::find(&root.join("exe"), None, Some(root.clone()));
        let lib = Library::new(Arc::new(places));
        let films = lib.list().await.unwrap();
        assert_eq!(films.len(), 1);
        assert_eq!(
            (films[0].title.as_str(), films[0].videos.len()),
            ("Le pain", 1)
        );
        assert_eq!(films[0].engine, Some(FilmEngine::Page));

        let d = lib.detail(&films[0].id, vec![]).await.unwrap();
        assert_eq!(d.scenes[1].start_sec, Some(4.0));
        assert_eq!(d.scenes[1].title, "b");
        assert!(d.files.iter().any(|f| f.path == "medias/pain/four.mp4"));
        let folder = format!("{}/", dir.display());
        assert_eq!(lib.known(&folder).await.as_ref(), Some(&films[0].id));
        assert!(lib.entry("absent").await.is_err());

        // Another workspace: a new project is a folder of its own, seen at once.
        let other = root.join("Mes vidéos");
        assert!(lib.set_workspace("films").is_err());
        lib.set_workspace(&other.to_string_lossy()).unwrap();
        let ask = CreateFilm {
            title: "Été à Nantes".into(),
            idea: Some("Un film calme".into()),
        };
        let (a, b) = (lib.create(&ask).unwrap(), lib.create(&ask).unwrap());
        assert_ne!(a.path, b.path);
        assert!(Path::new(&a.path).starts_with(&other) && Path::new(&a.path).join("voix").is_dir());
        let film = lib.entry(&a.id).await.unwrap().film;
        assert_eq!(
            (film.title.as_str(), film.can_render),
            ("Été à Nantes", false)
        );
        // A new project already has its film, still empty.
        let text = std::fs::read_to_string(Path::new(&a.path).join("film.mdsl")).unwrap();
        assert!(text.contains("title \"Été à Nantes\""), "{text}");
        assert!(!Path::new(&a.path).join("film.json").exists());

        // Written in JSON, a film is in the list and cannot be rendered.
        let old = other.join("avant");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("film.json"), "{\n\"scenes\": [{}]}").unwrap();
        lib.refresh();
        let e = lib.entry(&old.to_string_lossy()).await.unwrap();
        assert!(e.project.is_none() && !e.film.can_render);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[tokio::test]
    async fn tmp_and_partage_are_excluded_from_detail_files() {
        let root = std::env::temp_dir().join(format!("films-tmp-{}", ms_core::new_id()));
        let dir = root.join("mon film");
        std::fs::create_dir_all(dir.join("tmp/apercu")).unwrap();
        std::fs::create_dir_all(dir.join("partage")).unwrap();
        std::fs::create_dir_all(dir.join("medias")).unwrap();
        std::fs::write(dir.join("film.mdsl"), "mde 5\ntitle \"Test\"\nscene a 4s\n").unwrap();
        std::fs::write(dir.join("tmp/apercu/a.png"), "x").unwrap();
        std::fs::write(dir.join("partage/out.gif"), "x").unwrap();
        std::fs::write(dir.join("medias/ok.png"), "x").unwrap();

        let places = Places::find(&root.join("exe"), None, Some(root.clone()));
        let lib = Library::new(Arc::new(places));
        let films = lib.list().await.unwrap();
        assert_eq!(films.len(), 1);

        let d = lib.detail(&films[0].id, vec![]).await.unwrap();
        assert!(d.files.iter().any(|f| f.path == "medias/ok.png"));
        assert!(!d
            .files
            .iter()
            .any(|f| f.path == "tmp" || f.path.starts_with("tmp/")));
        assert!(!d
            .files
            .iter()
            .any(|f| f.path == "partage" || f.path.starts_with("partage/")));
        std::fs::remove_dir_all(&root).unwrap();
    }
}

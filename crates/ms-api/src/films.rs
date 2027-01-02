//! Projects, their pictures and videos, and the render queue.

use crate::{ApiError, AppState};
use axum::extract::{Path, Query, Request, State};
use axum::http::{header, HeaderValue};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use ms_core::CoreError;
use ms_films::{
    Activity, AddActivity, AddRemark, CacheState, ChangePreferences, ChangeRemark, ChangeWorkspace,
    CreateFilm, CreatedFilm, Export, Film, FilmDetail, FilmWorkspace, PictureStudy, Preferences,
    QueueSettings, QueueState, Remark, Render, RenderDetail, StartExport, StartFilmRender,
    StudyPicture, SystemState,
};
use serde::Deserialize;
use std::path::PathBuf;
use tower_http::services::ServeFile;

type Answer<T> = Result<Json<T>, ApiError>;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/system", get(system))
        .route("/system/browser", post(fetch_browser))
        .route("/film-workspace", get(workspace).put(change_workspace))
        .route("/films", get(list).post(create))
        .route("/films/{id}", get(detail))
        .route("/films/{id}/picture", get(picture))
        .route("/films/{id}/videos/{index}", get(video))
        .route("/films/{id}/open", post(open_folder))
        .route("/films/{id}/show", post(show))
        .route("/films/{id}/renders", post(add_render))
        .route("/films/{id}/remarks", post(add_remark))
        .route(
            "/films/{id}/remarks/{remark}",
            patch(change_remark).delete(remove_remark),
        )
        .route("/activity", get(activity).post(add_activity))
        .route("/preferences", get(preferences).patch(change_preferences))
        .route("/cache", get(cache).delete(clear_cache))
        .route("/queue", get(queue).patch(change_queue))
        .route("/renders/{id}", get(render))
        .route("/renders/{id}/cancel", post(cancel))
        .route("/films/{id}/exports", post(start_export))
        .route("/films/{id}/study", post(study))
        .route("/exports", get(exports))
        .route("/exports/{id}", get(export))
        .route("/exports/{id}/cancel", post(stop_export))
        .route("/renders/{id}/picture", get(live_picture))
        .route("/films/{id}/media", get(list_media).post(import_media))
        .route("/films/{id}/cuts", post(apply_cuts))
        .route("/projects/{id}/details", get(project_details))
}

async fn system(State(s): State<AppState>) -> Json<SystemState> {
    Json(s.queue.library().places().system_state().await)
}

async fn fetch_browser(State(s): State<AppState>) -> Answer<SystemState> {
    let places = s.queue.library().places();
    places.fetch_browser().await.map_err(CoreError::Internal)?;
    Ok(Json(places.system_state().await))
}

async fn workspace(State(s): State<AppState>) -> Json<FilmWorkspace> {
    Json(s.queue.library().workspace())
}

async fn change_workspace(
    State(s): State<AppState>,
    Json(ask): Json<ChangeWorkspace>,
) -> Answer<FilmWorkspace> {
    Ok(Json(s.queue.set_workspace(&ask.path).await?))
}

async fn list(State(s): State<AppState>) -> Answer<Vec<Film>> {
    Ok(Json(s.queue.library().list().await?))
}

async fn create(State(s): State<AppState>, Json(ask): Json<CreateFilm>) -> Answer<CreatedFilm> {
    Ok(Json(s.queue.library().create(&ask)?))
}

#[derive(Deserialize)]
struct DetailAsk {
    include_files: Option<bool>,
}

async fn detail(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Query(ask): Query<DetailAsk>,
) -> Answer<FilmDetail> {
    let entry = s.queue.library().entry(&id).await?;
    let renders = s.queue.of_film(&entry.film.id).await?;
    let include_files = ask.include_files.unwrap_or(true);
    Ok(Json(
        s.queue
            .library()
            .detail_of_entry(entry, renders, include_files)
            .await?,
    ))
}

pub async fn send_file(
    path: PathBuf,
    req: Request,
    keep: &'static str,
) -> Result<Response, ApiError> {
    let mut res = ServeFile::new(path)
        .try_call(req)
        .await
        .map_err(|e| CoreError::Internal(format!("send file: {e}")))?
        .into_response();
    res.headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static(keep));
    Ok(res)
}

#[derive(Deserialize)]
struct PictureAsk {
    #[serde(default)]
    strip: bool,
}

async fn picture(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Query(ask): Query<PictureAsk>,
    req: Request,
) -> Result<Response, ApiError> {
    let path = s.queue.library().picture(&id, ask.strip).await?;
    send_file(path, req, "private, max-age=3600").await
}

async fn video(
    State(s): State<AppState>,
    Path((id, index)): Path<(String, usize)>,
    req: Request,
) -> Result<Response, ApiError> {
    let entry = s.queue.library().entry(&id).await?;
    let path = entry
        .videos
        .get(index)
        .cloned()
        .ok_or_else(|| CoreError::NotFound(format!("video {index} of film {id}")))?;
    send_file(path, req, "no-cache").await
}

/// Shows the project in the file explorer of this computer.
async fn open_folder(State(s): State<AppState>, Path(id): Path<String>) -> Answer<CreatedFilm> {
    let entry = s.queue.library().entry(&id).await?;
    show_folder(&entry.dir)?;
    Ok(Json(CreatedFilm {
        id,
        path: entry.dir.to_string_lossy().into_owned(),
    }))
}

/// Puts the project on screen, in the window of the program.
async fn show(State(s): State<AppState>, Path(id): Path<String>) -> Answer<CreatedFilm> {
    let entry = s.queue.library().entry(&id).await?;
    s.queue.journal().open_on_screen(&entry.film.id);
    Ok(Json(CreatedFilm {
        id: entry.film.id,
        path: entry.dir.to_string_lossy().into_owned(),
    }))
}

pub fn show_folder(dir: &std::path::Path) -> Result<(), CoreError> {
    let explorer = if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    std::process::Command::new(explorer)
        .arg(dir)
        .spawn()
        .map_err(|e| CoreError::Internal(format!("open folder: {e}")))?;
    Ok(())
}

async fn add_render(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Json(ask): Json<StartFilmRender>,
) -> Answer<Render> {
    Ok(Json(s.queue.add(&id, ask).await?))
}

async fn queue(State(s): State<AppState>) -> Answer<QueueState> {
    Ok(Json(s.queue.state().await?))
}

async fn change_queue(
    State(s): State<AppState>,
    Json(ask): Json<QueueSettings>,
) -> Answer<QueueState> {
    Ok(Json(s.queue.change(ask).await?))
}

async fn render(State(s): State<AppState>, Path(id): Path<String>) -> Answer<RenderDetail> {
    Ok(Json(s.queue.detail(&id).await?))
}

async fn cancel(State(s): State<AppState>, Path(id): Path<String>) -> Answer<Render> {
    Ok(Json(s.queue.cancel(&id).await?))
}

async fn start_export(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Json(ask): Json<StartExport>,
) -> Answer<Export> {
    Ok(Json(s.queue.export(&id, ask).await?))
}
/// Heavy for a moment: apart, so that the rest goes on answering.
async fn study(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Json(ask): Json<StudyPicture>,
) -> Answer<PictureStudy> {
    let (dir, _) = s.queue.library().folder(&id).await?;
    let work = move || ms_films::study::study(&dir, &ask);
    let done = tokio::task::spawn_blocking(work).await;
    Ok(Json(done.map_err(|e| CoreError::Internal(e.to_string()))??))
}
async fn exports(State(s): State<AppState>) -> Json<Vec<Export>> {
    Json(s.queue.exports())
}
async fn export(State(s): State<AppState>, Path(id): Path<String>) -> Answer<Export> {
    Ok(Json(s.queue.export_state(&id)?))
}
async fn stop_export(State(s): State<AppState>, Path(id): Path<String>) -> Answer<Export> {
    Ok(Json(s.queue.stop_export(&id)?))
}

/// The picture being drawn. Asked again and again: never kept by the browser.
async fn live_picture(
    State(s): State<AppState>,
    Path(id): Path<String>,
    req: Request,
) -> Result<Response, ApiError> {
    send_file(s.queue.live_picture(&id)?, req, "no-store").await
}

async fn add_remark(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Json(ask): Json<AddRemark>,
) -> Answer<Remark> {
    Ok(Json(s.queue.add_remark(&id, ask).await?))
}

async fn change_remark(
    State(s): State<AppState>,
    Path((id, remark)): Path<(String, String)>,
    Json(ask): Json<ChangeRemark>,
) -> Answer<Remark> {
    Ok(Json(s.queue.change_remark(&id, &remark, ask).await?))
}

async fn remove_remark(
    State(s): State<AppState>,
    Path((id, remark)): Path<(String, String)>,
) -> Answer<bool> {
    s.queue.remove_remark(&id, &remark).await?;
    Ok(Json(true))
}

#[derive(Deserialize)]
struct ActivityAsk {
    film: Option<String>,
    limit: Option<i64>,
}

async fn activity(
    State(s): State<AppState>,
    Query(ask): Query<ActivityAsk>,
) -> Answer<Vec<Activity>> {
    let journal = s.queue.journal();
    Ok(Json(
        journal
            .list(ask.film.as_deref(), ask.limit.unwrap_or(60))
            .await?,
    ))
}

async fn add_activity(State(s): State<AppState>, Json(ask): Json<AddActivity>) -> Answer<Activity> {
    // Files were just written: the next reading must see them.
    if matches!(ask.tool.as_str(), "project_write" | "atelier_use") {
        s.queue.library().refresh();
    }
    let film = match ask.project.as_deref().filter(|p| !p.is_empty()) {
        Some(project) => s.queue.library().known(project).await,
        None => None,
    };
    let told = s.queue.journal().add(ask, film).await?;
    // Looked for in vain: the memory keeps it, the window of steps forgets it.
    if told.tool == "atelier_search" && told.ok && told.items.is_empty() {
        let (atelier, step) = (s.atelier.clone(), told.clone());
        let _ =
            tokio::task::spawn_blocking(move || atelier.remember_gap(&step.words, step.film_id))
                .await;
    }
    // An AI speaks to this program: its connection leads here again.
    s.queue.library().places().forget_former_place();
    Ok(Json(told))
}

async fn preferences(State(s): State<AppState>) -> Answer<Preferences> {
    Ok(Json(s.queue.preferences().await?))
}

async fn change_preferences(
    State(s): State<AppState>,
    Json(ask): Json<ChangePreferences>,
) -> Answer<Preferences> {
    Ok(Json(s.queue.change_preferences(ask).await?))
}

async fn cache(State(s): State<AppState>) -> Json<CacheState> {
    Json(s.queue.cache().await)
}

async fn clear_cache(State(s): State<AppState>) -> Answer<CacheState> {
    Ok(Json(s.queue.clear_cache().await?))
}

#[derive(Deserialize)]
struct ImportMediaAsk {
    source_path: String,
    #[serde(default)]
    source_kind: Option<String>,
}

fn media_asset_json(a: &ms_db::MediaAsset) -> serde_json::Value {
    serde_json::json!({
        "id": a.id,
        "project_id": a.project_id,
        "kind": a.kind,
        "filename": a.filename,
        "rel_path": a.rel_path,
        "sha256": a.sha256,
        "size_bytes": a.size_bytes,
        "duration_sec": a.duration_sec,
        "width": a.width,
        "height": a.height,
        "has_video": a.has_video,
        "has_audio": a.has_audio,
        "source_kind": a.source_kind,
        "created_at": a.created_at,
    })
}

async fn list_media(
    State(s): State<AppState>,
    Path(id): Path<String>,
) -> Answer<serde_json::Value> {
    let entry = s.queue.library().entry(&id).await?;
    let files = ms_films::capture::scan_project_media(&entry.dir);
    let indexed: Vec<serde_json::Value> =
        s.db.list_media_assets(&entry.film.id)
            .await?
            .iter()
            .map(media_asset_json)
            .collect();
    Ok(Json(serde_json::json!({
        "ok": true,
        "id": entry.film.id,
        "files": files,
        "indexed": indexed,
    })))
}

async fn import_media(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Json(ask): Json<ImportMediaAsk>,
) -> Answer<serde_json::Value> {
    let entry = s.queue.library().entry(&id).await?;
    let src = PathBuf::from(&ask.source_path);
    let item = ms_films::capture::import_clip_into_project(&entry.dir, &src)?;
    let source_kind = ask.source_kind.unwrap_or_else(|| "import".into());
    let rec =
        s.db.upsert_media_asset(ms_db::UpsertMediaAsset {
            id: None,
            project_id: entry.film.id.clone(),
            kind: item.kind.clone(),
            filename: item.filename.clone(),
            rel_path: item.rel_path.clone(),
            sha256: item.sha256.clone(),
            size_bytes: item.size_bytes as i64,
            duration_sec: None,
            width: None,
            height: None,
            has_video: item.has_video,
            has_audio: item.has_audio,
            source_kind,
        })
        .await?;
    Ok(Json(serde_json::json!({
        "ok": true,
        "item": item,
        "asset": media_asset_json(&rec),
    })))
}

#[derive(Deserialize)]
struct ApplyCutsAsk {
    duration_sec: f64,
    #[serde(default)]
    cuts: Vec<ms_films::montage::MontageCut>,
    #[serde(default)]
    silences: Vec<[f64; 2]>,
    #[serde(default)]
    margin_sec: Option<f64>,
}

async fn apply_cuts(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Json(ask): Json<ApplyCutsAsk>,
) -> Answer<serde_json::Value> {
    let entry = s.queue.library().entry(&id).await?;
    let mut cuts = ask.cuts;
    for [start_sec, end_sec] in ask.silences {
        if end_sec > start_sec {
            cuts.push(ms_films::montage::MontageCut {
                start_sec,
                end_sec,
                reason: "silence".into(),
                active: true,
            });
        }
    }
    let plan = ms_films::montage::MontagePlan {
        duration_sec: ask.duration_sec,
        cuts,
        silences_enabled: true,
        margin_sec: ask.margin_sec.unwrap_or(0.08),
        ..Default::default()
    };
    let timeline = ms_films::montage::build_montage_timeline(&plan);
    let saved = s
        .queue
        .apply_montage_cuts(&entry.film.id, &timeline)
        .await?;
    let removed = (timeline.source_duration_sec - timeline.montage_duration_sec).max(0.0);
    Ok(Json(serde_json::json!({
        "ok": true,
        "id": entry.film.id,
        "saved_path": saved.to_string_lossy(),
        "kept_duration": timeline.montage_duration_sec,
        "removed_duration": removed,
        "kept_intervals": timeline.kept,
    })))
}

async fn project_details(
    State(s): State<AppState>,
    Path(id): Path<String>,
) -> Answer<serde_json::Value> {
    let entry = s.queue.library().entry(&id).await?;
    Ok(Json(serde_json::json!({
        "id": entry.film.id,
        "title": entry.film.title,
        "path": entry.dir.to_string_lossy(),
        "durationSec": entry.film.duration_sec.unwrap_or(0.0),
        "shotCount": entry.film.scene_count,
        "activeStyleId": serde_json::Value::Null,
        "renderStatus": { "status": "idle" },
    })))
}

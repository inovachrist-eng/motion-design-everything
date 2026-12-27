//! Projects, their pictures and videos, and the render queue.

use crate::{ApiError, AppState};
use axum::extract::{Path, Query, Request, State};
use axum::http::{header, HeaderValue};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use ms_core::CoreError;
use ms_films::{
    ChangeWorkspace, CreateFilm, CreatedFilm, Film, FilmDetail, FilmWorkspace, QueueSettings,
    QueueState, Render, RenderDetail, StartFilmRender, SystemState,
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
        .route("/films/{id}/renders", post(add_render))
        .route("/queue", get(queue).patch(change_queue))
        .route("/renders/{id}", get(render))
        .route("/renders/{id}/cancel", post(cancel))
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

async fn detail(State(s): State<AppState>, Path(id): Path<String>) -> Answer<FilmDetail> {
    let renders = s.queue.of_film(&id).await?;
    Ok(Json(s.queue.library().detail(&id, renders).await?))
}

async fn send_file(path: PathBuf, req: Request, keep: &'static str) -> Result<Response, ApiError> {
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

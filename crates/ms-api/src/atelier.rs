//! The long memory: what one project leaves to the next.

use crate::films::{send_file, show_folder};
use crate::{ApiError, AppState};
use axum::extract::{Path, Query, Request, State};
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};
use ms_core::CoreError;
use ms_films::{
    ArchiveAtelier, Atelier, AtelierAdvice, AtelierCard, AtelierFeedback, AtelierFound,
    AtelierItem, AtelierKind, AtelierSaved, AtelierTaken, AtelierView, CreatedFilm, SaveAtelier,
    StudioViewState, TakeAtelier,
};
use serde::Deserialize;

type Answer<T> = Result<Json<T>, ApiError>;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/atelier", get(view).post(save))
        .route("/atelier/search", get(search))
        .route("/atelier/tidy", get(tidy))
        .route("/atelier/open", post(open_all))
        .route("/atelier/items/{id}", get(detail))
        .route("/atelier/items/{id}/file", get(file))
        .route("/atelier/items/{id}/open", post(open))
        .route("/atelier/items/{id}/take", post(take))
        .route("/atelier/items/{id}/feedback", post(feedback))
        .route("/atelier/items/{id}/archive", post(archive))
        .route("/studio/state", get(studio_state_get).put(studio_state_put))
}

/// The files are read again at each call: out of the way of the other requests.
async fn aside<T: Send + 'static>(
    s: &AppState,
    work: impl FnOnce(Atelier) -> Result<T, CoreError> + Send + 'static,
) -> Answer<T> {
    let atelier = s.atelier.clone();
    atelier.look().await;
    let done = tokio::task::spawn_blocking(move || work(atelier))
        .await
        .map_err(|e| CoreError::Internal(format!("atelier: {e}")))?;
    Ok(Json(done?))
}

async fn view(State(s): State<AppState>) -> Answer<AtelierView> {
    aside(&s, |a| Ok(a.view())).await
}

#[derive(Deserialize)]
struct SearchAsk {
    #[serde(default)]
    q: String,
    kind: Option<AtelierKind>,
    limit: Option<usize>,
}

async fn search(
    State(s): State<AppState>,
    Query(ask): Query<SearchAsk>,
) -> Answer<Vec<AtelierFound>> {
    let limit = ask.limit.unwrap_or(8).clamp(1, 50);
    aside(&s, move |a| Ok(a.search(&ask.q, ask.kind, limit))).await
}

async fn tidy(State(s): State<AppState>) -> Answer<Vec<AtelierAdvice>> {
    aside(&s, |a| Ok(a.tidy())).await
}

async fn save(State(s): State<AppState>, Json(ask): Json<SaveAtelier>) -> Answer<AtelierSaved> {
    aside(&s, move |a| a.save(ask)).await
}

async fn detail(State(s): State<AppState>, Path(id): Path<String>) -> Answer<AtelierItem> {
    aside(&s, move |a| a.detail(&id)).await
}

#[derive(Deserialize)]
struct FileAsk {
    path: String,
}

/// What an item looks or sounds like. Its address changes with its version: it is kept by the browser.
async fn file(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Query(ask): Query<FileAsk>,
    req: Request,
) -> Result<Response, ApiError> {
    let Json(path) = aside(&s, move |a| a.file(&id, &ask.path)).await?;
    send_file(path, req, "private, max-age=3600").await
}

async fn take(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Json(ask): Json<TakeAtelier>,
) -> Answer<AtelierTaken> {
    s.atelier.look().await;
    Ok(Json(s.atelier.take(&id, &ask.project).await?))
}

async fn feedback(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Json(ask): Json<AtelierFeedback>,
) -> Answer<AtelierCard> {
    aside(&s, move |a| a.feedback(&id, ask)).await
}

async fn archive(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Json(ask): Json<ArchiveAtelier>,
) -> Answer<AtelierCard> {
    aside(&s, move |a| a.archive(&id, ask)).await
}

fn show(atelier: &Atelier, id: Option<&str>) -> Answer<CreatedFilm> {
    let dir = atelier.folder(id)?;
    show_folder(&dir)?;
    Ok(Json(CreatedFilm {
        id: id.unwrap_or_default().into(),
        path: dir.to_string_lossy().into_owned(),
    }))
}

async fn open_all(State(s): State<AppState>) -> Answer<CreatedFilm> {
    show(&s.atelier, None)
}

async fn open(State(s): State<AppState>, Path(id): Path<String>) -> Answer<CreatedFilm> {
    show(&s.atelier, Some(&id))
}

async fn studio_state_get(State(s): State<AppState>) -> Answer<StudioViewState> {
    aside(&s, |a| Ok(a.load_studio_state())).await
}

async fn studio_state_put(
    State(s): State<AppState>,
    Json(state): Json<StudioViewState>,
) -> Answer<StudioViewState> {
    aside(&s, move |a| {
        a.save_studio_state(&state)?;
        Ok(state)
    })
    .await
}

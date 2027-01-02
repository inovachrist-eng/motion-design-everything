//! Local HTTP/WebSocket/SSE API bound to 127.0.0.1.

mod atelier;
mod brands;
mod catalog;
mod films;
mod langage;
mod sessions;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{MatchedPath, Path, Query, Request, State};
use axum::http::{header, HeaderName, HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use ms_core::{
    new_id, CompareProjectsInput, ConnectExternalProjectInput, CoreError, CreateProjectInput,
    CreateSceneInput, CreateVideoInput, CreateWorkspaceInput, HealthResponse,
    RegisterSharedComponentInput, RenderProfile, StartRenderInput, SynthesizeTtsInput,
    UpdateProjectInput, UpdateSceneInput, VideoComparisonPayload, APP_NAME,
};
use ms_db::Database;
use ms_films::{Atelier, LiveMessage, Load, RenderQueue};
use ms_metrics::MetricsCollector;
use ms_worker_host::RenderManager;
use serde::Deserialize;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub metrics: Arc<MetricsCollector>,
    pub render_manager: Arc<RenderManager>,
    pub started_at: Instant,
    pub bind_addr: String,
    pub queue: RenderQueue,
    pub atelier: Atelier,
    /// Directory holding per-session observability folders (`logs/<open>__<close>/`).
    pub logs_dir: std::path::PathBuf,
    /// Shows the window. Absent when the program runs without a screen.
    pub window: Option<OpenWindow>,
}
/// Asks the desktop side of the program to show its window.
pub type OpenWindow = Arc<dyn Fn() + Send + Sync>;

pub fn build_router(state: AppState) -> Router {
    let api_routes = Router::new()
        .route("/health", get(health))
        .route("/window", post(show_window))
        .route("/metrics/live", get(metrics_live))
        .route("/metrics/history", get(metrics_history))
        .route("/recommendations", get(list_recommendations))
        .route("/videos/{video_id}/compare", get(compare_video_renders))
        .route("/ws", get(ws_handler))
        .route("/workspaces", get(list_workspaces).post(create_workspace))
        .route(
            "/workspaces/{id}",
            get(get_workspace).delete(delete_workspace),
        )
        .route("/projects", get(list_projects).post(create_project))
        .route(
            "/projects/{id}",
            get(get_project)
                .patch(update_project)
                .delete(delete_project),
        )
        .route("/projects/{id}/history", get(list_project_history))
        .route(
            "/projects/{project_id}/videos",
            get(list_videos).post(create_video),
        )
        .route("/videos/{id}", get(get_video).delete(delete_video))
        .route(
            "/videos/{video_id}/scenes",
            get(list_scenes).post(create_scene),
        )
        .route("/scenes/{id}", patch(update_scene).delete(delete_scene))
        .route(
            "/videos/{video_id}/versions",
            get(list_video_versions).post(create_video_version),
        )
        .route("/videos/{video_id}/render", post(start_render))
        .route("/videos/{video_id}/renders", get(list_renders))
        .route("/jobs/{id}", get(get_job))
        .route("/jobs/{id}/cancel", post(cancel_job))
        .route("/projects/{project_id}/scan", post(scan_external_project))
        .route("/components/compare", post(compare_external_projects))
        .route(
            "/components/registry",
            get(search_component_registry).post(register_component),
        )
        .route("/tts/voices", get(list_tts_voices))
        .route("/tts/synthesize", post(synthesize_tts_handler))
        .route("/audio/{filename}", get(serve_audio_file))
        .route("/uv-atlas", post(generate_uv_atlas_handler))
        .route("/scene-proof", post(verify_scene_proof_handler))
        .route(
            "/procedural/primitives",
            get(list_procedural_primitives_handler),
        )
        .route("/physics/budget", post(estimate_physics_budget_handler))
        .merge(films::routes())
        .merge(brands::routes())
        .merge(atelier::routes())
        .merge(catalog::routes())
        .merge(langage::routes())
        .merge(sessions::routes())
        .layer(middleware::from_fn_with_state(
            state.clone(),
            metrics_middleware,
        ));

    Router::new()
        .nest("/api", api_routes)
        .fallback(elsewhere)
        .layer(middleware::from_fn(local_origin_guard))
        .layer(middleware::from_fn(request_id_middleware))
        .with_state(state)
}

/// True for a page served by this computer. The host is compared whole:
/// `http://localhost.evil.com` begins like a local address and is not one.
fn is_local_origin(origin: &str) -> bool {
    origin
        .strip_prefix("http://")
        .and_then(|authority| authority.parse::<axum::http::uri::Authority>().ok())
        .is_some_and(|a| !a.as_str().contains('@') && matches!(a.host(), "127.0.0.1" | "localhost"))
}

/// An address nobody answers. A person who types the root is told where the program really is.
async fn elsewhere(uri: axum::http::Uri) -> Response {
    if uri.path() == "/" {
        return ms_core::langue::l(
            "Motion Studio est ouvert dans sa fenêtre. Cette adresse sert aux outils de l'IA.",
            "Motion Studio is open in its window. This address serves the tools of the AI.",
        )
        .into_response();
    }
    let body = serde_json::json!({ "code": "NOT_FOUND", "message": "unknown API route" });
    (StatusCode::NOT_FOUND, Json(body)).into_response()
}

async fn request_id_middleware(req: Request, next: Next) -> Response {
    let req_id = new_id();
    let mut res = next.run(req).await;
    if let Ok(val) = HeaderValue::from_str(&req_id) {
        res.headers_mut()
            .insert(HeaderName::from_static("x-request-id"), val);
    }
    res
}

async fn local_origin_guard(req: Request, next: Next) -> Response {
    if let Some(host) = req.headers().get(header::HOST) {
        if let Ok(host_str) = host.to_str() {
            let host_only = host_str.split(':').next().unwrap_or("");
            if host_only != "127.0.0.1" && host_only != "localhost" {
                tracing::warn!(host = %host_str, "Blocked non-local Host header (anti-DNS-rebinding)");
                return (
                    StatusCode::FORBIDDEN,
                    Json(serde_json::json!({
                        "code": "FORBIDDEN_HOST",
                        "message": "non-local Host header blocked"
                    })),
                )
                    .into_response();
            }
        }
    }
    if let Ok(expected_token) = std::env::var("MOTION_STUDIO_SESSION_TOKEN") {
        if !expected_token.is_empty() {
            let provided = req
                .headers()
                .get("x-motion-studio-token")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("");
            if provided != expected_token {
                return (
                    StatusCode::UNAUTHORIZED,
                    Json(serde_json::json!({
                        "code": "UNAUTHORIZED_TOKEN",
                        "message": "missing or invalid X-Motion-Studio-Token"
                    })),
                )
                    .into_response();
            }
        }
    }
    if let Some(origin) = req.headers().get(header::ORIGIN) {
        if let Ok(origin_str) = origin.to_str() {
            if !is_local_origin(origin_str) {
                tracing::warn!(origin = %origin_str, "Blocked cross-site origin request");
                return (
                    StatusCode::FORBIDDEN,
                    Json(serde_json::json!({
                        "code": "FORBIDDEN_ORIGIN",
                        "message": "cross-site origin blocked"
                    })),
                )
                    .into_response();
            }
        }
    }
    next.run(req).await
}

async fn metrics_middleware(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let start = Instant::now();
    let address = req
        .extensions()
        .get::<MatchedPath>()
        .map(|p| format!("{} {}", req.method(), p.as_str()));
    let res = next.run(req).await;
    let elapsed_us = start.elapsed().as_micros() as u64;
    let is_error = res.status().is_client_error() || res.status().is_server_error();
    state.metrics.record_api_request(elapsed_us, is_error);
    if let Some(address) = address {
        let ms = elapsed_us as f64 / 1000.0;
        state
            .metrics
            .record_address(&address, ms, res.status().as_u16());
    }
    res
}

struct ApiError(CoreError);

impl From<CoreError> for ApiError {
    fn from(value: CoreError) -> Self {
        Self(value)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code) = match &self.0 {
            CoreError::Validation(_) => (StatusCode::BAD_REQUEST, "VALIDATION_ERROR"),
            CoreError::PathNotAllowed(_) | CoreError::PathTraversal(_) => {
                (StatusCode::FORBIDDEN, "FORBIDDEN_PATH")
            }
            CoreError::NotFound(_) => (StatusCode::NOT_FOUND, "NOT_FOUND"),
            CoreError::Conflict(_) => (StatusCode::CONFLICT, "CONFLICT"),
            CoreError::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR"),
        };
        let message = self.0.to_string();
        if status.is_server_error() {
            tracing::error!(code = code, error = %message, "API internal error");
        } else {
            tracing::warn!(code = code, error = %message, "API client error");
        }
        (
            status,
            Json(serde_json::json!({
                "code": code,
                "message": message
            })),
        )
            .into_response()
    }
}

/// A second copy of the program, or an AI, asks for the window.
async fn show_window(State(state): State<AppState>) -> Json<serde_json::Value> {
    if let Some(open) = &state.window {
        open();
    }
    Json(serde_json::json!({ "shown": state.window.is_some() }))
}

async fn health(State(state): State<AppState>) -> Json<HealthResponse> {
    let db_ok = state.db.health_check().await;
    Json(HealthResponse {
        status: if db_ok {
            "ok".into()
        } else {
            "degraded".into()
        },
        app: APP_NAME.into(),
        version: state.queue.library().places().version(),
        bind_addr: state.bind_addr,
        uptime_secs: state.started_at.elapsed().as_secs(),
        db_ok,
    })
}

async fn metrics_live(State(state): State<AppState>) -> impl IntoResponse {
    Json(state.metrics.snapshot())
}

#[derive(Deserialize)]
struct HistoryQuery {
    limit: Option<usize>,
}

async fn metrics_history(
    State(state): State<AppState>,
    Query(q): Query<HistoryQuery>,
) -> impl IntoResponse {
    Json(state.metrics.history(q.limit.unwrap_or(60)))
}

#[derive(Deserialize)]
struct RecsQuery {
    project_id: Option<String>,
}

async fn list_recommendations(
    State(state): State<AppState>,
    Query(q): Query<RecsQuery>,
) -> Result<impl IntoResponse, ApiError> {
    Ok(Json(
        state
            .db
            .list_recommendations(q.project_id.as_deref())
            .await?,
    ))
}

async fn compare_video_renders(
    State(state): State<AppState>,
    Path(video_id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    match state.db.get_video(&video_id).await {
        Ok(video) => {
            let renders = state.db.list_renders(&video_id).await?;
            if renders.len() < 2 {
                return Err(CoreError::Validation(
                    "at least 2 immutable renders are required to compare performance".into(),
                )
                .into());
            }
            let candidate = &renders[0];
            let baseline = &renders[1];
            let comparison = ms_metrics::compare_renders(baseline, candidate);
            let recommendations =
                ms_metrics::generate_recommendations(&video.project_id, &video.id, &comparison);
            for rec in &recommendations {
                let _ = state.db.save_recommendation(rec).await;
            }
            Ok(Json(VideoComparisonPayload {
                comparison,
                recommendations,
            }))
        }
        Err(CoreError::NotFound(_)) => {
            let film_entry = state.queue.library().entry(&video_id).await?;
            let film_id = &film_entry.film.id;
            let renders = state.queue.of_film(film_id).await?;
            if renders.len() < 2 {
                return Err(CoreError::Validation(
                    "at least 2 film renders are required to compare performance".into(),
                )
                .into());
            }
            let parse_iso_ms = |s: &str| -> Option<i64> {
                let (date, time) = s.split_once('T')?;
                let mut d = date.split('-');
                let y: i64 = d.next()?.parse().ok()?;
                let m: u32 = d.next()?.parse().ok()?;
                let day: u32 = d.next()?.parse().ok()?;
                let time = time.trim_end_matches('Z').split('+').next().unwrap_or(time);
                let (hms, frac) = time.split_once('.').unwrap_or((time, "0"));
                let mut t = hms.split(':');
                let hh: i64 = t.next()?.parse().ok()?;
                let mm: i64 = t.next()?.parse().ok()?;
                let ss: i64 = t.next()?.parse().ok()?;
                let frac_ms: i64 = {
                    let digits: String = frac.chars().take(3).collect();
                    let padded = format!("{digits:0<3}");
                    padded.parse().unwrap_or(0)
                };
                // Howard Hinnant's days-from-civil algorithm
                let y_adj = y - i64::from(m <= 2);
                let era = if y_adj >= 0 { y_adj } else { y_adj - 399 } / 400;
                let yoe = y_adj - era * 400;
                let mp = if m > 2 { m - 3 } else { m + 9 } as i64;
                let doy = (153 * mp + 2) / 5 + day as i64 - 1;
                let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
                let days = era * 146097 + doe - 719468;
                Some((((days * 24 + hh) * 60 + mm) * 60 + ss) * 1000 + frac_ms)
            };
            let duration_of = |r: &ms_films::Render| -> i64 {
                let (Some(start), Some(end)) = (r.started_at.as_deref(), r.finished_at.as_deref())
                else {
                    return 0;
                };
                match (parse_iso_ms(start), parse_iso_ms(end)) {
                    (Some(s), Some(e)) => (e - s).max(0),
                    _ => 0,
                }
            };
            let candidate_ms = duration_of(&renders[0]);
            let baseline_ms = duration_of(&renders[1]);
            let duration_delta_ms = candidate_ms - baseline_ms;
            let duration_delta_pct = if baseline_ms > 0 {
                (duration_delta_ms as f64 / baseline_ms as f64) * 100.0
            } else {
                0.0
            };
            let regression_detected = duration_delta_pct > 15.0;
            let summary = format!(
                "Film render {} vs {}: duration {:+} ms ({:+.1}%)",
                renders[0].id, renders[1].id, duration_delta_ms, duration_delta_pct
            );
            Ok(Json(VideoComparisonPayload {
                comparison: ms_core::RenderComparisonReport {
                    baseline_render_id: renders[1].id.clone(),
                    candidate_render_id: renders[0].id.clone(),
                    duration_delta_ms,
                    duration_delta_pct,
                    size_delta_bytes: 0,
                    size_delta_pct: 0.0,
                    ram_delta_mb: 0,
                    ram_delta_pct: 0.0,
                    regression_detected,
                    summary,
                },
                recommendations: vec![],
            }))
        }
        Err(e) => Err(e.into()),
    }
}

/// Structured WebSocket payload emitted when a render reaches a terminal state.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RenderCompletedEvent {
    pub film_id: String,
    pub render_id: String,
    pub status: String,
    pub output_name: String,
    pub error: Option<String>,
}

/// Wire envelope matching `LiveMessage`'s `{"type": ..., "data": ...}` format.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RenderCompletedEnvelope {
    #[serde(rename = "type")]
    pub kind: String,
    pub data: RenderCompletedEvent,
}

/// Builds a `render_completed` push envelope when `render` is in a terminal state.
pub fn build_render_completed_event(render: &ms_films::Render) -> Option<RenderCompletedEnvelope> {
    let status = match render.status {
        ms_films::types::RenderStatus::Done => "done",
        ms_films::types::RenderStatus::Failed => "failed",
        ms_films::types::RenderStatus::Cancelled => "cancelled",
        ms_films::types::RenderStatus::Queued | ms_films::types::RenderStatus::Running => {
            return None;
        }
    };
    Some(RenderCompletedEnvelope {
        kind: "render_completed".to_string(),
        data: RenderCompletedEvent {
            film_id: render.film_id.clone(),
            render_id: render.id.clone(),
            status: status.to_string(),
            output_name: render.output_name.clone(),
            error: render.error.clone(),
        },
    })
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<AppState>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_ws(socket, state))
}

async fn handle_ws(mut socket: WebSocket, state: AppState) {
    let mut interval = tokio::time::interval(Duration::from_secs(2));
    let mut news = state.queue.watch();
    let mut notified_renders = std::collections::HashSet::<String>::new();
    loop {
        let message = tokio::select! {
            _ = interval.tick() => {
                let s = state.metrics.snapshot();
                LiveMessage::Metrics(Load {
                    cpu_pct: s.cpu_global_pct,
                    ram_used_mb: s.ram_used_mb,
                    ram_total_mb: s.ram_total_mb,
                })
            }
            // A page that fell behind gets the whole queue again.
            told = news.recv() => match told {
                Ok(message) => message,
                Err(_) => match state.queue.state().await {
                    Ok(whole) => LiveMessage::Queue(whole),
                    Err(_) => break,
                },
            },
            msg = socket.recv() => {
                match msg {
                    Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                    _ => continue,
                }
            }
        };
        let Ok(text) = serde_json::to_string(&message) else {
            continue;
        };
        if socket.send(Message::Text(text.into())).await.is_err() {
            break;
        }
        if let LiveMessage::Render(ref render) = message {
            if let Some(done_evt) = build_render_completed_event(render) {
                if notified_renders.insert(render.id.clone()) {
                    if let Ok(done_text) = serde_json::to_string(&done_evt) {
                        if socket.send(Message::Text(done_text.into())).await.is_err() {
                            break;
                        }
                    }
                }
            }
        }
    }
}

async fn list_workspaces(State(state): State<AppState>) -> Result<impl IntoResponse, ApiError> {
    let items = state.db.list_workspaces().await?;
    Ok(Json(items))
}

async fn get_workspace(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let item = state.db.get_workspace(&id).await?;
    Ok(Json(item))
}

async fn create_workspace(
    State(state): State<AppState>,
    Json(input): Json<CreateWorkspaceInput>,
) -> Result<impl IntoResponse, ApiError> {
    let created = state.db.create_workspace(input).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

async fn delete_workspace(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    state.db.delete_workspace(&id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct ProjectQuery {
    workspace_id: Option<String>,
}

async fn list_projects(
    State(state): State<AppState>,
    Query(q): Query<ProjectQuery>,
) -> Result<impl IntoResponse, ApiError> {
    let items = state.db.list_projects(q.workspace_id.as_deref()).await?;
    Ok(Json(items))
}

async fn get_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let item = state.db.get_project(&id).await?;
    Ok(Json(item))
}

async fn create_project(
    State(state): State<AppState>,
    Json(input): Json<CreateProjectInput>,
) -> Result<impl IntoResponse, ApiError> {
    let created = state.db.create_project(input).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

async fn update_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<UpdateProjectInput>,
) -> Result<impl IntoResponse, ApiError> {
    let updated = state.db.update_project(&id, input).await?;
    Ok(Json(updated))
}

async fn delete_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    state.db.delete_project(&id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_project_history(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let entries = state.db.list_project_history(&id, 50).await?;
    Ok(Json(entries))
}

async fn list_videos(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    Ok(Json(state.db.list_videos(&project_id).await?))
}

async fn create_video(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Json(input): Json<CreateVideoInput>,
) -> Result<impl IntoResponse, ApiError> {
    let created = state.db.create_video(&project_id, input).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

async fn get_video(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    Ok(Json(state.db.get_video(&id).await?))
}

async fn delete_video(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    state.db.delete_video(&id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_scenes(
    State(state): State<AppState>,
    Path(video_id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    Ok(Json(state.db.list_scenes(&video_id).await?))
}

async fn create_scene(
    State(state): State<AppState>,
    Path(video_id): Path<String>,
    Json(input): Json<CreateSceneInput>,
) -> Result<impl IntoResponse, ApiError> {
    let created = state.db.create_scene(&video_id, input).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

async fn update_scene(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<UpdateSceneInput>,
) -> Result<impl IntoResponse, ApiError> {
    Ok(Json(state.db.update_scene(&id, input).await?))
}

async fn delete_scene(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    state.db.delete_scene(&id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_video_versions(
    State(state): State<AppState>,
    Path(video_id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    Ok(Json(state.db.list_video_versions(&video_id).await?))
}

async fn create_video_version(
    State(state): State<AppState>,
    Path(video_id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let ver = state.db.create_video_version(&video_id, "user").await?;
    Ok((StatusCode::CREATED, Json(ver)))
}

async fn start_render(
    State(state): State<AppState>,
    Path(video_id): Path<String>,
    body: Option<Json<StartRenderInput>>,
) -> Result<impl IntoResponse, ApiError> {
    let profile = body
        .and_then(|b| b.0.profile)
        .unwrap_or(RenderProfile::Draft);
    let video = state.db.get_video(&video_id).await?;
    let project = state.db.get_project(&video.project_id).await?;
    let scenes = state.db.list_scenes(&video_id).await?;
    let version = state.db.create_video_version(&video_id, "user").await?;
    let job = state
        .db
        .create_render_job(
            &project.workspace_id,
            &project.id,
            &video.id,
            &version.id,
            profile,
        )
        .await?;

    state
        .render_manager
        .spawn_render(state.db.clone(), job.clone(), video, version, scenes);

    Ok((StatusCode::ACCEPTED, Json(job)))
}

async fn get_job(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    Ok(Json(state.db.get_job(&id).await?))
}

async fn cancel_job(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let cancelled = state.render_manager.cancel_job(&id);
    if cancelled {
        let _ = state
            .db
            .update_job_status(&id, "cancelled", 0, Some("cancelled by user"))
            .await;
    }
    Ok(Json(
        serde_json::json!({ "id": id, "cancelled": cancelled }),
    ))
}

async fn list_renders(
    State(state): State<AppState>,
    Path(video_id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    Ok(Json(state.db.list_renders(&video_id).await?))
}

async fn scan_external_project(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Json(input): Json<ConnectExternalProjectInput>,
) -> Result<impl IntoResponse, ApiError> {
    let scan = ms_analyzer::scan_project(std::path::Path::new(&input.local_path))?;
    state.db.save_external_scan(&project_id, &scan).await?;
    Ok(Json(scan))
}

async fn compare_external_projects(
    Json(input): Json<CompareProjectsInput>,
) -> Result<impl IntoResponse, ApiError> {
    let scan_a = ms_analyzer::scan_project(std::path::Path::new(&input.project_a_path))?;
    let scan_b = ms_analyzer::scan_project(std::path::Path::new(&input.project_b_path))?;
    let reports = ms_analyzer::compare_scans(&scan_a, &scan_b);
    Ok(Json(reports))
}

#[derive(Deserialize)]
struct RegistryQuery {
    q: Option<String>,
    category: Option<String>,
}

async fn search_component_registry(
    State(state): State<AppState>,
    Query(query): Query<RegistryQuery>,
) -> Result<impl IntoResponse, ApiError> {
    let items = state
        .db
        .search_shared_components(query.q.as_deref(), query.category.as_deref())
        .await?;
    Ok(Json(items))
}

async fn register_component(
    State(state): State<AppState>,
    Json(input): Json<RegisterSharedComponentInput>,
) -> Result<impl IntoResponse, ApiError> {
    let created = state.db.register_shared_component(input).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

#[derive(Deserialize)]
struct VoicesQuery {
    mode: Option<String>,
    lang: Option<String>,
}

async fn list_tts_voices(Query(q): Query<VoicesQuery>) -> impl IntoResponse {
    Json(ms_worker_host::tts::list_voices(
        q.mode.as_deref(),
        q.lang.as_deref(),
    ))
}

async fn synthesize_tts_handler(
    State(state): State<AppState>,
    Json(input): Json<SynthesizeTtsInput>,
) -> Result<impl IntoResponse, ApiError> {
    let data_dir = state.render_manager.data_dir();
    let out = ms_worker_host::tts::synthesize_tts(data_dir, input).await?;
    Ok((StatusCode::CREATED, Json(out)))
}

async fn serve_audio_file(
    State(state): State<AppState>,
    Path(filename): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    if filename.contains("..") || filename.contains('/') || filename.contains('\\') {
        return Err(CoreError::PathTraversal(filename).into());
    }
    let full = state
        .render_manager
        .data_dir()
        .join("audio")
        .join(&filename);
    let bytes = std::fs::read(&full).map_err(|_| CoreError::NotFound(filename))?;
    Ok(([(header::CONTENT_TYPE, "audio/mpeg")], bytes))
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct UvAtlasRequest {
    positions: Vec<[f64; 3]>,
    indices: Vec<u32>,
    normals: Option<Vec<[f64; 3]>>,
    forced_seams: Vec<[u32; 2]>,
    face_groups: Vec<u32>,
    preset: Option<String>,
    margin_px: Option<u32>,
    resolution: Option<u32>,
    front_axis: Option<String>,
    weld_positions: Option<bool>,
    compact: Option<bool>,
}

async fn generate_uv_atlas_handler(Json(req): Json<UvAtlasRequest>) -> Response {
    let mut config = ms_uv_atlas::UvAtlasConfig::default();
    if let Some(preset_name) = req.preset.as_deref() {
        match ms_uv_atlas::UvPreset::from_name(preset_name) {
            Ok(preset) => config.preset = preset,
            Err(err) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({ "error": err })),
                )
                    .into_response();
            }
        }
    }
    if let Some(margin_px) = req.margin_px {
        config.margin_px = margin_px;
    }
    if let Some(resolution) = req.resolution {
        config.resolution = resolution;
    }
    if req.front_axis.is_some() {
        config.front_axis = req.front_axis;
    }
    if let Some(weld_positions) = req.weld_positions {
        config.weld_positions = weld_positions;
    }
    let compact = req.compact.unwrap_or(false);
    config.compact_output = compact;

    let mesh = ms_uv_atlas::UvMeshInput {
        positions: req.positions,
        indices: req.indices,
        normals: req.normals,
        forced_seams: req.forced_seams,
        face_groups: req.face_groups,
    };

    match ms_uv_atlas::generate_uv_atlas(&mesh, &config) {
        Ok(output) => {
            if compact {
                (
                    StatusCode::OK,
                    Json(serde_json::json!({
                        "uv_count": output.uvs.len(),
                        "face_count": output.face_uvs.len(),
                        "atlas_stats": output.atlas_stats,
                    })),
                )
                    .into_response()
            } else {
                (StatusCode::OK, Json(output)).into_response()
            }
        }
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": err })),
        )
            .into_response(),
    }
}

#[derive(Debug, Deserialize)]
struct WrappedSceneProofRequest {
    spec: ms_scene_proof::SceneProofSpec,
    #[serde(default)]
    budget: Option<ms_scene_proof::ProofBudget>,
}

#[derive(Debug, Deserialize)]
struct FlatSceneProofRequest {
    #[serde(flatten)]
    spec: ms_scene_proof::SceneProofSpec,
    #[serde(default)]
    max_frames: Option<u32>,
    #[serde(default)]
    max_triangles: Option<u64>,
    #[serde(default)]
    max_samples: Option<u32>,
    #[serde(default)]
    max_work: Option<u64>,
}

async fn verify_scene_proof_handler(Json(value): Json<serde_json::Value>) -> Response {
    let parsed = if value.get("spec").is_some() {
        serde_json::from_value::<WrappedSceneProofRequest>(value)
            .map(|w| (w.spec, w.budget.unwrap_or_default()))
            .map_err(|err| format!("invalid wrapped scene-proof request: {err}"))
    } else {
        serde_json::from_value::<FlatSceneProofRequest>(value)
            .map(|flat| {
                let mut budget = ms_scene_proof::ProofBudget::default();
                if let Some(v) = flat.max_frames {
                    budget.max_frames = v;
                }
                if let Some(v) = flat.max_triangles {
                    budget.max_triangles = v;
                }
                if let Some(v) = flat.max_samples {
                    budget.max_samples = v;
                }
                if let Some(v) = flat.max_work {
                    budget.max_work = v;
                }
                (flat.spec, budget)
            })
            .map_err(|err| format!("invalid flat scene-proof request: {err}"))
    };

    match parsed {
        Ok((spec, budget)) => {
            let report = ms_scene_proof::verify_scene_proof(&spec, &budget);
            (StatusCode::OK, Json(report)).into_response()
        }
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": err })),
        )
            .into_response(),
    }
}

async fn list_procedural_primitives_handler() -> impl IntoResponse {
    Json(ms_procedural_world::list_procedural_primitives())
}

async fn estimate_physics_budget_handler(
    Json(spec): Json<ms_physics::PhysicsBudgetSpec>,
) -> impl IntoResponse {
    Json(ms_physics::estimate_physics_budget(&spec))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Method;
    use tower::ServiceExt;

    async fn test_router() -> Router {
        let db = Database::connect_in_memory().await.unwrap();
        let root = std::env::temp_dir().join(format!("api-{}", new_id()));
        let places = ms_films::Places::find(
            &root.join("MotionStudio"),
            Some(root.join("donnees")),
            Some(root.join("films")),
        );
        let library = ms_films::Library::new(Arc::new(places));
        let state = AppState {
            window: None,
            logs_dir: root.join("logs"),
            atelier: Atelier::new(library.places().atelier.clone(), library.clone()),
            queue: RenderQueue::open(db.clone(), library).await.unwrap(),
            db,
            metrics: Arc::new(MetricsCollector::new()),
            render_manager: Arc::new(RenderManager::new(std::env::temp_dir())),
            started_at: Instant::now(),
            bind_addr: "127.0.0.1:4789".into(),
        };
        build_router(state)
    }

    #[test]
    fn only_whole_local_hosts_are_local() {
        for ok in [
            "http://127.0.0.1:4790",
            "http://localhost",
            "http://localhost:80",
        ] {
            assert!(is_local_origin(ok), "{ok}");
        }
        for no in [
            "http://localhost.evil.com",
            "http://127.0.0.1.evil.com",
            "http://localhost@evil.com",
            "https://evil.com",
            "null",
        ] {
            assert!(!is_local_origin(no), "{no}");
        }
    }

    #[tokio::test]
    async fn a_project_is_created_listed_and_unknown_addresses_answer_properly() {
        let app = test_router().await;
        let ask = |method: Method, uri: &str, body: &str| {
            Request::builder()
                .method(method)
                .uri(uri)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_owned()))
                .unwrap()
        };
        let made = app
            .clone()
            .oneshot(ask(
                Method::POST,
                "/api/films",
                r#"{"title":"Mon pain","idea":null}"#,
            ))
            .await
            .unwrap();
        assert_eq!(made.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(made.into_body(), 10_000)
            .await
            .unwrap();
        let made: ms_films::CreatedFilm = serde_json::from_slice(&bytes).unwrap();
        for (method, uri, body, status) in [
            (Method::GET, format!("/api/films/{}", made.id), "", 200),
            // Nothing to draw yet: refused with a reason, never a fake video.
            (
                Method::POST,
                format!("/api/films/{}/renders", made.id),
                r#"{"profile":null,"priority":null}"#,
                400,
            ),
            (Method::GET, "/api/films/absent".into(), "", 404),
            (
                Method::PUT,
                "/api/film-workspace".into(),
                r#"{"path":"../ailleurs"}"#,
                400,
            ),
            (Method::GET, "/api/nimporte".into(), "", 404),
            (Method::GET, "/assets/absent.js".into(), "", 404),
        ] {
            let res = app.clone().oneshot(ask(method, &uri, body)).await.unwrap();
            assert_eq!(res.status().as_u16(), status, "{uri}");
        }
        let _ =
            std::fs::remove_dir_all(std::path::Path::new(&made.path).ancestors().nth(2).unwrap());
    }

    #[tokio::test]
    async fn health_and_workspace_project_crud_work() {
        let app = test_router().await;

        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert!(res.headers().contains_key("x-request-id"));

        let missing = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/projects/does-not-exist")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(missing.status(), StatusCode::NOT_FOUND);
        assert!(missing.headers().contains_key("x-request-id"));

        let ws_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/workspaces")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(r#"{"name":"Client Alpha"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ws_res.status(), StatusCode::CREATED);

        let evil_res = app
            .oneshot(
                Request::builder()
                    .uri("/api/health")
                    .header(header::ORIGIN, "https://evil.example")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(evil_res.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn brands_api_lists_gets_saves_deletes_and_guards_builtins() {
        let app = test_router().await;

        let list_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/brands")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(list_res.status(), StatusCode::OK);
        let list_bytes = axum::body::to_bytes(list_res.into_body(), 100_000)
            .await
            .unwrap();
        let list: Vec<serde_json::Value> = serde_json::from_slice(&list_bytes).unwrap();
        assert_eq!(list.len(), 4);

        let get_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/brands/tech-dark")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(get_res.status(), StatusCode::OK);
        let get_bytes = axum::body::to_bytes(get_res.into_body(), 100_000)
            .await
            .unwrap();
        let detail: serde_json::Value = serde_json::from_slice(&get_bytes).unwrap();
        assert_eq!(detail["id"], "tech-dark");
        assert!(detail["mdsl_direction"]
            .as_str()
            .unwrap()
            .starts_with("direction {"));

        let del_builtin = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::DELETE)
                    .uri("/api/brands/tech-dark")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(del_builtin.status(), StatusCode::BAD_REQUEST);

        let bad_slug = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/brands/..%2Fsecret")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bad_slug.status(), StatusCode::BAD_REQUEST);

        let create_body = serde_json::json!({
            "id": "studio-custom",
            "name": "Studio Custom",
            "description": "Custom test pack",
            "theme": "dark",
            "palette": {
                "primary": "#10B981",
                "secondary": "#34D399",
                "accent": "#F59E0B",
                "background": "#052E16",
                "surface": "#064E3B",
                "text": "#ECFDF5"
            },
            "typography": {
                "heading": "Inter",
                "body": "Inter",
                "mono": "JetBrains Mono"
            },
            "motion": "editorial"
        });
        let create_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/brands")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(create_body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(create_res.status(), StatusCode::CREATED);

        let get_custom = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/brands/studio-custom")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(get_custom.status(), StatusCode::OK);

        let del_custom = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::DELETE)
                    .uri("/api/brands/studio-custom")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(del_custom.status(), StatusCode::NO_CONTENT);

        let missing_after_del = app
            .oneshot(
                Request::builder()
                    .uri("/api/brands/studio-custom")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(missing_after_del.status(), StatusCode::NOT_FOUND);
    }

    fn sample_render(
        status: ms_films::types::RenderStatus,
        error: Option<&str>,
    ) -> ms_films::Render {
        ms_films::Render {
            id: "r-42".into(),
            film_id: "f-7".into(),
            film_title: "Demo".into(),
            profile: "draft".into(),
            status,
            priority: 0,
            progress: 100,
            step: "termine".into(),
            scene: String::new(),
            frame_index: None,
            avg_ms_per_frame: None,
            eta_sec: None,
            output_name: "demo.mp4".into(),
            error: error.map(str::to_owned),
            created_at: "2027-01-01T00:00:00Z".into(),
            started_at: Some("2027-01-01T00:00:01Z".into()),
            finished_at: Some("2027-01-01T00:00:10Z".into()),
        }
    }

    #[test]
    fn render_completed_event_skips_non_terminal_statuses() {
        assert!(build_render_completed_event(&sample_render(
            ms_films::types::RenderStatus::Queued,
            None
        ))
        .is_none());
        assert!(build_render_completed_event(&sample_render(
            ms_films::types::RenderStatus::Running,
            None
        ))
        .is_none());
    }

    #[test]
    fn render_completed_event_serializes_terminal_statuses() {
        let done =
            build_render_completed_event(&sample_render(ms_films::types::RenderStatus::Done, None))
                .unwrap();
        let json: serde_json::Value = serde_json::to_value(&done).unwrap();
        assert_eq!(json["type"], "render_completed");
        assert_eq!(json["data"]["film_id"], "f-7");
        assert_eq!(json["data"]["render_id"], "r-42");
        assert_eq!(json["data"]["status"], "done");
        assert_eq!(json["data"]["output_name"], "demo.mp4");
        assert!(json["data"]["error"].is_null());

        let failed = build_render_completed_event(&sample_render(
            ms_films::types::RenderStatus::Failed,
            Some("encoder exited"),
        ))
        .unwrap();
        let fjson: serde_json::Value = serde_json::to_value(&failed).unwrap();
        assert_eq!(fjson["type"], "render_completed");
        assert_eq!(fjson["data"]["status"], "failed");
        assert_eq!(fjson["data"]["error"], "encoder exited");

        let cancelled = build_render_completed_event(&sample_render(
            ms_films::types::RenderStatus::Cancelled,
            None,
        ))
        .unwrap();
        let cjson: serde_json::Value = serde_json::to_value(&cancelled).unwrap();
        assert_eq!(cjson["data"]["status"], "cancelled");
    }

    #[tokio::test]
    async fn render_completed_event_from_broadcast_message() {
        let (tx, mut rx) = tokio::sync::broadcast::channel::<LiveMessage>(4);
        tx.send(LiveMessage::Render(sample_render(
            ms_films::types::RenderStatus::Done,
            None,
        )))
        .unwrap();
        let msg = rx.recv().await.unwrap();
        let LiveMessage::Render(render) = msg else {
            panic!("expected LiveMessage::Render");
        };
        let env = build_render_completed_event(&render).unwrap();
        assert_eq!(env.kind, "render_completed");
        assert_eq!(env.data.render_id, "r-42");
        assert_eq!(env.data.status, "done");
    }

    #[tokio::test]
    async fn catalog_endpoint_filters_by_kind_and_query() {
        let app = test_router().await;

        let all_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/catalog")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(all_res.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(all_res.into_body(), 200_000)
            .await
            .unwrap();
        let all: ms_films::StudioCatalog = serde_json::from_slice(&bytes).unwrap();
        assert!(all.fonts.len() >= 15);
        assert!(all.pbr.len() >= 15);
        assert!(all.hdri.len() >= 12);
        assert!(all.audio.iter().all(|a| a.license == "CC0"));

        let pbr_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/catalog?kind=pbr&q=gold")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(pbr_res.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(pbr_res.into_body(), 200_000)
            .await
            .unwrap();
        let filtered: ms_films::StudioCatalog = serde_json::from_slice(&bytes).unwrap();
        assert!(filtered.fonts.is_empty());
        assert!(filtered.hdri.is_empty());
        assert!(filtered.audio.is_empty());
        assert!(filtered.pbr.iter().any(|p| p.id == "polished-gold"));

        let bad_res = app
            .oneshot(
                Request::builder()
                    .uri("/api/catalog?kind=invalid")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bad_res.status(), StatusCode::BAD_REQUEST);
    }
}

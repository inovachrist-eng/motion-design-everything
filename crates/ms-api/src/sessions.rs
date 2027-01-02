//! Secure HTTP endpoints for per-session logs, flamegraph SVGs, diffs, and AI Packs.

use crate::AppState;
use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use ms_metrics::{
    build_ai_pack_scoped, diff_sessions, get_or_generate_svg, list_sessions,
    read_session_diagnostics, read_session_folded_scoped, read_session_hotspots, read_session_log,
    read_session_meta, resolve_session_dir, FoldedMode, FoldedScope, HotspotReport, LogDiagnostics,
    SessionMeta,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/sessions", get(api_list_sessions))
        .route("/sessions/diff", get(api_diff_sessions))
        .route("/sessions/{id}", get(api_get_session))
        .route("/sessions/{id}/log", get(api_get_log))
        .route("/sessions/{id}/folded", get(api_get_folded))
        .route("/sessions/{id}/hotspots", get(api_get_hotspots))
        .route("/sessions/{id}/diagnostics", get(api_get_diagnostics))
        .route("/sessions/{id}/flamegraph.svg", get(api_get_svg))
        .route("/sessions/{id}/ai-pack", get(api_get_ai_pack))
        .route("/sessions/{id}/open-folder", post(api_open_folder))
}

fn bad(msg: String) -> Response {
    let status = if msg.contains("not found") {
        StatusCode::NOT_FOUND
    } else {
        StatusCode::BAD_REQUEST
    };
    (status, Json(json!({ "ok": false, "error": msg }))).into_response()
}

async fn api_list_sessions(State(s): State<AppState>) -> impl IntoResponse {
    Json(list_sessions(&s.logs_dir))
}

async fn api_get_session(State(s): State<AppState>, Path(id): Path<String>) -> Response {
    match read_session_meta(&s.logs_dir, &id) {
        Ok(meta) => Json(meta).into_response(),
        Err(e) => bad(e),
    }
}

#[derive(Deserialize)]
struct LogQuery {
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    max_bytes: Option<usize>,
}

async fn api_get_log(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<LogQuery>,
) -> Response {
    let errors_only = matches!(
        q.mode.as_deref().unwrap_or("full"),
        "errors" | "warn_error" | "warnings"
    );
    let max_bytes = q
        .max_bytes
        .unwrap_or(512 * 1024)
        .clamp(1024, 4 * 1024 * 1024);
    match read_session_log(&s.logs_dir, &id, errors_only, max_bytes) {
        Ok(text) => (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
            text,
        )
            .into_response(),
        Err(e) => bad(e),
    }
}

#[derive(Deserialize)]
struct FoldedQuery {
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    scope: Option<String>,
}

async fn api_get_folded(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<FoldedQuery>,
) -> Response {
    let mode = FoldedMode::from_query(q.mode.as_deref());
    let scope = FoldedScope::from_query(q.scope.as_deref());
    match read_session_folded_scoped(&s.logs_dir, &id, mode, scope) {
        Ok((text, total_us, count)) => Json(json!({
            "session_id": id,
            "mode": mode.as_str(),
            "scope": scope.as_str(),
            "total_us": total_us,
            "stacks": count,
            "folded": text,
        }))
        .into_response(),
        Err(e) => bad(e),
    }
}

#[derive(Deserialize)]
struct ScopeQuery {
    #[serde(default)]
    scope: Option<String>,
}

#[derive(Serialize)]
struct HotspotsResponse {
    meta: SessionMeta,
    #[serde(flatten)]
    report: HotspotReport,
}

#[derive(Serialize)]
struct DiagnosticsResponse {
    meta: SessionMeta,
    diagnostics: LogDiagnostics,
}

async fn api_get_hotspots(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<ScopeQuery>,
) -> Response {
    let scope = FoldedScope::from_query(q.scope.as_deref());
    let meta = match read_session_meta(&s.logs_dir, &id) {
        Ok(m) => m,
        Err(e) => return bad(e),
    };
    match read_session_hotspots(&s.logs_dir, &id, scope) {
        Ok(report) => Json(HotspotsResponse { meta, report }).into_response(),
        Err(e) => bad(e),
    }
}

async fn api_get_diagnostics(State(s): State<AppState>, Path(id): Path<String>) -> Response {
    let meta = match read_session_meta(&s.logs_dir, &id) {
        Ok(m) => m,
        Err(e) => return bad(e),
    };
    match read_session_diagnostics(&s.logs_dir, &id) {
        Ok(diagnostics) => Json(DiagnosticsResponse { meta, diagnostics }).into_response(),
        Err(e) => bad(e),
    }
}

async fn api_get_svg(State(s): State<AppState>, Path(id): Path<String>) -> Response {
    match get_or_generate_svg(&s.logs_dir, &id) {
        Ok(svg) => (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "image/svg+xml; charset=utf-8")],
            svg,
        )
            .into_response(),
        Err(e) => bad(e),
    }
}

#[derive(Deserialize)]
struct DiffQuery {
    base: String,
    target: String,
    #[serde(default)]
    limit: Option<usize>,
}

async fn api_diff_sessions(State(s): State<AppState>, Query(q): Query<DiffQuery>) -> Response {
    let limit = q.limit.unwrap_or(25).clamp(1, 200);
    match diff_sessions(&s.logs_dir, &q.base, &q.target, limit) {
        Ok(report) => Json(report).into_response(),
        Err(e) => bad(e),
    }
}

#[derive(Deserialize)]
struct AiPackQuery {
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    scope: Option<String>,
    #[serde(default)]
    errors_only: Option<bool>,
    #[serde(default)]
    compare_with: Option<String>,
}

async fn api_get_ai_pack(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<AiPackQuery>,
) -> Response {
    let mode = FoldedMode::from_query(q.mode.as_deref());
    let scope = FoldedScope::from_query(q.scope.as_deref());
    let errors_only = q.errors_only.unwrap_or(false);
    match build_ai_pack_scoped(
        &s.logs_dir,
        &id,
        mode,
        scope,
        errors_only,
        q.compare_with.as_deref(),
    ) {
        Ok(pack) => Json(pack).into_response(),
        Err(e) => bad(e),
    }
}

async fn api_open_folder(State(s): State<AppState>, Path(id): Path<String>) -> Response {
    let dir = match resolve_session_dir(&s.logs_dir, &id) {
        Ok(d) => d,
        Err(e) => return bad(e),
    };
    #[cfg(target_os = "windows")]
    let res = std::process::Command::new("explorer").arg(&dir).spawn();
    #[cfg(target_os = "macos")]
    let res = std::process::Command::new("open").arg(&dir).spawn();
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    let res = std::process::Command::new("xdg-open").arg(&dir).spawn();

    match res {
        Ok(_) => Json(json!({ "ok": true, "path": dir.to_string_lossy() })).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "ok": false, "error": e.to_string() })),
        )
            .into_response(),
    }
}

//! The portal, carried inside the program. In a debug build the files are read from
//! `portail/dist`, so that `npm run build:portail` is enough to see a change.

use axum::body::Body;
use axum::http::{header, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::Json;
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "../../portail/dist"]
#[allow_missing = true]
struct Files;

fn file(path: &str) -> Option<Response> {
    let f = Files::get(path)?;
    // Built files carry their content in their name; the page itself must stay fresh.
    let keep = if path.starts_with("assets/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    let kind = mime_guess::from_path(path).first_or_octet_stream();
    Some(
        (
            [
                (header::CONTENT_TYPE, kind.as_ref()),
                (header::CACHE_CONTROL, keep),
            ],
            Body::from(f.data.into_owned()),
        )
            .into_response(),
    )
}

/// A file of the portal, or its page for the addresses React Router owns (`/films/abc`).
pub async fn serve(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    if path == "api" || path.starts_with("api/") {
        return (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "code": "NOT_FOUND", "message": "unknown API route" })),
        )
            .into_response();
    }
    if let Some(found) = file(path).filter(|_| !path.is_empty()) {
        return found;
    }
    // A missing script must be a 404, never a page that the browser would run.
    if path.starts_with("assets/") {
        return StatusCode::NOT_FOUND.into_response();
    }
    file("index.html").unwrap_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            "Le portail n'est pas construit : npm run build:portail",
        )
            .into_response()
    })
}

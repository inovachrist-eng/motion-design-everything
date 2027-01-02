//! Built-in curated studio assets catalog endpoint (`GET /api/catalog`).

use crate::{ApiError, AppState};
use axum::extract::Query;
use axum::routing::get;
use axum::{Json, Router};
use ms_core::CoreError;
use ms_films::StudioCatalog;
use serde::Deserialize;

pub fn routes() -> Router<AppState> {
    Router::new().route("/catalog", get(get_catalog))
}

#[derive(Deserialize)]
struct CatalogQuery {
    kind: Option<String>,
    q: Option<String>,
}

async fn get_catalog(Query(query): Query<CatalogQuery>) -> Result<Json<StudioCatalog>, ApiError> {
    let mut catalog = StudioCatalog::builtin();
    if let Some(kind) = query.kind.as_deref() {
        let normalized = kind.trim().to_ascii_lowercase();
        if !normalized.is_empty() {
            if !matches!(normalized.as_str(), "fonts" | "pbr" | "hdri" | "audio") {
                return Err(CoreError::Validation(format!(
                    "invalid catalog kind '{kind}'; expected one of: fonts, pbr, hdri, audio"
                ))
                .into());
            }
            catalog = catalog.filter_kind(&normalized);
        }
    }
    if let Some(q) = query.q.as_deref() {
        catalog = catalog.search(q);
    }
    Ok(Json(catalog))
}

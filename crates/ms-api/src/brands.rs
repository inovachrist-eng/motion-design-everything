//! HTTP API endpoints for reusable Brand Packs.

use crate::{ApiError, AppState};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use ms_films::brand::{BrandPack, BrandStore};
use serde::Serialize;

#[derive(Debug, Serialize)]
struct BrandPackDetail {
    #[serde(flatten)]
    pack: BrandPack,
    mdsl_direction: String,
}

impl BrandPackDetail {
    fn from_pack(pack: BrandPack) -> Self {
        let mdsl_direction = pack.to_mdsl_direction();
        Self {
            pack,
            mdsl_direction,
        }
    }
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/brands", get(list_brands).post(save_brand))
        .route("/brands/{id}", get(get_brand).delete(delete_brand))
}

fn store(state: &AppState) -> BrandStore {
    BrandStore::new(&state.queue.library().places().data)
}

async fn list_brands(State(state): State<AppState>) -> Result<impl IntoResponse, ApiError> {
    let packs = store(&state).list()?;
    Ok(Json(packs))
}

async fn get_brand(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let pack = store(&state).get(&id)?;
    Ok(Json(BrandPackDetail::from_pack(pack)))
}

async fn save_brand(
    State(state): State<AppState>,
    Json(pack): Json<BrandPack>,
) -> Result<impl IntoResponse, ApiError> {
    let saved = store(&state).save(pack)?;
    Ok((StatusCode::CREATED, Json(BrandPackDetail::from_pack(saved))))
}

async fn delete_brand(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    store(&state).delete(&id)?;
    Ok(StatusCode::NO_CONTENT)
}

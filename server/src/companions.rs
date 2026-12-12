use axum::{Json, extract::State, http::HeaderMap};
use serde::Deserialize;
use serde_json::Value;

use crate::{AppState, army::UnitType, auth, companion_service, error::AppError};

#[derive(Deserialize)]
pub struct RecruitHeroRequest {
    pub hero_type: UnitType,
}

pub async fn list_heroes(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(
        companion_service::list_heroes(&state, player_id).await?,
    ))
}

pub async fn recruit_hero(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<RecruitHeroRequest>,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(
        companion_service::recruit_hero(&state, player_id, request.hero_type).await?,
    ))
}

pub async fn list_spirit_beasts(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(
        companion_service::list_spirit_beasts(&state, player_id).await?,
    ))
}

pub async fn inventory(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(companion_service::inventory(&state, player_id).await?))
}

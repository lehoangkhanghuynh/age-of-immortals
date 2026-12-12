use axum::{
    Json,
    extract::{Path, State},
    http::HeaderMap,
};
use serde_json::Value;

use crate::{AppState, auth, error::AppError, expedition_service, world_service};
use expedition_service::StartExpeditionRequest;

pub async fn armies(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(world_service::list_armies(&state, player_id).await?))
}

pub async fn map(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(
        world_service::list_nearby_nodes(&state, player_id).await?,
    ))
}

pub async fn list_expeditions(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(
        expedition_service::list_for_player(&state, player_id).await?,
    ))
}

pub async fn start_expedition(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<StartExpeditionRequest>,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(
        expedition_service::start(&state, player_id, request).await?,
    ))
}

pub async fn claim_expedition(
    State(state): State<AppState>,
    Path(expedition_id): Path<i64>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(
        expedition_service::claim(&state, player_id, expedition_id).await?,
    ))
}

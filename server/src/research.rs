use axum::{
    Json,
    extract::{Path, State},
    http::HeaderMap,
};
use serde_json::Value;

use crate::{AppState, auth, error::AppError, research_service};
use research_service::StartResearchRequest;

pub async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(research_service::list(&state, player_id).await?))
}

pub async fn start(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<StartResearchRequest>,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(
        research_service::start(&state, player_id, request).await?,
    ))
}

pub async fn claim(
    State(state): State<AppState>,
    Path(research_id): Path<i64>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(
        research_service::claim(&state, player_id, research_id).await?,
    ))
}

use axum::{
    Json,
    extract::{Path, State},
    http::HeaderMap,
};
use serde_json::Value;

use crate::{AppState, auth, error::AppError, training_service};
use training_service::StartTrainingRequest;

pub async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(training_service::list(&state, player_id).await?))
}

pub async fn start(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<StartTrainingRequest>,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(
        training_service::start(&state, player_id, request).await?,
    ))
}

pub async fn claim(
    State(state): State<AppState>,
    Path(training_id): Path<i64>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(
        training_service::claim(&state, player_id, training_id).await?,
    ))
}

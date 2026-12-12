use axum::{
    Json,
    extract::{Path, State},
    http::HeaderMap,
};
use serde_json::Value;

use crate::{AppState, auth, building_service, error::AppError};

pub async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(
        building_service::list_for_player(&state, player_id).await?,
    ))
}

pub async fn upgrade(
    State(state): State<AppState>,
    Path(building_id): Path<i64>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(
        building_service::start_upgrade(&state, player_id, building_id).await?,
    ))
}

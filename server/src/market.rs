use axum::{
    Json,
    extract::{Path, State},
    http::HeaderMap,
};
use serde_json::Value;

use crate::{AppState, auth, error::AppError, market_service};
use market_service::CreateListingRequest;

pub async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(market_service::list(&state, player_id).await?))
}

pub async fn create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CreateListingRequest>,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(
        market_service::create(&state, player_id, request).await?,
    ))
}

pub async fn cancel(
    State(state): State<AppState>,
    Path(listing_id): Path<i64>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(
        market_service::cancel(&state, player_id, listing_id).await?,
    ))
}

pub async fn buy(
    State(state): State<AppState>,
    Path(listing_id): Path<i64>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(
        market_service::buy(&state, player_id, listing_id).await?,
    ))
}

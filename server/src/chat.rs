use axum::{Json, extract::State, http::HeaderMap};
use serde::Deserialize;
use serde_json::Value;

use crate::{AppState, auth, chat_service, error::AppError};

#[derive(Deserialize)]
pub struct SendChatRequest {
    pub message: String,
}

pub async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    auth::authenticate(&state, &headers)?;
    Ok(Json(chat_service::list(&state).await?))
}

pub async fn send(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<SendChatRequest>,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(
        chat_service::send(&state, player_id, &request.message).await?,
    ))
}

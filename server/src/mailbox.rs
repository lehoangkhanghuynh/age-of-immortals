use axum::{
    Json,
    extract::{Path, State},
    http::HeaderMap,
};
use serde::Deserialize;
use serde_json::Value;

use crate::{AppState, auth, error::AppError, mailbox_service};

#[derive(Deserialize)]
pub struct CreateSupportTicketRequest {
    pub subject: String,
    pub message: String,
}

pub async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(
        mailbox_service::list_for_player(&state, player_id).await?,
    ))
}

pub async fn mark_as_read(
    State(state): State<AppState>,
    Path(mail_id): Path<i64>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(
        mailbox_service::mark_as_read(&state, player_id, mail_id).await?,
    ))
}

pub async fn create_support_ticket(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CreateSupportTicketRequest>,
) -> Result<Json<Value>, AppError> {
    let player_id = auth::authenticate(&state, &headers)?;
    Ok(Json(
        mailbox_service::create_support_ticket(
            &state,
            player_id,
            &request.subject,
            &request.message,
        )
        .await?,
    ))
}

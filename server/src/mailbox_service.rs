use serde_json::{Value, json};
use sqlx::{query_as, query_scalar};

use crate::{AppState, error::AppError};

const MAX_MAILBOX_MESSAGES: i64 = 100;
const MAX_MAIL_SUBJECT_CHARS: usize = 120;
const MAX_MAIL_BODY_CHARS: usize = 2000;

fn validate_text(value: &str, max_chars: usize, label: &str) -> Result<String, AppError> {
    let value = value.trim();
    let length = value.chars().count();
    if length == 0 || length > max_chars {
        return Err(AppError::BadRequest(format!(
            "{label} phải dài từ 1 đến {max_chars} ký tự"
        )));
    }
    Ok(value.to_string())
}

async fn city_id_for_player(state: &AppState, player_id: i64) -> Result<i64, AppError> {
    query_scalar("SELECT id FROM cities WHERE player_id = $1")
        .bind(player_id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Thành không tồn tại".into()))
}

pub async fn list_for_player(state: &AppState, player_id: i64) -> Result<Value, AppError> {
    let city_id = city_id_for_player(state, player_id).await?;
    let messages: Vec<(i64, String, String, String, String, Option<String>)> = query_as(
        "SELECT id, category, subject, body, created_at::text, read_at::text
         FROM mailbox_messages
         WHERE city_id = $1
         ORDER BY id DESC
         LIMIT $2",
    )
    .bind(city_id)
    .bind(MAX_MAILBOX_MESSAGES)
    .fetch_all(&state.db)
    .await?;
    let support_tickets: Vec<(i64, String, String, String, Option<String>, String)> = query_as(
        "SELECT id, subject, message, status, staff_reply, created_at::text
         FROM support_tickets
         WHERE city_id = $1
         ORDER BY id DESC
         LIMIT $2",
    )
    .bind(city_id)
    .bind(MAX_MAILBOX_MESSAGES)
    .fetch_all(&state.db)
    .await?;

    Ok(json!({
        "messages": messages
            .into_iter()
            .map(|(id, category, subject, body, created_at, read_at)| json!({
                "id": id,
                "category": category,
                "subject": subject,
                "body": body,
                "created_at": created_at,
                "read_at": read_at
            }))
            .collect::<Vec<Value>>(),
        "support_tickets": support_tickets
            .into_iter()
            .map(|(id, subject, message, status, staff_reply, created_at)| json!({
                "id": id,
                "subject": subject,
                "message": message,
                "status": status,
                "staff_reply": staff_reply,
                "created_at": created_at
            }))
            .collect::<Vec<Value>>()
    }))
}

pub async fn mark_as_read(
    state: &AppState,
    player_id: i64,
    mail_id: i64,
) -> Result<Value, AppError> {
    let result: Option<(i64, String)> = query_as(
        "UPDATE mailbox_messages m
         SET read_at = now()
         FROM cities c
         WHERE m.id = $1 AND m.city_id = c.id AND c.player_id = $2
         RETURNING m.id, m.read_at::text",
    )
    .bind(mail_id)
    .bind(player_id)
    .fetch_optional(&state.db)
    .await?;
    let (id, read_at) = result.ok_or_else(|| AppError::NotFound("Thư không tồn tại".into()))?;
    Ok(json!({ "id": id, "read_at": read_at }))
}

pub async fn create_support_ticket(
    state: &AppState,
    player_id: i64,
    subject: &str,
    message: &str,
) -> Result<Value, AppError> {
    let subject = validate_text(subject, MAX_MAIL_SUBJECT_CHARS, "Tiêu đề")?;
    let message = validate_text(message, MAX_MAIL_BODY_CHARS, "Nội dung")?;
    let city_id = city_id_for_player(state, player_id).await?;
    let ticket: (i64, String, String) = query_as(
        "INSERT INTO support_tickets (city_id, subject, message)
         VALUES ($1, $2, $3)
         RETURNING id, status, created_at::text",
    )
    .bind(city_id)
    .bind(subject)
    .bind(message)
    .fetch_one(&state.db)
    .await?;

    Ok(json!({
        "ticket": {
            "id": ticket.0,
            "status": ticket.1,
            "created_at": ticket.2
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn support_text_is_trimmed_and_limited_by_characters() {
        assert_eq!(
            validate_text("  Lỗi game  ", 120, "Tiêu đề").unwrap(),
            "Lỗi game"
        );
        assert!(validate_text("  ", 120, "Tiêu đề").is_err());
        assert!(validate_text(&"x".repeat(121), 120, "Tiêu đề").is_err());
        assert!(validate_text(&"界".repeat(2000), 2000, "Nội dung").is_ok());
    }
}

use serde_json::{Value, json};
use sqlx::{query_as, query_scalar};

use crate::{AppState, error::AppError};

const MAX_CHAT_MESSAGE_CHARS: usize = 300;
const MAX_CHAT_HISTORY: i64 = 100;

fn validate_message(message: &str) -> Result<String, AppError> {
    let message = message.trim();
    let length = message.chars().count();
    if length == 0 || length > MAX_CHAT_MESSAGE_CHARS {
        return Err(AppError::BadRequest(format!(
            "Tin nhắn phải dài từ 1 đến {MAX_CHAT_MESSAGE_CHARS} ký tự"
        )));
    }
    if message
        .chars()
        .any(|character| matches!(character, '\n' | '\r'))
    {
        return Err(AppError::BadRequest(
            "Tin nhắn chỉ được viết trên một dòng".into(),
        ));
    }
    Ok(message.to_string())
}

pub async fn list(state: &AppState) -> Result<Value, AppError> {
    let rows: Vec<(i64, String, String, String)> = query_as(
        "SELECT m.id, p.username, m.message, m.created_at::text
         FROM global_chat_messages m
         JOIN players p ON p.id = m.player_id
         ORDER BY m.id DESC
         LIMIT $1",
    )
    .bind(MAX_CHAT_HISTORY)
    .fetch_all(&state.db)
    .await?;

    let messages: Vec<Value> = rows
        .into_iter()
        .rev()
        .map(|(id, username, message, created_at)| {
            json!({
                "id": id,
                "username": username,
                "message": message,
                "created_at": created_at
            })
        })
        .collect();
    Ok(json!({ "messages": messages }))
}

pub async fn send(state: &AppState, player_id: i64, message: &str) -> Result<Value, AppError> {
    let message = validate_message(message)?;
    let response_message = message.clone();
    let mut tx = state.db.begin().await?;
    let (message_id, created_at): (i64, String) = query_as(
        "INSERT INTO global_chat_messages (player_id, message)
         VALUES ($1, $2)
         RETURNING id, created_at::text",
    )
    .bind(player_id)
    .bind(message)
    .fetch_one(&mut *tx)
    .await?;
    let username: String = query_scalar("SELECT username FROM players WHERE id = $1")
        .bind(player_id)
        .fetch_one(&mut *tx)
        .await?;

    sqlx::query(
        "DELETE FROM global_chat_messages
         WHERE id NOT IN (
             SELECT id FROM global_chat_messages
             ORDER BY id DESC
             LIMIT $1
         )",
    )
    .bind(MAX_CHAT_HISTORY)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(json!({
        "message": {
            "id": message_id,
            "username": username,
            "message": response_message,
            "created_at": created_at
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chat_messages_are_trimmed_and_limited_by_characters() {
        assert_eq!(validate_message("  xin chào  ").unwrap(), "xin chào");
        assert!(validate_message("   ").is_err());
        assert!(validate_message(&"x".repeat(MAX_CHAT_MESSAGE_CHARS + 1)).is_err());
        assert!(validate_message(&"界".repeat(MAX_CHAT_MESSAGE_CHARS)).is_ok());
        assert!(validate_message("hai dòng\nkhông được").is_err());
    }
}

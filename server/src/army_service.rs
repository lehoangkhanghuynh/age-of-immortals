use sqlx::{Postgres, Transaction, query_as};

use crate::{AppState, army::UnitType, error::AppError};

pub async fn recover_ready_wounds(
    tx: &mut Transaction<'_, Postgres>,
    city_id: i64,
) -> Result<(), AppError> {
    let rows: Vec<(String, i64)> = query_as(
        "WITH candidates AS (
             SELECT id
             FROM wounded_units
             WHERE city_id = $1 AND recover_at <= now()
             ORDER BY id
             FOR UPDATE
         ),
         recovered AS (
             DELETE FROM wounded_units wounded
             USING candidates
             WHERE wounded.id = candidates.id
             RETURNING wounded.unit_type, wounded.unit_count
         )
         SELECT unit_type, SUM(unit_count)::bigint
         FROM recovered
         GROUP BY unit_type
         ORDER BY unit_type",
    )
    .bind(city_id)
    .fetch_all(&mut **tx)
    .await?;

    if rows.is_empty() {
        return Ok(());
    }

    let mut healed_summary = Vec::with_capacity(rows.len());
    let mut total_healed = 0_i64;
    for (unit_type_code, count) in rows {
        let unit_type = UnitType::from_code(&unit_type_code).ok_or_else(|| {
            AppError::Internal(anyhow::anyhow!(
                "loại quân không hợp lệ trong wounded_units: {unit_type_code}"
            ))
        })?;
        let count = i32::try_from(count).map_err(|error| {
            AppError::Internal(anyhow::anyhow!(
                "số quân hồi phục vượt giới hạn cho {}: {error}",
                unit_type.as_str()
            ))
        })?;
        let result = sqlx::query(
            "UPDATE army_units
             SET available_count = available_count + $1
             WHERE city_id = $2 AND unit_type = $3",
        )
        .bind(count)
        .bind(city_id)
        .bind(unit_type.as_str())
        .execute(&mut **tx)
        .await?;
        if result.rows_affected() != 1 {
            return Err(AppError::Internal(anyhow::anyhow!(
                "không thể đưa quân hồi phục {} về thành city_id={city_id}",
                unit_type.as_str()
            )));
        }
        total_healed += i64::from(count);
        healed_summary.push(format!("{}: {count}", unit_type.display_name()));
    }

    sqlx::query(
        "INSERT INTO mailbox_messages (city_id, category, subject, body)
         VALUES ($1, 'NOTIFICATION', 'Quân thương tích đã hồi phục', $2)",
    )
    .bind(city_id)
    .bind(format!(
        "Bệnh Viện đã chữa khỏi {total_healed} đơn vị quân ({}) và đưa quân trở lại đội hình.",
        healed_summary.join(", ")
    ))
    .execute(&mut **tx)
    .await?;

    Ok(())
}

pub async fn hospital_level_for_player(state: &AppState, player_id: i64) -> Result<i32, AppError> {
    query_as::<_, (i32,)>(
        "SELECT b.level
         FROM buildings b
         JOIN cities c ON c.id = b.city_id
         WHERE c.player_id = $1 AND b.type = 'HOSPITAL'",
    )
    .bind(player_id)
    .fetch_optional(&state.db)
    .await?
    .map(|(level,)| level)
    .ok_or_else(|| AppError::NotFound("Bệnh Viện không tồn tại".into()))
}

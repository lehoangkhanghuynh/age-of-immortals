use serde_json::{Value, json};
use sqlx::{query_as, query_scalar};

use crate::{
    AppState,
    army::UnitType,
    error::AppError,
    game_balance::{HERO_RECRUITMENT_COST_LINH_THACH, MAX_HERO_COUNT},
};

async fn city_id_for_player(state: &AppState, player_id: i64) -> Result<i64, AppError> {
    query_scalar("SELECT id FROM cities WHERE player_id = $1")
        .bind(player_id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Thành không tồn tại".into()))
}

fn hero_display_name(hero_type: UnitType) -> &'static str {
    match hero_type {
        UnitType::Sword => "Kiếm Tướng",
        UnitType::Spell => "Pháp Tướng",
        UnitType::Body => "Thể Tướng",
    }
}

fn spirit_beast_display_name(beast_type: UnitType) -> &'static str {
    match beast_type {
        UnitType::Sword => "Linh thú Kiếm hệ",
        UnitType::Spell => "Linh thú Pháp hệ",
        UnitType::Body => "Linh thú Thể hệ",
    }
}

async fn hero_rows(state: &AppState, city_id: i64) -> Result<Vec<Value>, AppError> {
    let rows: Vec<(i64, String, i32, bool)> = query_as(
        "SELECT h.id, h.hero_type, h.level,
                NOT EXISTS (
                    SELECT 1 FROM expeditions e
                    WHERE e.hero_id = h.id AND e.status = 'IN_PROGRESS'
                )
         FROM city_heroes h
         WHERE h.city_id = $1
         ORDER BY h.id",
    )
    .bind(city_id)
    .fetch_all(&state.db)
    .await?;

    rows.into_iter()
        .map(|(id, hero_type_code, level, is_available)| {
            let hero_type = UnitType::from_code(&hero_type_code).ok_or_else(|| {
                AppError::Internal(anyhow::anyhow!(
                    "loại tướng không hợp lệ trong city_heroes: {hero_type_code}"
                ))
            })?;
            Ok(json!({
                "id": id,
                "hero_type": hero_type.as_str(),
                "display_name": hero_display_name(hero_type),
                "level": level,
                "is_available": is_available
            }))
        })
        .collect()
}

async fn spirit_beast_rows(state: &AppState, city_id: i64) -> Result<Vec<Value>, AppError> {
    let rows: Vec<(i64, String, i32, bool)> = query_as(
        "SELECT b.id, b.beast_type, b.level,
                NOT EXISTS (
                    SELECT 1 FROM expeditions e
                    WHERE e.spirit_beast_id = b.id AND e.status = 'IN_PROGRESS'
                )
         FROM city_spirit_beasts b
         WHERE b.city_id = $1
         ORDER BY b.id",
    )
    .bind(city_id)
    .fetch_all(&state.db)
    .await?;

    rows.into_iter()
        .map(|(id, beast_type_code, level, is_available)| {
            let beast_type = UnitType::from_code(&beast_type_code).ok_or_else(|| {
                AppError::Internal(anyhow::anyhow!(
                    "loại linh thú không hợp lệ trong city_spirit_beasts: {beast_type_code}"
                ))
            })?;
            Ok(json!({
                "id": id,
                "beast_type": beast_type.as_str(),
                "display_name": spirit_beast_display_name(beast_type),
                "level": level,
                "is_available": is_available
            }))
        })
        .collect()
}

pub async fn list_heroes(state: &AppState, player_id: i64) -> Result<Value, AppError> {
    let city_id = city_id_for_player(state, player_id).await?;
    Ok(json!({ "heroes": hero_rows(state, city_id).await? }))
}

pub async fn recruit_hero(
    state: &AppState,
    player_id: i64,
    hero_type: UnitType,
) -> Result<Value, AppError> {
    let mut tx = state.db.begin().await?;
    let city_id: Option<i64> =
        query_scalar("SELECT id FROM cities WHERE player_id = $1 FOR UPDATE")
            .bind(player_id)
            .fetch_optional(&mut *tx)
            .await?;
    let city_id = city_id.ok_or_else(|| AppError::NotFound("Thành không tồn tại".into()))?;

    let recruitment_tower: Option<(i64,)> = query_as(
        "SELECT id
         FROM buildings
         WHERE city_id = $1 AND type = 'RECRUITMENT_TOWER'",
    )
    .bind(city_id)
    .fetch_optional(&mut *tx)
    .await?;
    recruitment_tower.ok_or_else(|| AppError::NotFound("Tòa Chiêu Mộ không tồn tại".into()))?;

    let hero_count: i64 = query_scalar("SELECT count(*) FROM city_heroes WHERE city_id = $1")
        .bind(city_id)
        .fetch_one(&mut *tx)
        .await?;
    if hero_count >= MAX_HERO_COUNT {
        return Err(AppError::Conflict(format!(
            "Thành đã đạt giới hạn {MAX_HERO_COUNT} tướng"
        )));
    }

    let resource: Option<(i64, f64)> = query_as(
        "SELECT id,
                (amount + rate_per_hour *
                    EXTRACT(EPOCH FROM (now() - last_updated))::float8 / 3600.0)::float8
         FROM resources
         WHERE city_id = $1 AND type = 'LINH_THACH'
         FOR UPDATE",
    )
    .bind(city_id)
    .fetch_optional(&mut *tx)
    .await?;
    let (resource_id, available) = resource.ok_or_else(|| {
        AppError::Internal(anyhow::anyhow!(
            "thiếu dòng LINH_THACH cho city_id={city_id}"
        ))
    })?;
    if available < HERO_RECRUITMENT_COST_LINH_THACH {
        return Err(AppError::Conflict(format!(
            "Không đủ LINH_THACH: cần {}, hiện có {:.2}",
            HERO_RECRUITMENT_COST_LINH_THACH, available
        )));
    }

    sqlx::query("UPDATE resources SET amount = $1, last_updated = now() WHERE id = $2")
        .bind(available - HERO_RECRUITMENT_COST_LINH_THACH)
        .bind(resource_id)
        .execute(&mut *tx)
        .await?;

    let (hero_id, created_at): (i64, String) = query_as(
        "INSERT INTO city_heroes (city_id, hero_type)
         VALUES ($1, $2)
         RETURNING id, created_at::text",
    )
    .bind(city_id)
    .bind(hero_type.as_str())
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(json!({
        "hero": {
            "id": hero_id,
            "hero_type": hero_type.as_str(),
            "display_name": hero_display_name(hero_type),
            "level": 1,
            "is_available": true,
            "created_at": created_at
        },
        "cost": {
            "type": "LINH_THACH",
            "amount": HERO_RECRUITMENT_COST_LINH_THACH
        }
    }))
}

pub async fn list_spirit_beasts(state: &AppState, player_id: i64) -> Result<Value, AppError> {
    let city_id = city_id_for_player(state, player_id).await?;
    Ok(json!({
        "spirit_beasts": spirit_beast_rows(state, city_id).await?
    }))
}

pub async fn inventory(state: &AppState, player_id: i64) -> Result<Value, AppError> {
    let city_id = city_id_for_player(state, player_id).await?;
    let resources: Vec<(String, f64)> = query_as(
        "SELECT type,
                (amount + rate_per_hour *
                    EXTRACT(EPOCH FROM (now() - last_updated))::float8 / 3600.0)::float8
         FROM resources
         WHERE city_id = $1
         ORDER BY id",
    )
    .bind(city_id)
    .fetch_all(&state.db)
    .await?;
    let items: Vec<(String, i64)> = query_as(
        "SELECT item_type, quantity
         FROM inventory_items
         WHERE city_id = $1 AND quantity > 0
         ORDER BY item_type",
    )
    .bind(city_id)
    .fetch_all(&state.db)
    .await?;
    let heroes = hero_rows(state, city_id).await?;
    let spirit_beasts = spirit_beast_rows(state, city_id).await?;

    Ok(json!({
        "resources": resources
            .into_iter()
            .map(|(resource_type, amount)| json!({
                "type": resource_type,
                "amount": amount
            }))
            .collect::<Vec<Value>>(),
        "items": items
            .into_iter()
            .map(|(item_type, quantity)| json!({
                "type": item_type,
                "display_name": if item_type == "YEU_DAN" { "Yêu đan" } else { "Vật phẩm" },
                "quantity": quantity
            }))
            .collect::<Vec<Value>>(),
        "heroes": heroes,
        "spirit_beasts": spirit_beasts
    }))
}

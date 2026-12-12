use serde_json::{Value, json};
use sqlx::{PgPool, query_as};

use crate::{
    AppState,
    army::UnitType,
    error::AppError,
    game_balance::{
        BEAST_NODE_OFFSET, MAP_NODE_LIST_LIMIT, MAP_NODE_SPACING, MAP_SIZE, MAP_VIEW_RADIUS,
        MINE_CAPACITY, MINE_REGEN_PER_HOUR,
    },
};

type NearbyNodeRow = (
    i64,
    i32,
    i32,
    String,
    Option<String>,
    Option<String>,
    i32,
    f64,
    bool,
    Option<String>,
    f64,
);

pub async fn seed_world_nodes(db: &PgPool) -> Result<(), sqlx::Error> {
    let mut tx = db.begin().await?;

    for x in (0..MAP_SIZE).step_by(MAP_NODE_SPACING as usize) {
        for y in (0..MAP_SIZE).step_by(MAP_NODE_SPACING as usize) {
            let resource_type = if ((x / MAP_NODE_SPACING + y / MAP_NODE_SPACING) % 2) == 0 {
                "QUANG_THIET"
            } else {
                "LINH_THACH"
            };
            sqlx::query(
                "INSERT INTO map_nodes
                    (x, y, node_type, resource_type, amount, max_amount, regen_per_hour)
                 VALUES ($1, $2, 'MINE', $3, $4, $4, $5)
                 ON CONFLICT (x, y) DO NOTHING",
            )
            .bind(x)
            .bind(y)
            .bind(resource_type)
            .bind(MINE_CAPACITY)
            .bind(MINE_REGEN_PER_HOUR)
            .execute(&mut *tx)
            .await?;
        }
    }

    for x in (BEAST_NODE_OFFSET..MAP_SIZE).step_by(MAP_NODE_SPACING as usize) {
        for y in (BEAST_NODE_OFFSET..MAP_SIZE).step_by(MAP_NODE_SPACING as usize) {
            let index = ((x / MAP_NODE_SPACING + y / MAP_NODE_SPACING) % 3) as usize;
            let beast_type = UnitType::ALL[index];
            let level = 1 + ((x / MAP_NODE_SPACING + y / MAP_NODE_SPACING) % 10);
            sqlx::query(
                "INSERT INTO map_nodes (x, y, node_type, beast_type, level)
                 VALUES ($1, $2, 'BEAST', $3, $4)
                 ON CONFLICT (x, y) DO NOTHING",
            )
            .bind(x)
            .bind(y)
            .bind(beast_type.as_str())
            .bind(level)
            .execute(&mut *tx)
            .await?;
        }
    }

    tx.commit().await
}

pub async fn list_armies(state: &AppState, player_id: i64) -> Result<Value, AppError> {
    let rows: Vec<(String, i32)> = query_as(
        "SELECT a.unit_type, a.available_count
         FROM army_units a
         JOIN cities c ON c.id = a.city_id
         WHERE c.player_id = $1
         ORDER BY a.unit_type",
    )
    .bind(player_id)
    .fetch_all(&state.db)
    .await?;

    let units: Vec<Value> = rows
        .into_iter()
        .map(|(code, available_count)| {
            let unit_type = UnitType::from_code(&code).ok_or_else(|| {
                AppError::Internal(anyhow::anyhow!(
                    "loại quân không hợp lệ trong database: {code}"
                ))
            })?;
            Ok(json!({
                "type": unit_type.as_str(),
                "display_name": unit_type.display_name(),
                "available_count": available_count
            }))
        })
        .collect::<Result<_, AppError>>()?;

    Ok(json!({ "units": units }))
}

pub async fn list_nearby_nodes(state: &AppState, player_id: i64) -> Result<Value, AppError> {
    let city: Option<(i32, i32)> = query_as("SELECT x, y FROM cities WHERE player_id = $1")
        .bind(player_id)
        .fetch_optional(&state.db)
        .await?;
    let (city_x, city_y) = city.ok_or_else(|| AppError::NotFound("Thành không tồn tại".into()))?;

    let rows: Vec<NearbyNodeRow> = query_as(
        "SELECT n.id, n.x, n.y, n.node_type, n.resource_type, n.beast_type, n.level,
                CASE WHEN n.node_type = 'MINE'
                     THEN LEAST(n.max_amount,
                         n.amount + n.regen_per_hour *
                             EXTRACT(EPOCH FROM (now() - n.last_updated))::float8 / 3600.0)
                     ELSE 0 END::float8,
                CASE WHEN n.node_type = 'MINE'
                     THEN LEAST(n.max_amount,
                         n.amount + n.regen_per_hour *
                             EXTRACT(EPOCH FROM (now() - n.last_updated))::float8 / 3600.0) > 0
                     ELSE n.available_at <= now() END,
                CASE WHEN n.node_type = 'BEAST' AND n.available_at > now()
                     THEN n.available_at::text END,
                sqrt(power((n.x - $1)::float8, 2) + power((n.y - $2)::float8, 2))
         FROM map_nodes n
         WHERE sqrt(power((n.x - $1)::float8, 2) + power((n.y - $2)::float8, 2)) <= $3
         ORDER BY 11, n.id
         LIMIT $4",
    )
    .bind(city_x)
    .bind(city_y)
    .bind(MAP_VIEW_RADIUS)
    .bind(MAP_NODE_LIST_LIMIT)
    .fetch_all(&state.db)
    .await?;

    let nodes: Vec<Value> = rows
        .into_iter()
        .map(
            |(
                id,
                x,
                y,
                node_type,
                resource_type,
                beast_type,
                level,
                available_amount,
                is_available,
                available_at,
                distance,
            )| {
                json!({
                    "id": id,
                    "x": x,
                    "y": y,
                    "node_type": node_type,
                    "resource_type": resource_type,
                    "beast_type": beast_type,
                    "level": level,
                    "available_amount": available_amount,
                    "is_available": is_available,
                    "available_at": available_at,
                    "distance": distance
                })
            },
        )
        .collect();

    Ok(json!({
        "city": { "x": city_x, "y": city_y },
        "nodes": nodes
    }))
}

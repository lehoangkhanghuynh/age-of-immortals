use std::collections::HashMap;

use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::query_as;

use crate::{
    AppState,
    army::UnitType,
    error::AppError,
    game_balance::{
        BEAST_POWER_PER_LEVEL, BEAST_RESPAWN_SECONDS, BEAST_REWARD_PER_LEVEL,
        BODY_SPEED_TILES_PER_HOUR, CARRY_CAPACITY_PER_UNIT, GATHER_DURATION_SECONDS,
        HUNT_DURATION_SECONDS, SPELL_SPEED_TILES_PER_HOUR, SWORD_SPEED_TILES_PER_HOUR, UNIT_POWER,
        travel_seconds,
    },
};

type MapNodeRow = (
    i64,
    i32,
    i32,
    String,
    Option<String>,
    Option<String>,
    i32,
    f64,
    bool,
);
type ExpeditionListRow = (
    i64,
    String,
    String,
    String,
    i32,
    i32,
    Option<String>,
    f64,
    bool,
    String,
    String,
    bool,
);
type ExpeditionClaimRow = (i64, String, String, Option<String>, f64, bool, bool);

#[derive(Deserialize)]
pub struct StartExpeditionRequest {
    pub node_id: i64,
    pub units: HashMap<String, i32>,
}

fn parse_units(input: HashMap<String, i32>) -> Result<HashMap<UnitType, i32>, AppError> {
    let mut units = HashMap::new();
    for (code, count) in input {
        let unit_type = UnitType::from_code(&code)
            .ok_or_else(|| AppError::BadRequest(format!("Loại quân không hợp lệ: {code}")))?;
        if count < 0 {
            return Err(AppError::BadRequest("Số lượng quân không được âm".into()));
        }
        if count > 0 {
            units.insert(unit_type, count);
        }
    }

    if units.is_empty() {
        return Err(AppError::BadRequest(
            "Cần chọn ít nhất một đơn vị quân".into(),
        ));
    }
    Ok(units)
}

fn unit_speed(unit_type: UnitType) -> f64 {
    match unit_type {
        UnitType::Sword => SWORD_SPEED_TILES_PER_HOUR,
        UnitType::Spell => SPELL_SPEED_TILES_PER_HOUR,
        UnitType::Body => BODY_SPEED_TILES_PER_HOUR,
    }
}

fn hunt_power(units: &HashMap<UnitType, i32>, beast_type: UnitType) -> f64 {
    units
        .iter()
        .map(|(unit_type, count)| {
            f64::from(*count) * f64::from(UNIT_POWER) * unit_type.counter_multiplier(beast_type)
        })
        .sum()
}

pub async fn start(
    state: &AppState,
    player_id: i64,
    request: StartExpeditionRequest,
) -> Result<Value, AppError> {
    let units = parse_units(request.units)?;
    let mut tx = state.db.begin().await?;

    let city: Option<(i64, i32, i32)> =
        query_as("SELECT id, x, y FROM cities WHERE player_id = $1")
            .bind(player_id)
            .fetch_optional(&mut *tx)
            .await?;
    let (city_id, city_x, city_y) =
        city.ok_or_else(|| AppError::NotFound("Thành không tồn tại".into()))?;

    let army_rows: Vec<(String, i32)> = query_as(
        "SELECT unit_type, available_count
         FROM army_units
         WHERE city_id = $1
         ORDER BY unit_type
         FOR UPDATE",
    )
    .bind(city_id)
    .fetch_all(&mut *tx)
    .await?;

    let available: HashMap<UnitType, i32> = army_rows
        .into_iter()
        .map(|(code, count)| {
            UnitType::from_code(&code)
                .map(|unit_type| (unit_type, count))
                .ok_or_else(|| {
                    AppError::Internal(anyhow::anyhow!(
                        "loại quân không hợp lệ trong database: {code}"
                    ))
                })
        })
        .collect::<Result<_, _>>()?;

    for (unit_type, count) in &units {
        let available_count = available.get(unit_type).ok_or_else(|| {
            AppError::Internal(anyhow::anyhow!(
                "thiếu dòng quân {} cho city_id={city_id}",
                unit_type.as_str()
            ))
        })?;
        if count > available_count {
            return Err(AppError::Conflict(format!(
                "Không đủ {}: cần {}, hiện có {}",
                unit_type.display_name(),
                count,
                available_count
            )));
        }
    }

    let node: Option<MapNodeRow> = query_as(
        "SELECT id, x, y, node_type, resource_type, beast_type, level,
                    CASE WHEN node_type = 'MINE'
                         THEN LEAST(max_amount,
                             amount + regen_per_hour *
                                 EXTRACT(EPOCH FROM (now() - last_updated))::float8 / 3600.0)
                         ELSE 0 END::float8,
                    available_at > now()
             FROM map_nodes
             WHERE id = $1
             FOR UPDATE",
    )
    .bind(request.node_id)
    .fetch_optional(&mut *tx)
    .await?;
    let (node_id, node_x, node_y, node_type, resource, beast, level, node_amount, reserved) =
        node.ok_or_else(|| AppError::NotFound("Mục tiêu trên bản đồ không tồn tại".into()))?;

    let total_units: i64 = units.values().map(|count| i64::from(*count)).sum();
    let cargo_capacity = total_units as f64 * CARRY_CAPACITY_PER_UNIT;
    let speed = UnitType::ALL
        .iter()
        .filter(|unit_type| units.contains_key(unit_type))
        .map(|unit_type| unit_speed(*unit_type))
        .fold(f64::INFINITY, f64::min);
    let distance = f64::from(node_x - city_x).hypot(f64::from(node_y - city_y));
    let travel_time = travel_seconds(distance, speed);

    let (mission_type, resource_type, resource_amount, success, activity_duration) = match node_type
        .as_str()
    {
        "MINE" => {
            let resource_type = resource.ok_or_else(|| {
                AppError::Internal(anyhow::anyhow!(
                    "mỏ map_node_id={node_id} thiếu resource_type"
                ))
            })?;
            if node_amount <= 0.0 {
                return Err(AppError::Conflict("Mỏ hiện đã cạn".into()));
            }
            let quantity = node_amount.min(cargo_capacity);
            sqlx::query(
                "UPDATE map_nodes
                     SET amount = $1, last_updated = now()
                     WHERE id = $2",
            )
            .bind(node_amount - quantity)
            .bind(node_id)
            .execute(&mut *tx)
            .await?;
            (
                "GATHER",
                Some(resource_type),
                quantity,
                true,
                GATHER_DURATION_SECONDS,
            )
        }
        "BEAST" => {
            if reserved {
                return Err(AppError::Conflict(
                    "Yêu thú đang hồi phục hoặc có đội quân khác đang săn".into(),
                ));
            }
            let beast_type = beast
                .as_deref()
                .and_then(UnitType::from_code)
                .ok_or_else(|| {
                    AppError::Internal(anyhow::anyhow!(
                        "yêu thú map_node_id={node_id} thiếu beast_type"
                    ))
                })?;
            let power = hunt_power(&units, beast_type);
            let success = power >= f64::from(level * BEAST_POWER_PER_LEVEL);
            let reward = if success {
                f64::from(level) * BEAST_REWARD_PER_LEVEL
            } else {
                0.0
            };
            (
                "HUNT",
                success.then(|| "TINH_THE".to_string()),
                reward,
                success,
                HUNT_DURATION_SECONDS,
            )
        }
        _ => {
            return Err(AppError::Internal(anyhow::anyhow!(
                "loại map node không hợp lệ: {node_type}"
            )));
        }
    };

    let return_after = travel_time * 2 + activity_duration;
    let arrive_after = travel_time;
    let (expedition_id, launched_at, arrive_at, return_at): (i64, String, String, String) =
        query_as(
            "INSERT INTO expeditions
                (city_id, node_id, mission_type, resource_type, resource_amount, success,
                 arrive_at, return_at)
             VALUES ($1, $2, $3, $4, $5, $6,
                     now() + make_interval(secs => $7::double precision),
                     now() + make_interval(secs => $8::double precision))
             RETURNING id, launched_at::text, arrive_at::text, return_at::text",
        )
        .bind(city_id)
        .bind(node_id)
        .bind(mission_type)
        .bind(resource_type.as_deref())
        .bind(resource_amount)
        .bind(success)
        .bind(arrive_after as f64)
        .bind(return_after as f64)
        .fetch_one(&mut *tx)
        .await?;

    for unit_type in UnitType::ALL {
        if let Some(count) = units.get(&unit_type) {
            let result = sqlx::query(
                "UPDATE army_units
                 SET available_count = available_count - $1
                 WHERE city_id = $2 AND unit_type = $3",
            )
            .bind(count)
            .bind(city_id)
            .bind(unit_type.as_str())
            .execute(&mut *tx)
            .await?;
            if result.rows_affected() != 1 {
                return Err(AppError::Internal(anyhow::anyhow!(
                    "không cập nhật được quân {} của city_id={city_id}",
                    unit_type.as_str()
                )));
            }

            sqlx::query(
                "INSERT INTO expedition_units (expedition_id, city_id, unit_type, unit_count)
                 VALUES ($1, $2, $3, $4)",
            )
            .bind(expedition_id)
            .bind(city_id)
            .bind(unit_type.as_str())
            .bind(count)
            .execute(&mut *tx)
            .await?;
        }
    }

    if node_type == "BEAST" {
        let reserved_seconds = return_after + if success { BEAST_RESPAWN_SECONDS } else { 0 };
        sqlx::query(
            "UPDATE map_nodes
             SET available_at = now() + make_interval(secs => $1::double precision)
             WHERE id = $2",
        )
        .bind(reserved_seconds as f64)
        .bind(node_id)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    let selected_units: Vec<Value> = UnitType::ALL
        .iter()
        .filter_map(|unit_type| {
            units.get(unit_type).map(|count| {
                json!({
                    "type": unit_type.as_str(),
                    "count": count
                })
            })
        })
        .collect();

    Ok(json!({
        "expedition": {
            "id": expedition_id,
            "mission_type": mission_type,
            "status": "IN_PROGRESS",
            "target": {
                "id": node_id,
                "x": node_x,
                "y": node_y,
                "type": node_type,
                "level": level
            },
            "units": selected_units,
            "success": success,
            "resource_type": resource_type,
            "resource_amount": resource_amount,
            "launched_at": launched_at,
            "arrive_at": arrive_at,
            "return_at": return_at
        }
    }))
}

pub async fn list_for_player(state: &AppState, player_id: i64) -> Result<Value, AppError> {
    let rows: Vec<ExpeditionListRow> = query_as(
        "SELECT e.id, e.mission_type, e.status, n.node_type, n.x, n.y,
                e.resource_type, e.resource_amount, e.success,
                e.arrive_at::text, e.return_at::text,
                e.status = 'IN_PROGRESS' AND e.return_at <= now()
         FROM expeditions e
         JOIN cities c ON c.id = e.city_id
         JOIN map_nodes n ON n.id = e.node_id
         WHERE c.player_id = $1
         ORDER BY e.id DESC
         LIMIT 20",
    )
    .bind(player_id)
    .fetch_all(&state.db)
    .await?;

    let expeditions: Vec<Value> = rows
        .into_iter()
        .map(
            |(
                id,
                mission_type,
                status,
                node_type,
                x,
                y,
                resource_type,
                resource_amount,
                success,
                arrive_at,
                return_at,
                can_claim,
            )| {
                json!({
                    "id": id,
                    "mission_type": mission_type,
                    "status": status,
                    "target": { "type": node_type, "x": x, "y": y },
                    "resource_type": resource_type,
                    "resource_amount": resource_amount,
                    "success": success,
                    "arrive_at": arrive_at,
                    "return_at": return_at,
                    "can_claim": can_claim
                })
            },
        )
        .collect();

    Ok(json!({ "expeditions": expeditions }))
}

pub async fn claim(
    state: &AppState,
    player_id: i64,
    expedition_id: i64,
) -> Result<Value, AppError> {
    let mut tx = state.db.begin().await?;
    let expedition: Option<ExpeditionClaimRow> = query_as(
        "SELECT e.city_id, e.mission_type, e.status, e.resource_type, e.resource_amount,
                e.success, e.return_at > now()
         FROM expeditions e
         JOIN cities c ON c.id = e.city_id
         WHERE e.id = $1 AND c.player_id = $2
         FOR UPDATE OF e",
    )
    .bind(expedition_id)
    .bind(player_id)
    .fetch_optional(&mut *tx)
    .await?;
    let (city_id, mission_type, status, resource_type, resource_amount, success, not_returned) =
        expedition.ok_or_else(|| AppError::NotFound("Đợt hành quân không tồn tại".into()))?;

    if status != "IN_PROGRESS" {
        return Err(AppError::Conflict(
            "Đợt hành quân này đã nhận kết quả".into(),
        ));
    }
    if not_returned {
        return Err(AppError::Conflict(
            "Quân chưa trở về, chưa thể nhận kết quả".into(),
        ));
    }

    let units: Vec<(String, i32)> = query_as(
        "SELECT unit_type, unit_count
         FROM expedition_units
         WHERE expedition_id = $1
         ORDER BY unit_type",
    )
    .bind(expedition_id)
    .fetch_all(&mut *tx)
    .await?;
    if units.is_empty() {
        return Err(AppError::Internal(anyhow::anyhow!(
            "expedition_id={expedition_id} không có quân được lưu"
        )));
    }

    for (unit_type, count) in &units {
        let result = sqlx::query(
            "UPDATE army_units
             SET available_count = available_count + $1
             WHERE city_id = $2 AND unit_type = $3",
        )
        .bind(count)
        .bind(city_id)
        .bind(unit_type)
        .execute(&mut *tx)
        .await?;
        if result.rows_affected() != 1 {
            return Err(AppError::Internal(anyhow::anyhow!(
                "không hoàn quân {} của expedition_id={expedition_id}",
                unit_type
            )));
        }
    }

    if let Some(resource_type) = resource_type.as_deref() {
        let result = sqlx::query(
            "UPDATE resources
             SET amount = amount
                     + rate_per_hour *
                         EXTRACT(EPOCH FROM (now() - last_updated))::float8 / 3600.0
                     + $1,
                 last_updated = now()
             WHERE city_id = $2 AND type = $3",
        )
        .bind(resource_amount)
        .bind(city_id)
        .bind(resource_type)
        .execute(&mut *tx)
        .await?;
        if result.rows_affected() != 1 {
            return Err(AppError::Internal(anyhow::anyhow!(
                "thiếu dòng tài nguyên {resource_type} cho city_id={city_id}"
            )));
        }
    }

    sqlx::query(
        "UPDATE expeditions
         SET status = 'CLAIMED', claimed_at = now()
         WHERE id = $1",
    )
    .bind(expedition_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(json!({
        "expedition": {
            "id": expedition_id,
            "mission_type": mission_type,
            "status": "CLAIMED",
            "success": success,
            "resource_type": resource_type,
            "resource_amount": resource_amount
        },
        "units_returned": units
            .into_iter()
            .map(|(unit_type, count)| json!({ "type": unit_type, "count": count }))
            .collect::<Vec<Value>>()
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn march_rejects_empty_or_unknown_units() {
        assert!(parse_units(HashMap::new()).is_err());
        assert!(parse_units(HashMap::from([("UNKNOWN".into(), 1)])).is_err());
    }

    #[test]
    fn hunt_power_applies_counter_multipliers() {
        let units = HashMap::from([
            (UnitType::Sword, 10),
            (UnitType::Spell, 10),
            (UnitType::Body, 10),
        ]);

        assert_eq!(hunt_power(&units, UnitType::Spell), 325.0);
    }
}

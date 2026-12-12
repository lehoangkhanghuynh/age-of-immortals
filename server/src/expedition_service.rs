use std::collections::HashMap;

use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{query_as, query_scalar};

use crate::{
    AppState,
    army::UnitType,
    army_service::recover_ready_wounds,
    error::AppError,
    game_balance::{
        BEAST_POWER_PER_LEVEL, BEAST_RESPAWN_SECONDS, BEAST_REWARD_PER_LEVEL,
        BODY_SPEED_TILES_PER_HOUR, CARRY_CAPACITY_PER_UNIT, HUNT_DURATION_SECONDS,
        SPELL_SPEED_TILES_PER_HOUR, SWORD_SPEED_TILES_PER_HOUR, UNIT_POWER,
        expedition_companion_multiplier, gathering_capacity_multiplier, gathering_duration_seconds,
        hospital_heal_seconds, travel_seconds, unit_power_multiplier, wounded_troop_count,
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
    i32,
    String,
    String,
    bool,
);
type ExpeditionClaimRow = (i64, String, String, Option<String>, f64, bool, bool);

#[derive(Deserialize)]
pub struct StartExpeditionRequest {
    pub node_id: i64,
    pub units: HashMap<String, i32>,
    pub hero_id: Option<i64>,
    pub spirit_beast_id: Option<i64>,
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

fn hunt_power(units: &HashMap<UnitType, i32>, beast_type: UnitType, power_multiplier: f64) -> f64 {
    units
        .iter()
        .map(|(unit_type, count)| {
            f64::from(*count)
                * f64::from(UNIT_POWER)
                * unit_type.counter_multiplier(beast_type)
                * power_multiplier
        })
        .sum()
}

fn distribute_wounded_units(
    units: &HashMap<UnitType, i32>,
    wounded_count: i64,
) -> HashMap<UnitType, i32> {
    let total_units: i64 = units.values().map(|count| i64::from(*count)).sum();
    if total_units <= 0 || wounded_count <= 0 {
        return HashMap::new();
    }

    let wounded_count = wounded_count.min(total_units);
    let mut allocations = Vec::new();
    let mut assigned = 0_i64;
    for unit_type in UnitType::ALL {
        if let Some(count) = units.get(&unit_type) {
            let scaled_count = wounded_count * i64::from(*count);
            let base_count = (scaled_count / total_units) as i32;
            let remainder = scaled_count % total_units;
            assigned += i64::from(base_count);
            allocations.push((unit_type, *count, base_count, remainder));
        }
    }
    allocations.sort_by_key(|allocation| std::cmp::Reverse(allocation.3));

    let mut remaining = wounded_count - assigned;
    let mut wounded = HashMap::new();
    for (unit_type, deployed_count, base_count, _) in allocations {
        let additional = if remaining > 0 && base_count < deployed_count {
            remaining -= 1;
            1
        } else {
            0
        };
        let count = base_count + additional;
        if count > 0 {
            wounded.insert(unit_type, count);
        }
    }
    wounded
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
    recover_ready_wounds(&mut tx, city_id).await?;

    if let Some(hero_id) = request.hero_id {
        let hero: Option<(i32,)> = query_as(
            "SELECT level
             FROM city_heroes
             WHERE id = $1 AND city_id = $2
             FOR UPDATE",
        )
        .bind(hero_id)
        .bind(city_id)
        .fetch_optional(&mut *tx)
        .await?;
        if hero.is_none() {
            return Err(AppError::NotFound("Tướng không thuộc thành của bạn".into()));
        }
        let assigned: Option<(i64,)> = query_as(
            "SELECT id
             FROM expeditions
             WHERE hero_id = $1 AND status = 'IN_PROGRESS'
             LIMIT 1",
        )
        .bind(hero_id)
        .fetch_optional(&mut *tx)
        .await?;
        if assigned.is_some() {
            return Err(AppError::Conflict(
                "Tướng đang tham gia một đợt hành quân".into(),
            ));
        }
    }

    let spirit_beast_level = if let Some(spirit_beast_id) = request.spirit_beast_id {
        let spirit_beast: Option<(i32,)> = query_as(
            "SELECT level
             FROM city_spirit_beasts
             WHERE id = $1 AND city_id = $2
             FOR UPDATE",
        )
        .bind(spirit_beast_id)
        .bind(city_id)
        .fetch_optional(&mut *tx)
        .await?;
        let (level,) = spirit_beast
            .ok_or_else(|| AppError::NotFound("Linh thú không thuộc thành của bạn".into()))?;
        let assigned: Option<(i64,)> = query_as(
            "SELECT id
             FROM expeditions
             WHERE spirit_beast_id = $1 AND status = 'IN_PROGRESS'
             LIMIT 1",
        )
        .bind(spirit_beast_id)
        .fetch_optional(&mut *tx)
        .await?;
        if assigned.is_some() {
            return Err(AppError::Conflict(
                "Linh thú đang tham gia một đợt hành quân".into(),
            ));
        }
        Some(level)
    } else {
        None
    };

    let research_rows: Vec<(String, i32)> = query_as(
        "SELECT research_type, level
         FROM city_research
         WHERE city_id = $1
         ORDER BY research_type
         FOR SHARE",
    )
    .bind(city_id)
    .fetch_all(&mut *tx)
    .await?;
    let research_levels: HashMap<String, i32> = research_rows.into_iter().collect();
    let gathering_level = research_levels.get("GATHERING").copied().ok_or_else(|| {
        AppError::Internal(anyhow::anyhow!(
            "thiếu nghiên cứu GATHERING cho city_id={city_id}"
        ))
    })?;
    let military_level = research_levels.get("MILITARY").copied().ok_or_else(|| {
        AppError::Internal(anyhow::anyhow!(
            "thiếu nghiên cứu MILITARY cho city_id={city_id}"
        ))
    })?;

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
    let companion_multiplier =
        expedition_companion_multiplier(request.hero_id.is_some(), spirit_beast_level);
    let cargo_capacity = total_units as f64
        * CARRY_CAPACITY_PER_UNIT
        * gathering_capacity_multiplier(gathering_level)
        * companion_multiplier;
    let power_multiplier = unit_power_multiplier(military_level) * companion_multiplier;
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
                gathering_duration_seconds(quantity, total_units, level),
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
            let power = hunt_power(&units, beast_type, power_multiplier);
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
                     activity_duration_seconds, hero_id, spirit_beast_id,
                 arrive_at, return_at)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9,
                         now() + make_interval(secs => $10::double precision),
                         now() + make_interval(secs => $11::double precision))
             RETURNING id, launched_at::text, arrive_at::text, return_at::text",
        )
        .bind(city_id)
        .bind(node_id)
        .bind(mission_type)
        .bind(resource_type.as_deref())
        .bind(resource_amount)
        .bind(success)
        .bind(activity_duration)
        .bind(request.hero_id)
        .bind(request.spirit_beast_id)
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
            "activity_duration_seconds": activity_duration,
            "hero_id": request.hero_id,
            "spirit_beast_id": request.spirit_beast_id,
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
                e.activity_duration_seconds,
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
                activity_duration_seconds,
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
                    "activity_duration_seconds": activity_duration_seconds,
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

    let unit_counts: HashMap<UnitType, i32> = units
        .iter()
        .map(|(code, count)| {
            UnitType::from_code(code)
                .map(|unit_type| (unit_type, *count))
                .ok_or_else(|| {
                    AppError::Internal(anyhow::anyhow!(
                        "loại quân không hợp lệ trong expedition_id={expedition_id}: {code}"
                    ))
                })
        })
        .collect::<Result<_, _>>()?;
    let total_troops: i64 = unit_counts.values().map(|count| i64::from(*count)).sum();
    let wounded_count = if mission_type == "HUNT" {
        wounded_troop_count(total_troops, success)
    } else {
        0
    };
    let wounded_by_type = distribute_wounded_units(&unit_counts, wounded_count);
    let hospital_level = if wounded_count > 0 {
        Some(
            query_scalar::<_, i32>(
                "SELECT level
                 FROM buildings
                 WHERE city_id = $1 AND type = 'HOSPITAL'
                 FOR SHARE",
            )
            .bind(city_id)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or_else(|| AppError::NotFound("Bệnh Viện không tồn tại".into()))?,
        )
    } else {
        None
    };
    let heal_seconds = hospital_level.map(hospital_heal_seconds);
    let mut units_returned = Vec::new();
    let mut units_wounded = Vec::new();
    let mut wound_summary = Vec::new();

    for (unit_type, deployed_count) in UnitType::ALL
        .iter()
        .filter_map(|unit_type| unit_counts.get(unit_type).map(|count| (*unit_type, *count)))
    {
        let wounded = wounded_by_type.get(&unit_type).copied().unwrap_or_default();
        let returned = deployed_count - wounded;
        if returned > 0 {
            let result = sqlx::query(
                "UPDATE army_units
                 SET available_count = available_count + $1
                 WHERE city_id = $2 AND unit_type = $3",
            )
            .bind(returned)
            .bind(city_id)
            .bind(unit_type.as_str())
            .execute(&mut *tx)
            .await?;
            if result.rows_affected() != 1 {
                return Err(AppError::Internal(anyhow::anyhow!(
                    "không hoàn quân {} của expedition_id={expedition_id}",
                    unit_type.as_str()
                )));
            }
        }
        units_returned.push(json!({
            "type": unit_type.as_str(),
            "count": returned
        }));

        if wounded > 0 {
            let recovery_at: String = query_scalar(
                "INSERT INTO wounded_units
                    (city_id, unit_type, unit_count, recover_at, source_expedition_id)
                 VALUES ($1, $2, $3,
                         now() + make_interval(secs => $4::double precision), $5)
                 RETURNING recover_at::text",
            )
            .bind(city_id)
            .bind(unit_type.as_str())
            .bind(wounded)
            .bind(heal_seconds.unwrap_or_default() as f64)
            .bind(expedition_id)
            .fetch_one(&mut *tx)
            .await?;
            units_wounded.push(json!({
                "type": unit_type.as_str(),
                "count": wounded,
                "recover_at": recovery_at
            }));
            wound_summary.push(format!("{}: {wounded}", unit_type.display_name()));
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

    let captured_spirit_beast = if mission_type == "HUNT" && success {
        let beast: Option<(Option<String>, i32)> = query_as(
            "SELECT n.beast_type, n.level
             FROM map_nodes n
             JOIN expeditions e ON e.node_id = n.id
             WHERE e.id = $1",
        )
        .bind(expedition_id)
        .fetch_optional(&mut *tx)
        .await?;
        let (beast_type_code, level) =
            beast.ok_or_else(|| AppError::NotFound("Yêu thú mục tiêu không tồn tại".into()))?;
        let beast_type = beast_type_code
            .as_deref()
            .and_then(UnitType::from_code)
            .ok_or_else(|| {
                AppError::Internal(anyhow::anyhow!(
                    "yêu thú trong expedition_id={expedition_id} thiếu beast_type"
                ))
            })?;
        let spirit_beast_id: i64 = query_scalar(
            "INSERT INTO city_spirit_beasts (city_id, beast_type, level)
             VALUES ($1, $2, $3)
             RETURNING id",
        )
        .bind(city_id)
        .bind(beast_type.as_str())
        .bind(level)
        .fetch_one(&mut *tx)
        .await?;
        sqlx::query(
            "INSERT INTO inventory_items (city_id, item_type, quantity)
             VALUES ($1, 'YEU_DAN', 1)
             ON CONFLICT (city_id, item_type)
             DO UPDATE SET quantity = inventory_items.quantity + 1,
                           updated_at = now()",
        )
        .bind(city_id)
        .execute(&mut *tx)
        .await?;

        Some(json!({
            "id": spirit_beast_id,
            "beast_type": beast_type.as_str(),
            "display_name": match beast_type {
                UnitType::Sword => "Linh thú Kiếm hệ",
                UnitType::Spell => "Linh thú Pháp hệ",
                UnitType::Body => "Linh thú Thể hệ",
            },
            "level": level
        }))
    } else {
        None
    };

    let (category, subject, body) = if mission_type == "HUNT" {
        let outcome = if success {
            "chiến thắng"
        } else {
            "thất bại"
        };
        let wound_message = if wounded_count > 0 {
            format!(
                "{} đơn vị bị thương ({}); Bệnh Viện cấp {} dự kiến chữa khỏi sau {} giây. Không có lính tử trận.",
                wounded_count,
                wound_summary.join(", "),
                hospital_level.unwrap_or_default(),
                heal_seconds.unwrap_or_default()
            )
        } else {
            "Không có lính bị thương.".into()
        };
        (
            "BATTLE",
            if success {
                "Chiến tích săn yêu thú"
            } else {
                "Báo cáo săn yêu thú"
            },
            format!(
                "Đội quân đã {outcome}. {wound_message}{}",
                if success {
                    format!(
                        " Nhận được {resource_amount:.0} {}.",
                        resource_type.as_deref().unwrap_or("TINH_THE")
                    )
                } else {
                    String::new()
                }
            ),
        )
    } else {
        (
            "NOTIFICATION",
            "Đội khai thác đã trở về",
            format!(
                "Đã thu thập {:.0} {}. Quặng được cộng vào kho khi nhận báo cáo.",
                resource_amount,
                resource_type.as_deref().unwrap_or("tài nguyên")
            ),
        )
    };
    sqlx::query(
        "INSERT INTO mailbox_messages (city_id, category, subject, body)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(city_id)
    .bind(category)
    .bind(subject)
    .bind(body)
    .execute(&mut *tx)
    .await?;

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
        "units_returned": units_returned,
        "units_wounded": units_wounded,
        "captured_spirit_beast": captured_spirit_beast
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

        assert_eq!(hunt_power(&units, UnitType::Spell, 1.0), 325.0);
    }

    #[test]
    fn military_research_increases_hunt_power() {
        let units = HashMap::from([(UnitType::Spell, 10)]);

        assert_eq!(hunt_power(&units, UnitType::Body, 1.05), 157.5);
    }

    #[test]
    fn wounded_troops_are_distributed_without_exceeding_deployed_units() {
        let units = HashMap::from([
            (UnitType::Sword, 10),
            (UnitType::Spell, 10),
            (UnitType::Body, 10),
        ]);
        let wounded = distribute_wounded_units(&units, 3);

        assert_eq!(wounded.values().sum::<i32>(), 3);
        assert!(
            wounded
                .iter()
                .all(|(unit_type, count)| *count <= units[unit_type])
        );
        assert_eq!(wounded.get(&UnitType::Sword), Some(&1));
        assert_eq!(wounded.get(&UnitType::Spell), Some(&1));
        assert_eq!(wounded.get(&UnitType::Body), Some(&1));
    }
}

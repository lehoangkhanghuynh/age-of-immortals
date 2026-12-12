use std::collections::HashMap;

use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::query_as;

use crate::{
    AppState,
    army::UnitType,
    error::AppError,
    game_balance::{ResourceCost, army_training_plan},
};

#[derive(Deserialize)]
pub struct StartTrainingRequest {
    pub building_id: i64,
    pub unit_type: UnitType,
    pub unit_count: i32,
}

fn required_hall_type(unit_type: UnitType) -> &'static str {
    match unit_type {
        UnitType::Sword => "SWORD_HALL",
        UnitType::Spell => "SPELL_HALL",
        UnitType::Body => "BODY_HALL",
    }
}

fn validate_hall_type(unit_type: UnitType, building_type: &str) -> Result<(), AppError> {
    if building_type == required_hall_type(unit_type) {
        Ok(())
    } else {
        Err(AppError::BadRequest(
            "Loại quân không tương ứng với nhà huấn luyện đã chọn".into(),
        ))
    }
}

fn validate_affordability(
    costs: &[ResourceCost],
    available: &HashMap<String, f64>,
) -> Result<(), AppError> {
    for cost in costs {
        let amount = available.get(cost.resource_type).ok_or_else(|| {
            AppError::Internal(anyhow::anyhow!(
                "thiếu dòng tài nguyên {}",
                cost.resource_type
            ))
        })?;
        if amount < &cost.amount {
            return Err(AppError::Conflict(format!(
                "Không đủ {}: cần {}, hiện có {:.2}",
                cost.resource_type, cost.amount, amount
            )));
        }
    }
    Ok(())
}

pub async fn start(
    state: &AppState,
    player_id: i64,
    request: StartTrainingRequest,
) -> Result<Value, AppError> {
    let plan = army_training_plan(request.unit_count)
        .ok_or_else(|| AppError::BadRequest("Số lượng huấn luyện phải từ 1 đến 100".into()))?;

    let mut tx = state.db.begin().await?;
    let city: Option<(i64,)> = query_as("SELECT id FROM cities WHERE player_id = $1 FOR UPDATE")
        .bind(player_id)
        .fetch_optional(&mut *tx)
        .await?;
    let (city_id,) = city.ok_or_else(|| AppError::NotFound("Thành không tồn tại".into()))?;

    let training_hall: Option<(String,)> = query_as(
        "SELECT b.type
         FROM buildings b
         JOIN cities c ON c.id = b.city_id
         WHERE b.id = $1 AND b.city_id = $2 AND c.player_id = $3",
    )
    .bind(request.building_id)
    .bind(city_id)
    .bind(player_id)
    .fetch_optional(&mut *tx)
    .await?;
    let (building_type,) =
        training_hall.ok_or_else(|| AppError::NotFound("Nhà huấn luyện không tồn tại".into()))?;
    validate_hall_type(request.unit_type, &building_type)?;

    let active_training: Option<(i64,)> = query_as(
        "SELECT id
         FROM army_training
         WHERE city_id = $1 AND status = 'IN_PROGRESS'
         LIMIT 1
         FOR UPDATE",
    )
    .bind(city_id)
    .fetch_optional(&mut *tx)
    .await?;
    if active_training.is_some() {
        return Err(AppError::Conflict(
            "Thành đang có một đợt huấn luyện chưa nhận kết quả".into(),
        ));
    }

    let resource_rows: Vec<(i64, String, f64)> = query_as(
        "SELECT id, type,
                (amount + rate_per_hour *
                    EXTRACT(EPOCH FROM (now() - last_updated))::float8 / 3600.0)::float8
         FROM resources
         WHERE city_id = $1
         ORDER BY id
         FOR UPDATE",
    )
    .bind(city_id)
    .fetch_all(&mut *tx)
    .await?;
    let resources: HashMap<String, (i64, f64)> = resource_rows
        .into_iter()
        .map(|(id, resource_type, amount)| (resource_type, (id, amount)))
        .collect();
    let available: HashMap<String, f64> = resources
        .iter()
        .map(|(resource_type, (_, amount))| (resource_type.clone(), *amount))
        .collect();
    validate_affordability(&plan.costs, &available)?;

    for cost in &plan.costs {
        let (resource_id, amount) = resources.get(cost.resource_type).ok_or_else(|| {
            AppError::Internal(anyhow::anyhow!(
                "thiếu dòng tài nguyên {} cho city_id={city_id}",
                cost.resource_type
            ))
        })?;
        let result = sqlx::query(
            "UPDATE resources
             SET amount = $1, last_updated = now()
             WHERE id = $2",
        )
        .bind(amount - cost.amount)
        .bind(resource_id)
        .execute(&mut *tx)
        .await?;
        if result.rows_affected() != 1 {
            return Err(AppError::Internal(anyhow::anyhow!(
                "không cập nhật được resource_id={resource_id}"
            )));
        }
    }

    let (training_id, started_at, finish_at): (i64, String, String) = query_as(
        "INSERT INTO army_training (city_id, unit_type, unit_count, finish_at)
         VALUES ($1, $2, $3,
                 now() + make_interval(secs => $4::double precision))
         RETURNING id, started_at::text, finish_at::text",
    )
    .bind(city_id)
    .bind(request.unit_type.as_str())
    .bind(request.unit_count)
    .bind(plan.duration_seconds as f64)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(json!({
        "training": {
            "id": training_id,
            "unit_type": request.unit_type.as_str(),
            "unit_count": request.unit_count,
            "status": "IN_PROGRESS",
            "started_at": started_at,
            "finish_at": finish_at
        },
        "cost": plan.costs.into_iter()
            .map(|cost| json!({ "type": cost.resource_type, "amount": cost.amount }))
            .collect::<Vec<Value>>()
    }))
}

pub async fn list(state: &AppState, player_id: i64) -> Result<Value, AppError> {
    let rows: Vec<(i64, String, i32, String, String, bool)> = query_as(
        "SELECT t.id, t.unit_type, t.unit_count, t.status,
                t.finish_at::text,
                t.status = 'IN_PROGRESS' AND t.finish_at <= now()
         FROM army_training t
         JOIN cities c ON c.id = t.city_id
         WHERE c.player_id = $1
         ORDER BY t.id DESC
         LIMIT 20",
    )
    .bind(player_id)
    .fetch_all(&state.db)
    .await?;

    let training: Vec<Value> = rows
        .into_iter()
        .map(
            |(id, unit_type, unit_count, status, finish_at, can_claim)| {
                let display_name = UnitType::from_code(&unit_type)
                    .map(UnitType::display_name)
                    .unwrap_or("Quân không xác định");
                json!({
                    "id": id,
                    "unit_type": unit_type,
                    "display_name": display_name,
                    "unit_count": unit_count,
                    "status": status,
                    "finish_at": finish_at,
                    "can_claim": can_claim
                })
            },
        )
        .collect();

    Ok(json!({ "training": training }))
}

pub async fn claim(state: &AppState, player_id: i64, training_id: i64) -> Result<Value, AppError> {
    let mut tx = state.db.begin().await?;
    let training: Option<(i64, String, i32, String, bool)> = query_as(
        "SELECT t.city_id, t.unit_type, t.unit_count, t.status, t.finish_at > now()
         FROM army_training t
         JOIN cities c ON c.id = t.city_id
         WHERE t.id = $1 AND c.player_id = $2
         FOR UPDATE OF t",
    )
    .bind(training_id)
    .bind(player_id)
    .fetch_optional(&mut *tx)
    .await?;
    let (city_id, unit_type_code, unit_count, status, not_finished) =
        training.ok_or_else(|| AppError::NotFound("Đợt huấn luyện không tồn tại".into()))?;

    if status != "IN_PROGRESS" {
        return Err(AppError::Conflict(
            "Đợt huấn luyện này đã nhận kết quả".into(),
        ));
    }
    if not_finished {
        return Err(AppError::Conflict("Đợt huấn luyện chưa hoàn tất".into()));
    }
    let unit_type = UnitType::from_code(&unit_type_code).ok_or_else(|| {
        AppError::Internal(anyhow::anyhow!(
            "loại quân không hợp lệ trong training_id={training_id}"
        ))
    })?;

    let result = sqlx::query(
        "UPDATE army_units
         SET available_count = available_count + $1
         WHERE city_id = $2 AND unit_type = $3",
    )
    .bind(unit_count)
    .bind(city_id)
    .bind(unit_type.as_str())
    .execute(&mut *tx)
    .await?;
    if result.rows_affected() != 1 {
        return Err(AppError::Internal(anyhow::anyhow!(
            "không cộng được quân {} cho city_id={city_id}",
            unit_type.as_str()
        )));
    }

    let result = sqlx::query(
        "UPDATE army_training
         SET status = 'CLAIMED', claimed_at = now()
         WHERE id = $1",
    )
    .bind(training_id)
    .execute(&mut *tx)
    .await?;
    if result.rows_affected() != 1 {
        return Err(AppError::Internal(anyhow::anyhow!(
            "không cập nhật được training_id={training_id}"
        )));
    }

    tx.commit().await?;

    Ok(json!({
        "training": {
            "id": training_id,
            "unit_type": unit_type.as_str(),
            "unit_count": unit_count,
            "status": "CLAIMED"
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn training_affordability_checks_every_resource_before_changes() {
        let costs = [
            ResourceCost {
                resource_type: "LINH_COC",
                amount: 10.0,
            },
            ResourceCost {
                resource_type: "LINH_MOC",
                amount: 5.0,
            },
        ];
        let sufficient = HashMap::from([
            ("LINH_COC".to_string(), 10.0),
            ("LINH_MOC".to_string(), 5.0),
        ]);
        let missing_one = HashMap::from([
            ("LINH_COC".to_string(), 100.0),
            ("LINH_MOC".to_string(), 4.99),
        ]);

        assert!(validate_affordability(&costs, &sufficient).is_ok());
        assert!(validate_affordability(&costs, &missing_one).is_err());
    }

    #[test]
    fn each_training_hall_only_accepts_its_unit_type() {
        assert!(validate_hall_type(UnitType::Sword, "SWORD_HALL").is_ok());
        assert!(validate_hall_type(UnitType::Spell, "SPELL_HALL").is_ok());
        assert!(validate_hall_type(UnitType::Body, "BODY_HALL").is_ok());
        assert!(validate_hall_type(UnitType::Spell, "BODY_HALL").is_err());
    }
}

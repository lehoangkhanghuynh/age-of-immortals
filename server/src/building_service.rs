use std::collections::HashMap;

use serde_json::{Value, json};
use sqlx::query_as;

use crate::{
    AppState,
    error::AppError,
    game_balance::{MAX_BUILDING_LEVEL, ResourceCost, building_upgrade_plan},
};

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

pub async fn list_for_player(state: &AppState, player_id: i64) -> Result<Value, AppError> {
    let rows: Vec<(i64, String, i32, bool, Option<String>)> = query_as(
        "SELECT b.id, b.type, b.level,
                COALESCE(b.upgrade_finish_at > now(), false),
                CASE WHEN b.upgrade_finish_at > now()
                     THEN b.upgrade_finish_at::text
                END
         FROM buildings b
         JOIN cities c ON c.id = b.city_id
         WHERE c.player_id = $1
         ORDER BY b.id",
    )
    .bind(player_id)
    .fetch_all(&state.db)
    .await?;

    let buildings: Vec<Value> = rows
        .into_iter()
        .map(|(id, building_type, level, is_upgrading, finish_at)| {
            json!({
                "id": id,
                "type": building_type,
                "level": level,
                "max_level": MAX_BUILDING_LEVEL,
                "is_upgrading": is_upgrading,
                "upgrade_finish_at": finish_at
            })
        })
        .collect();

    Ok(json!({ "buildings": buildings }))
}

pub async fn start_upgrade(
    state: &AppState,
    player_id: i64,
    building_id: i64,
) -> Result<Value, AppError> {
    let mut tx = state.db.begin().await?;

    let building: Option<(i64, i64, String, i32, bool)> = query_as(
        "SELECT b.id, b.city_id, b.type, b.level,
                COALESCE(b.upgrade_finish_at > now(), false)
         FROM buildings b
         JOIN cities c ON c.id = b.city_id
         WHERE b.id = $1 AND c.player_id = $2
         FOR UPDATE OF b",
    )
    .bind(building_id)
    .bind(player_id)
    .fetch_optional(&mut *tx)
    .await?;

    let (_, city_id, building_type, current_level, is_upgrading) =
        building.ok_or_else(|| AppError::NotFound("Công trình không tồn tại".into()))?;

    if is_upgrading {
        return Err(AppError::Conflict("Công trình đang được nâng cấp".into()));
    }

    if current_level >= MAX_BUILDING_LEVEL {
        return Err(AppError::Conflict("Công trình đã đạt cấp tối đa".into()));
    }

    let target_level = current_level + 1;
    let plan = building_upgrade_plan(target_level)
        .ok_or_else(|| AppError::Conflict("Không thể nâng cấp công trình".into()))?;

    let resource_rows: Vec<(String, f64)> = query_as(
        "SELECT type,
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
    let available: HashMap<String, f64> = resource_rows.into_iter().collect();

    validate_affordability(&plan.costs, &available)?;

    for cost in &plan.costs {
        let amount = available.get(cost.resource_type).ok_or_else(|| {
            AppError::Internal(anyhow::anyhow!(
                "thiếu dòng tài nguyên {} cho city_id={city_id}",
                cost.resource_type
            ))
        })?;
        sqlx::query(
            "UPDATE resources
             SET amount = $1, last_updated = now()
             WHERE city_id = $2 AND type = $3",
        )
        .bind(amount - cost.amount)
        .bind(city_id)
        .bind(cost.resource_type)
        .execute(&mut *tx)
        .await?;
    }

    let (upgrade_finish_at,): (String,) = query_as(
        "UPDATE buildings
         SET level = $1,
             upgrade_finish_at = now() + make_interval(secs => $2::double precision)
         WHERE id = $3
         RETURNING upgrade_finish_at::text",
    )
    .bind(target_level)
    .bind(plan.duration_seconds as f64)
    .bind(building_id)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;

    let costs: Vec<Value> = plan
        .costs
        .into_iter()
        .map(|cost| json!({ "type": cost.resource_type, "amount": cost.amount }))
        .collect();

    Ok(json!({
        "building": {
            "id": building_id,
            "type": building_type,
            "level": target_level,
            "max_level": MAX_BUILDING_LEVEL,
            "is_upgrading": true,
            "upgrade_finish_at": upgrade_finish_at
        },
        "cost": costs
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn affordability_requires_every_resource() {
        let costs = [
            ResourceCost {
                resource_type: "LINH_COC",
                amount: 100.0,
            },
            ResourceCost {
                resource_type: "LINH_MOC",
                amount: 80.0,
            },
        ];
        let available = HashMap::from([
            ("LINH_COC".to_string(), 100.0),
            ("LINH_MOC".to_string(), 79.0),
        ]);

        assert!(matches!(
            validate_affordability(&costs, &available),
            Err(AppError::Conflict(_))
        ));
    }

    #[test]
    fn affordability_accepts_all_required_resources() {
        let costs = [ResourceCost {
            resource_type: "LINH_COC",
            amount: 100.0,
        }];
        let available = HashMap::from([("LINH_COC".to_string(), 100.0)]);

        assert!(validate_affordability(&costs, &available).is_ok());
    }
}

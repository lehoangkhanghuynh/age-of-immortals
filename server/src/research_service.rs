use std::collections::HashMap;

use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::query_as;

use crate::{
    AppState,
    error::AppError,
    game_balance::{
        MAX_RESEARCH_LEVEL, RESEARCH_BONUS_PER_LEVEL, RESEARCH_START_LEVEL, ResourceCost,
        research_upgrade_plan,
    },
};

#[derive(Clone, Copy, Deserialize)]
pub enum ResearchType {
    #[serde(rename = "GATHERING")]
    Gathering,
    #[serde(rename = "MILITARY")]
    Military,
}

impl ResearchType {
    const ALL: [Self; 2] = [Self::Gathering, Self::Military];

    fn as_str(self) -> &'static str {
        match self {
            Self::Gathering => "GATHERING",
            Self::Military => "MILITARY",
        }
    }

    fn display_name(self) -> &'static str {
        match self {
            Self::Gathering => "Khai Thác",
            Self::Military => "Cường Binh",
        }
    }
}

#[derive(Deserialize)]
pub struct StartResearchRequest {
    pub research_type: ResearchType,
}

fn research_bonus_percent(level: i32) -> i32 {
    (level - RESEARCH_START_LEVEL).max(0) * (RESEARCH_BONUS_PER_LEVEL * 100.0) as i32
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

fn cost_json(costs: &[ResourceCost]) -> Vec<Value> {
    costs
        .iter()
        .map(|cost| json!({ "type": cost.resource_type, "amount": cost.amount }))
        .collect()
}

pub async fn start(
    state: &AppState,
    player_id: i64,
    request: StartResearchRequest,
) -> Result<Value, AppError> {
    let mut tx = state.db.begin().await?;
    let city: Option<(i64,)> = query_as("SELECT id FROM cities WHERE player_id = $1 FOR UPDATE")
        .bind(player_id)
        .fetch_optional(&mut *tx)
        .await?;
    let (city_id,) = city.ok_or_else(|| AppError::NotFound("Thành không tồn tại".into()))?;

    let active_research: Option<(i64,)> = query_as(
        "SELECT id
         FROM research_queue
         WHERE city_id = $1 AND status = 'IN_PROGRESS'
         LIMIT 1
         FOR UPDATE",
    )
    .bind(city_id)
    .fetch_optional(&mut *tx)
    .await?;
    if active_research.is_some() {
        return Err(AppError::Conflict(
            "Thành đang có một nghiên cứu chưa nhận kết quả".into(),
        ));
    }

    let research_type = request.research_type;
    let current_level: Option<(i32,)> = query_as(
        "SELECT level
         FROM city_research
         WHERE city_id = $1 AND research_type = $2
         FOR UPDATE",
    )
    .bind(city_id)
    .bind(research_type.as_str())
    .fetch_optional(&mut *tx)
    .await?;
    let (current_level,) = current_level.ok_or_else(|| {
        AppError::Internal(anyhow::anyhow!(
            "thiếu nghiên cứu {} cho city_id={city_id}",
            research_type.as_str()
        ))
    })?;
    if current_level >= MAX_RESEARCH_LEVEL {
        return Err(AppError::Conflict("Nghiên cứu đã đạt cấp tối đa".into()));
    }

    let target_level = current_level + 1;
    let plan = research_upgrade_plan(target_level)
        .ok_or_else(|| AppError::Conflict("Không thể nâng cấp nghiên cứu".into()))?;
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

    let (research_id, started_at, finish_at): (i64, String, String) = query_as(
        "INSERT INTO research_queue (city_id, research_type, target_level, finish_at)
         VALUES ($1, $2, $3,
                 now() + make_interval(secs => $4::double precision))
         RETURNING id, started_at::text, finish_at::text",
    )
    .bind(city_id)
    .bind(research_type.as_str())
    .bind(target_level)
    .bind(plan.duration_seconds as f64)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(json!({
        "research_job": {
            "id": research_id,
            "research_type": research_type.as_str(),
            "display_name": research_type.display_name(),
            "target_level": target_level,
            "status": "IN_PROGRESS",
            "started_at": started_at,
            "finish_at": finish_at
        },
        "cost": cost_json(&plan.costs),
        "duration_seconds": plan.duration_seconds
    }))
}

pub async fn list(state: &AppState, player_id: i64) -> Result<Value, AppError> {
    let rows: Vec<(String, i32)> = query_as(
        "SELECT r.research_type, r.level
         FROM city_research r
         JOIN cities c ON c.id = r.city_id
         WHERE c.player_id = $1
         ORDER BY r.research_type",
    )
    .bind(player_id)
    .fetch_all(&state.db)
    .await?;

    let researches: Vec<Value> = rows
        .into_iter()
        .map(|(research_type, level)| {
            let research_type = ResearchType::ALL
                .into_iter()
                .find(|kind| kind.as_str() == research_type)
                .ok_or_else(|| {
                    AppError::Internal(anyhow::anyhow!(
                        "loại nghiên cứu không hợp lệ trong database"
                    ))
                })?;
            let next_plan = (level < MAX_RESEARCH_LEVEL)
                .then(|| research_upgrade_plan(level + 1))
                .flatten();
            Ok(json!({
                "research_type": research_type.as_str(),
                "display_name": research_type.display_name(),
                "level": level,
                "max_level": MAX_RESEARCH_LEVEL,
                "bonus_percent": research_bonus_percent(level),
                "next_level": (level < MAX_RESEARCH_LEVEL).then_some(level + 1),
                "next_cost": next_plan.as_ref().map(|plan| cost_json(&plan.costs)),
                "next_duration_seconds": next_plan.map(|plan| plan.duration_seconds)
            }))
        })
        .collect::<Result<_, AppError>>()?;

    let queue_rows: Vec<(i64, String, i32, String, String, bool)> = query_as(
        "SELECT q.id, q.research_type, q.target_level, q.status,
                q.finish_at::text,
                q.status = 'IN_PROGRESS' AND q.finish_at <= now()
         FROM research_queue q
         JOIN cities c ON c.id = q.city_id
         WHERE c.player_id = $1
         ORDER BY q.id DESC
         LIMIT 20",
    )
    .bind(player_id)
    .fetch_all(&state.db)
    .await?;
    let queue: Vec<Value> = queue_rows
        .into_iter()
        .map(|(id, code, target_level, status, finish_at, can_claim)| {
            let research_type = ResearchType::ALL
                .into_iter()
                .find(|kind| kind.as_str() == code)
                .ok_or_else(|| {
                    AppError::Internal(anyhow::anyhow!(
                        "loại nghiên cứu không hợp lệ trong hàng đợi"
                    ))
                })?;
            Ok(json!({
                "id": id,
                "research_type": research_type.as_str(),
                "display_name": research_type.display_name(),
                "target_level": target_level,
                "status": status,
                "finish_at": finish_at,
                "can_claim": can_claim
            }))
        })
        .collect::<Result<_, AppError>>()?;

    Ok(json!({ "research": researches, "queue": queue }))
}

pub async fn claim(state: &AppState, player_id: i64, research_id: i64) -> Result<Value, AppError> {
    let mut tx = state.db.begin().await?;
    let research: Option<(i64, String, i32, String, bool)> = query_as(
        "SELECT q.city_id, q.research_type, q.target_level, q.status,
                q.finish_at > now()
         FROM research_queue q
         JOIN cities c ON c.id = q.city_id
         WHERE q.id = $1 AND c.player_id = $2
         FOR UPDATE OF q",
    )
    .bind(research_id)
    .bind(player_id)
    .fetch_optional(&mut *tx)
    .await?;
    let (city_id, research_code, target_level, status, not_finished) =
        research.ok_or_else(|| AppError::NotFound("Nghiên cứu không tồn tại".into()))?;
    if status != "IN_PROGRESS" {
        return Err(AppError::Conflict("Nghiên cứu này đã nhận kết quả".into()));
    }
    if not_finished {
        return Err(AppError::Conflict("Nghiên cứu chưa hoàn tất".into()));
    }

    let result = sqlx::query(
        "UPDATE city_research
         SET level = $1
         WHERE city_id = $2 AND research_type = $3 AND level = $1 - 1",
    )
    .bind(target_level)
    .bind(city_id)
    .bind(&research_code)
    .execute(&mut *tx)
    .await?;
    if result.rows_affected() != 1 {
        return Err(AppError::Conflict(
            "Cấp nghiên cứu đã thay đổi; hãy tải lại dữ liệu".into(),
        ));
    }

    let result = sqlx::query(
        "UPDATE research_queue
         SET status = 'CLAIMED', claimed_at = now()
         WHERE id = $1",
    )
    .bind(research_id)
    .execute(&mut *tx)
    .await?;
    if result.rows_affected() != 1 {
        return Err(AppError::Internal(anyhow::anyhow!(
            "không cập nhật được research_id={research_id}"
        )));
    }

    tx.commit().await?;
    let research_type = ResearchType::ALL
        .into_iter()
        .find(|kind| kind.as_str() == research_code)
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("loại nghiên cứu không hợp lệ")))?;

    Ok(json!({
        "research": {
            "id": research_id,
            "research_type": research_type.as_str(),
            "display_name": research_type.display_name(),
            "level": target_level,
            "bonus_percent": research_bonus_percent(target_level),
            "status": "CLAIMED"
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn research_bonus_is_zero_at_start_and_five_percent_per_level() {
        assert_eq!(research_bonus_percent(RESEARCH_START_LEVEL), 0);
        assert_eq!(research_bonus_percent(1), 5);
        assert_eq!(research_bonus_percent(2), 10);
        assert_eq!(research_bonus_percent(MAX_RESEARCH_LEVEL), 50);
    }

    #[test]
    fn affordability_requires_every_research_cost() {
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
}

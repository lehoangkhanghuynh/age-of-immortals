use std::collections::HashMap;

use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::query_as;

use crate::{AppState, error::AppError, game_balance::MARKET_FEE_RATE};

const TRADE_CURRENCY: &str = "LINH_THACH";

type LockedResource = (i64, i64, String, f64);

#[derive(Deserialize)]
pub struct CreateListingRequest {
    pub resource_type: String,
    pub quantity: i64,
    pub price_per_unit: i64,
}

fn validate_resource_type(resource_type: &str) -> Result<(), AppError> {
    if matches!(resource_type, "QUANG_THIET" | "TINH_THE") {
        Ok(())
    } else {
        Err(AppError::BadRequest(
            "Chỉ có thể đăng bán QUANG_THIET hoặc TINH_THE".into(),
        ))
    }
}

fn calculate_total_price(quantity: i64, price_per_unit: i64) -> Result<i64, AppError> {
    if quantity <= 0 || price_per_unit <= 0 {
        return Err(AppError::BadRequest(
            "Số lượng và giá mỗi đơn vị phải lớn hơn 0".into(),
        ));
    }

    quantity
        .checked_mul(price_per_unit)
        .ok_or_else(|| AppError::BadRequest("Tổng giá trị tin đăng vượt giới hạn".into()))
}

fn calculate_fee(total_price: i64) -> f64 {
    total_price as f64 * MARKET_FEE_RATE
}

fn available_resource(
    balances: &HashMap<(i64, String), (i64, f64)>,
    city_id: i64,
    resource_type: &str,
) -> Result<(i64, f64), AppError> {
    balances
        .get(&(city_id, resource_type.to_string()))
        .copied()
        .ok_or_else(|| {
            AppError::Internal(anyhow::anyhow!(
                "thiếu tài nguyên {resource_type} cho city_id={city_id}"
            ))
        })
}

async fn lock_resource(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    city_id: i64,
    resource_type: &str,
) -> Result<(i64, f64), AppError> {
    let resource: Option<(i64, f64)> = query_as(
        "SELECT id,
                (amount + rate_per_hour *
                    EXTRACT(EPOCH FROM (now() - last_updated))::float8 / 3600.0)::float8
         FROM resources
         WHERE city_id = $1 AND type = $2
         FOR UPDATE",
    )
    .bind(city_id)
    .bind(resource_type)
    .fetch_optional(&mut **tx)
    .await?;

    resource.ok_or_else(|| {
        AppError::Internal(anyhow::anyhow!(
            "thiếu tài nguyên {resource_type} cho city_id={city_id}"
        ))
    })
}

async fn update_resource(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    resource_id: i64,
    amount: f64,
) -> Result<(), AppError> {
    let result = sqlx::query(
        "UPDATE resources
         SET amount = $1, last_updated = now()
         WHERE id = $2",
    )
    .bind(amount)
    .bind(resource_id)
    .execute(&mut **tx)
    .await?;
    if result.rows_affected() != 1 {
        return Err(AppError::Internal(anyhow::anyhow!(
            "không cập nhật được resource_id={resource_id}"
        )));
    }
    Ok(())
}

pub async fn list(state: &AppState, player_id: i64) -> Result<Value, AppError> {
    let rows: Vec<(i64, String, String, i64, i64, String, bool)> = query_as(
        "SELECT l.id, p.username, l.resource_type, l.quantity, l.price_per_unit,
                l.created_at::text, p.id = $1
         FROM market_listings l
         JOIN cities c ON c.id = l.seller_city_id
         JOIN players p ON p.id = c.player_id
         WHERE l.status = 'ACTIVE'
         ORDER BY l.created_at DESC, l.id DESC
         LIMIT 100",
    )
    .bind(player_id)
    .fetch_all(&state.db)
    .await?;

    let listings: Vec<Value> = rows
        .into_iter()
        .map(
            |(
                id,
                seller_username,
                resource_type,
                quantity,
                price_per_unit,
                created_at,
                is_mine,
            )| {
                let total_price = calculate_total_price(quantity, price_per_unit)?;
                Ok(json!({
                    "id": id,
                    "seller_username": seller_username,
                    "resource_type": resource_type,
                    "quantity": quantity,
                    "price_per_unit": price_per_unit,
                    "total_price": total_price,
                    "created_at": created_at,
                    "is_mine": is_mine
                }))
            },
        )
        .collect::<Result<_, AppError>>()?;

    Ok(json!({ "listings": listings }))
}

pub async fn create(
    state: &AppState,
    player_id: i64,
    request: CreateListingRequest,
) -> Result<Value, AppError> {
    validate_resource_type(&request.resource_type)?;
    let total_price = calculate_total_price(request.quantity, request.price_per_unit)?;

    let mut tx = state.db.begin().await?;
    let city_id: Option<i64> = sqlx::query_scalar("SELECT id FROM cities WHERE player_id = $1")
        .bind(player_id)
        .fetch_optional(&mut *tx)
        .await?;
    let city_id = city_id.ok_or_else(|| AppError::NotFound("Thành không tồn tại".into()))?;

    let (resource_id, available) = lock_resource(&mut tx, city_id, &request.resource_type).await?;
    if available < request.quantity as f64 {
        return Err(AppError::Conflict(format!(
            "Không đủ {} để ký gửi: cần {}, hiện có {:.2}",
            request.resource_type, request.quantity, available
        )));
    }

    update_resource(&mut tx, resource_id, available - request.quantity as f64).await?;

    let (listing_id, created_at): (i64, String) = query_as(
        "INSERT INTO market_listings
            (seller_city_id, resource_type, quantity, price_per_unit)
         VALUES ($1, $2, $3, $4)
         RETURNING id, created_at::text",
    )
    .bind(city_id)
    .bind(&request.resource_type)
    .bind(request.quantity)
    .bind(request.price_per_unit)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(json!({
        "listing": {
            "id": listing_id,
            "resource_type": request.resource_type,
            "quantity": request.quantity,
            "price_per_unit": request.price_per_unit,
            "total_price": total_price,
            "created_at": created_at
        }
    }))
}

pub async fn cancel(state: &AppState, player_id: i64, listing_id: i64) -> Result<Value, AppError> {
    let mut tx = state.db.begin().await?;
    let listing: Option<(i64, String, i64, String)> = query_as(
        "SELECT l.seller_city_id, l.resource_type, l.quantity, l.status
         FROM market_listings l
         JOIN cities c ON c.id = l.seller_city_id
         WHERE l.id = $1 AND c.player_id = $2
         FOR UPDATE OF l",
    )
    .bind(listing_id)
    .bind(player_id)
    .fetch_optional(&mut *tx)
    .await?;
    let (seller_city_id, resource_type, quantity, status) =
        listing.ok_or_else(|| AppError::NotFound("Tin đăng không tồn tại".into()))?;

    if status != "ACTIVE" {
        return Err(AppError::Conflict("Tin đăng không còn hoạt động".into()));
    }

    let (resource_id, available) = lock_resource(&mut tx, seller_city_id, &resource_type).await?;
    update_resource(&mut tx, resource_id, available + quantity as f64).await?;
    sqlx::query("UPDATE market_listings SET status = 'CANCELLED' WHERE id = $1")
        .bind(listing_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;

    Ok(json!({
        "listing": {
            "id": listing_id,
            "status": "CANCELLED",
            "resource_type": resource_type,
            "quantity_returned": quantity
        }
    }))
}

pub async fn buy(state: &AppState, player_id: i64, listing_id: i64) -> Result<Value, AppError> {
    let mut tx = state.db.begin().await?;
    let buyer_city_id: Option<i64> =
        sqlx::query_scalar("SELECT id FROM cities WHERE player_id = $1")
            .bind(player_id)
            .fetch_optional(&mut *tx)
            .await?;
    let buyer_city_id =
        buyer_city_id.ok_or_else(|| AppError::NotFound("Thành không tồn tại".into()))?;

    let listing: Option<(i64, i64, String, i64, i64, String)> = query_as(
        "SELECT l.seller_city_id, c.player_id, l.resource_type, l.quantity,
                l.price_per_unit, l.status
         FROM market_listings l
         JOIN cities c ON c.id = l.seller_city_id
         WHERE l.id = $1
         FOR UPDATE OF l",
    )
    .bind(listing_id)
    .fetch_optional(&mut *tx)
    .await?;
    let (seller_city_id, seller_player_id, resource_type, quantity, price_per_unit, status) =
        listing.ok_or_else(|| AppError::NotFound("Tin đăng không tồn tại".into()))?;

    if status != "ACTIVE" {
        return Err(AppError::Conflict("Tin đăng không còn hoạt động".into()));
    }
    if seller_player_id == player_id {
        return Err(AppError::Conflict(
            "Không thể tự mua tin đăng của mình".into(),
        ));
    }

    let total_price = calculate_total_price(quantity, price_per_unit)?;
    let fee_amount = calculate_fee(total_price);
    let seller_proceeds = total_price as f64 - fee_amount;

    let balances: Vec<LockedResource> = query_as(
        "SELECT id, city_id, type,
                (amount + rate_per_hour *
                    EXTRACT(EPOCH FROM (now() - last_updated))::float8 / 3600.0)::float8
         FROM resources
         WHERE (city_id = $1 AND type = 'LINH_THACH')
            OR (city_id = $2 AND type = 'LINH_THACH')
            OR (city_id = $1 AND type = $3)
         ORDER BY id
         FOR UPDATE",
    )
    .bind(buyer_city_id)
    .bind(seller_city_id)
    .bind(&resource_type)
    .fetch_all(&mut *tx)
    .await?;
    let balances: HashMap<(i64, String), (i64, f64)> = balances
        .into_iter()
        .map(|(id, city_id, resource_type, amount)| ((city_id, resource_type), (id, amount)))
        .collect();

    let (buyer_currency_id, buyer_currency) =
        available_resource(&balances, buyer_city_id, TRADE_CURRENCY)?;
    if buyer_currency < total_price as f64 {
        return Err(AppError::Conflict(format!(
            "Không đủ LINH_THACH: cần {}, hiện có {:.2}",
            total_price, buyer_currency
        )));
    }
    let (seller_currency_id, seller_currency) =
        available_resource(&balances, seller_city_id, TRADE_CURRENCY)?;
    let (buyer_item_id, buyer_item) = available_resource(&balances, buyer_city_id, &resource_type)?;

    let mut updates = vec![
        (buyer_currency_id, buyer_currency - total_price as f64),
        (seller_currency_id, seller_currency + seller_proceeds),
        (buyer_item_id, buyer_item + quantity as f64),
    ];
    updates.sort_by_key(|(resource_id, _)| *resource_id);
    for (resource_id, amount) in updates {
        update_resource(&mut tx, resource_id, amount).await?;
    }

    sqlx::query("UPDATE market_listings SET status = 'SOLD' WHERE id = $1")
        .bind(listing_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "INSERT INTO market_transactions
            (listing_id, seller_city_id, buyer_city_id, resource_type, quantity,
             price_per_unit, total_price, fee_amount)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(listing_id)
    .bind(seller_city_id)
    .bind(buyer_city_id)
    .bind(&resource_type)
    .bind(quantity)
    .bind(price_per_unit)
    .bind(total_price)
    .bind(fee_amount)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(json!({
        "transaction": {
            "listing_id": listing_id,
            "resource_type": resource_type,
            "quantity": quantity,
            "total_price": total_price,
            "fee_amount": fee_amount,
            "seller_proceeds": seller_proceeds
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn total_price_requires_positive_values_and_rejects_overflow() {
        assert!(calculate_total_price(1, 1).is_ok());
        assert!(calculate_total_price(0, 1).is_err());
        assert!(calculate_total_price(1, 0).is_err());
        assert!(calculate_total_price(i64::MAX, 2).is_err());
    }

    #[test]
    fn fee_is_five_percent_and_fractional_amounts_are_preserved() {
        assert_eq!(calculate_fee(1000), 50.0);
        assert_eq!(calculate_fee(1), 0.05);
    }
}

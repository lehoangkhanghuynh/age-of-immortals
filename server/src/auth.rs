use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode, header::AUTHORIZATION},
};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::{
    AppState,
    army::UnitType,
    error::AppError,
    game_balance::{INITIAL_ARMY_COUNT, MAP_SIZE},
};

const TOKEN_TTL_SECS: u64 = 7 * 24 * 3600;

// (loại, số lượng ban đầu, sản lượng/giờ)
const START_RESOURCES: [(&str, f64, f64); 5] = [
    ("LINH_COC", 1000.0, 60.0),
    ("LINH_MOC", 1000.0, 60.0),
    ("QUANG_THIET", 0.0, 0.0),
    ("LINH_THACH", 100.0, 0.0),
    ("TINH_THE", 0.0, 0.0),
];

#[derive(Deserialize)]
pub struct Credentials {
    username: String,
    password: String,
}

#[derive(Serialize, Deserialize)]
struct Claims {
    pid: i64,
    exp: u64,
}

fn validate(c: &Credentials) -> Result<(), AppError> {
    let name_len = c.username.chars().count();
    if !(3..=20).contains(&name_len)
        || !c
            .username
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
    {
        return Err(AppError::BadRequest(
            "Tên đăng nhập 3-20 ký tự, chỉ gồm chữ, số và dấu gạch dưới".into(),
        ));
    }
    let pass_len = c.password.chars().count();
    if !(8..=128).contains(&pass_len) {
        return Err(AppError::BadRequest("Mật khẩu từ 8 đến 128 ký tự".into()));
    }
    Ok(())
}

fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(anyhow::anyhow!("lỗi băm mật khẩu: {e}")))
}

fn verify_password(password: &str, hash: &str) -> bool {
    PasswordHash::new(hash)
        .map(|h| {
            Argon2::default()
                .verify_password(password.as_bytes(), &h)
                .is_ok()
        })
        .unwrap_or(false)
}

fn make_token(secret: &str, player_id: i64) -> Result<String, AppError> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| AppError::Internal(e.into()))?
        .as_secs();
    let claims = Claims {
        pid: player_id,
        exp: now + TOKEN_TTL_SECS,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(e.into()))
}

/// Lấy player_id từ header `Authorization: Bearer <token>`
pub fn authenticate(state: &AppState, headers: &HeaderMap) -> Result<i64, AppError> {
    let token = headers
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or_else(|| AppError::Unauthorized("Thiếu token".into()))?;

    decode::<Claims>(
        token,
        &DecodingKey::from_secret(state.jwt_secret.as_bytes()),
        &Validation::default(),
    )
    .map(|d| d.claims.pid)
    .map_err(|_| AppError::Unauthorized("Token không hợp lệ hoặc đã hết hạn".into()))
}

pub async fn register(
    State(state): State<AppState>,
    Json(creds): Json<Credentials>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    validate(&creds)?;

    // Băm mật khẩu tốn CPU nên chạy ở luồng riêng, không chặn server
    let password = creds.password.clone();
    let hash = tokio::task::spawn_blocking(move || hash_password(&password))
        .await
        .map_err(|e| AppError::Internal(e.into()))??;

    let mut tx = state.db.begin().await?;

    let player_id: i64 = match sqlx::query_scalar(
        "INSERT INTO players (username, password_hash) VALUES ($1, $2) RETURNING id",
    )
    .bind(&creds.username)
    .bind(&hash)
    .fetch_one(&mut *tx)
    .await
    {
        Ok(id) => id,
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
            return Err(AppError::Conflict("Tên đăng nhập đã tồn tại".into()));
        }
        Err(e) => return Err(e.into()),
    };

    // Tìm một ô trống ngẫu nhiên cho thành (thử tối đa 30 lần)
    let mut placed: Option<(i64, i32, i32)> = None;
    for _ in 0..30 {
        let row: Option<(i64, i32, i32)> = sqlx::query_as(
            "INSERT INTO cities (player_id, x, y)
             VALUES ($1, floor(random() * $2)::int, floor(random() * $2)::int)
             ON CONFLICT (x, y) DO NOTHING
             RETURNING id, x, y",
        )
        .bind(player_id)
        .bind(MAP_SIZE as f64)
        .fetch_optional(&mut *tx)
        .await?;
        if let Some(row) = row {
            placed = Some(row);
            break;
        }
    }
    let (city_id, x, y) = placed
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("không tìm được ô trống cho thành")))?;

    for (res_type, amount, rate) in START_RESOURCES {
        sqlx::query(
            "INSERT INTO resources (city_id, type, amount, rate_per_hour) VALUES ($1, $2, $3, $4)",
        )
        .bind(city_id)
        .bind(res_type)
        .bind(amount)
        .bind(rate)
        .execute(&mut *tx)
        .await?;
    }

    sqlx::query("INSERT INTO buildings (city_id, type, level) VALUES ($1, 'TOWN_HALL', 1)")
        .bind(city_id)
        .execute(&mut *tx)
        .await?;

    for building_type in [
        "SWORD_HALL",
        "SPELL_HALL",
        "BODY_HALL",
        "RESEARCH_HALL",
        "RECRUITMENT_TOWER",
        "HOSPITAL",
    ] {
        sqlx::query("INSERT INTO buildings (city_id, type, level) VALUES ($1, $2, 1)")
            .bind(city_id)
            .bind(building_type)
            .execute(&mut *tx)
            .await?;
    }

    sqlx::query(
            "INSERT INTO mailbox_messages (city_id, category, subject, body)
             VALUES ($1, 'SYSTEM', 'Chào mừng đến với tiên môn',
                     'Hộp thư lưu chiến tích, thông báo và yêu cầu hỗ trợ. Bệnh Viện tự động chữa quân bị thương.')",
    )
    .bind(city_id)
    .execute(&mut *tx)
    .await?;

    for research_type in ["GATHERING", "MILITARY"] {
        sqlx::query(
            "INSERT INTO city_research (city_id, research_type, level)
             VALUES ($1, $2, 0)",
        )
        .bind(city_id)
        .bind(research_type)
        .execute(&mut *tx)
        .await?;
    }

    for unit_type in UnitType::ALL {
        sqlx::query(
            "INSERT INTO army_units (city_id, unit_type, available_count)
             VALUES ($1, $2, $3)",
        )
        .bind(city_id)
        .bind(unit_type.as_str())
        .bind(INITIAL_ARMY_COUNT)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({ "player_id": player_id, "city_id": city_id, "x": x, "y": y })),
    ))
}

pub async fn login(
    State(state): State<AppState>,
    Json(creds): Json<Credentials>,
) -> Result<Json<Value>, AppError> {
    let row: Option<(i64, String)> =
        sqlx::query_as("SELECT id, password_hash FROM players WHERE username = $1")
            .bind(&creds.username)
            .fetch_optional(&state.db)
            .await?;

    let bad = || AppError::Unauthorized("Sai tên đăng nhập hoặc mật khẩu".into());
    let (player_id, hash) = row.ok_or_else(bad)?;

    let password = creds.password.clone();
    let ok = tokio::task::spawn_blocking(move || verify_password(&password, &hash))
        .await
        .map_err(|e| AppError::Internal(e.into()))?;
    if !ok {
        return Err(bad());
    }

    let token = make_token(&state.jwt_secret, player_id)?;
    Ok(Json(json!({ "token": token })))
}

/// Thông tin người chơi, thành và tài nguyên hiện tại (tính lười, không cần tick)
pub async fn me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let player_id = authenticate(&state, &headers)?;

    let (username,): (String,) = sqlx::query_as("SELECT username FROM players WHERE id = $1")
        .bind(player_id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Tài khoản không tồn tại".into()))?;

    let (city_id, x, y): (i64, i32, i32) =
        sqlx::query_as("SELECT id, x, y FROM cities WHERE player_id = $1")
            .bind(player_id)
            .fetch_one(&state.db)
            .await?;

    let resources: Vec<(String, f64, f64)> = sqlx::query_as(
        "SELECT type,
                (amount + rate_per_hour * EXTRACT(EPOCH FROM (now() - last_updated))::float8 / 3600.0)::float8,
                rate_per_hour
         FROM resources WHERE city_id = $1 ORDER BY id",
    )
    .bind(city_id)
    .fetch_all(&state.db)
    .await?;

    let resources: Vec<Value> = resources
        .into_iter()
        .map(|(t, amount, rate)| json!({ "type": t, "amount": amount, "rate_per_hour": rate }))
        .collect();

    Ok(Json(json!({
        "username": username,
        "city": { "id": city_id, "x": x, "y": y },
        "resources": resources
    })))
}

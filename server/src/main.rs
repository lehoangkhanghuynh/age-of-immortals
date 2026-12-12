mod army;
mod auth;
mod building_service;
mod buildings;
mod error;
mod expedition_service;
mod game_balance;
mod market;
mod market_service;
mod training;
mod training_service;
mod world;
mod world_service;

use axum::{
    Json, Router,
    body::Body,
    extract::State,
    http::header::{CONTENT_TYPE, HeaderValue},
    response::{Html, Response},
    routing::{get, post},
};
use serde_json::{Value, json};
use sqlx::{PgPool, postgres::PgPoolOptions};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub jwt_secret: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();

    let database_url = std::env::var("DATABASE_URL")?;
    let jwt_secret = std::env::var("JWT_SECRET")?;
    anyhow::ensure!(
        jwt_secret.len() >= 32,
        "JWT_SECRET phải dài ít nhất 32 ký tự"
    );

    let db = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await?;

    sqlx::migrate!("./migrations").run(&db).await?;
    army::seed_existing_rosters(&db).await?;
    world_service::seed_world_nodes(&db).await?;

    let app = Router::new()
        .route("/", get(dashboard))
        .route("/assets/logo.png", get(dashboard_logo))
        .route("/health", get(health))
        .route("/api/auth/register", post(auth::register))
        .route("/api/auth/login", post(auth::login))
        .route("/api/me", get(auth::me))
        .route("/api/buildings", get(buildings::list))
        .route(
            "/api/buildings/{building_id}/upgrade",
            post(buildings::upgrade),
        )
        .route("/api/armies", get(world::armies))
        .route("/api/map", get(world::map))
        .route(
            "/api/expeditions",
            get(world::list_expeditions).post(world::start_expedition),
        )
        .route(
            "/api/expeditions/{expedition_id}/claim",
            post(world::claim_expedition),
        )
        .route("/api/market", get(market::list))
        .route("/api/market/listings", post(market::create))
        .route(
            "/api/market/listings/{listing_id}/cancel",
            post(market::cancel),
        )
        .route("/api/market/listings/{listing_id}/buy", post(market::buy))
        .route("/api/training", get(training::list).post(training::start))
        .route("/api/training/{training_id}/claim", post(training::claim))
        .with_state(AppState { db, jwt_secret });

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    tracing::info!("Age of Immortals server chạy ở cổng 8080");
    axum::serve(listener, app).await?;
    Ok(())
}

async fn dashboard() -> Html<&'static str> {
    Html(include_str!("../../dev-dashboard/index.html"))
}

async fn dashboard_logo() -> Response {
    let mut response = Response::new(Body::from(
        include_bytes!("../../dev-dashboard/assets/logo.png").as_slice(),
    ));
    response
        .headers_mut()
        .insert(CONTENT_TYPE, HeaderValue::from_static("image/png"));
    response
}

async fn health(State(state): State<AppState>) -> Json<Value> {
    let ok = sqlx::query("SELECT 1").execute(&state.db).await.is_ok();
    Json(json!({ "status": if ok { "ok" } else { "db_error" } }))
}

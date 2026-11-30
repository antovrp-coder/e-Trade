mod config;
mod error;
mod middleware;
mod models;
mod routes;

use std::net::SocketAddr;
use axum::{http::Method, routing::get, Json, Router};
use serde_json::json;
use sqlx::postgres::PgPoolOptions;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::{
    config::AppConfig,
    routes::{auth::AppState, create_router},
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Initialize Tracing logger
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "backend=debug,tower_http=debug,axum=trace".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // 2. Load Configuration
    let config = AppConfig::from_env();
    tracing::info!("Initializing E-Trade Backend service...");

    // 3. PostgreSQL Database Pool
    tracing::info!("Connecting to PostgreSQL database...");
    let pool = match PgPoolOptions::new()
        .max_connections(20)
        .acquire_timeout(std::time::Duration::from_secs(5))
        .connect(&config.database_url)
        .await
    {
        Ok(pool) => {
            tracing::info!("Successfully connected to PostgreSQL at {}", config.database_url);
            
            // Execute SQLx schema migrations automatically
            tracing::info!("Running database schema migrations...");
            match sqlx::migrate!("./migrations").run(&pool).await {
                Ok(_) => tracing::info!("Database schema migrations applied successfully!"),
                Err(e) => tracing::warn!("Migration error (schema may already exist): {}", e),
            }
            pool
        }
        Err(err) => {
            tracing::error!("Could not connect to PostgreSQL: {}", err);
            tracing::warn!(
                "Ensure PostgreSQL is running via 'docker compose up -d' or set a valid DATABASE_URL in .env"
            );
            panic!("Database connection required. Check PostgreSQL service and .env DATABASE_URL.");
        }
    };

    let app_state = AppState {
        db: pool,
        jwt_secret: config.jwt_secret.clone(),
    };

    // 4. CORS Layer setup for React + TypeScript frontend
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers(Any);

    // 5. Health Check & Root router
    let health_router = Router::new().route(
        "/api/health",
        get(|| async {
            Json(json!({
                "status": "online",
                "service": "e-trade-backend",
                "version": env!("CARGO_PKG_VERSION"),
                "timestamp": chrono::Utc::now()
            }))
        }),
    );

    let app = Router::new()
        .merge(health_router)
        .merge(create_router(app_state))
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    // 6. Bind Listener & Serve
    let addr: SocketAddr = format!("{}:{}", config.server_host, config.server_port).parse()?;
    tracing::info!("E-Trade Backend listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

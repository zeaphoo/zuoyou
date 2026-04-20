mod auth;
mod db;
#[path = "freqtrade/mod.rs"]
mod freqtrade;
mod models;
mod routes;
mod state;

use axum::{routing::{get, post, any}, Router};
use crate::auth::{generate_random_password, hash_password, save_admin_password};
use sqlx::SqlitePool;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;
use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use crate::freqtrade::FreqtradeLauncher;
use crate::state::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "zuoyou_mgr=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Initialize database
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| {
            // Use current working directory for database
            let current_dir = std::env::current_dir().unwrap_or_default();
            let db_path = current_dir.join("zuoyou.db");
            format!("sqlite:{}", db_path.to_string_lossy())
        });

    // Ensure database directory exists
    if let Some(db_path) = database_url.strip_prefix("sqlite:") {
        // Remove "sqlite:" prefix
        if let Some(parent) = std::path::Path::new(db_path).parent()
            && let Err(e) = tokio::fs::create_dir_all(parent).await {
                tracing::warn!("Failed to create database directory: {}", e);
            }
    }
    
    let pool = SqlitePool::connect(&database_url).await?;
    
    // Run migrations
    sqlx::migrate!("./migrations").run(&pool).await?;
    tracing::info!("Database migrations completed");

    // Check and create admin user if needed
    if let Err(e) = check_and_create_admin(&pool).await {
        tracing::error!("Failed to create admin user: {}", e);
    }

    // Build router
    let launcher = Arc::new(FreqtradeLauncher::new(std::time::Duration::from_secs(5)));
    let state = AppState { pool, freqtrade: launcher };
    let app = create_router(state);

    // Start server
    let addr = SocketAddr::from(([0, 0, 0, 0], 5100));
    tracing::info!("Listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app.into_make_service()).await?;

    Ok(())
}

async fn check_and_create_admin(pool: &SqlitePool) -> anyhow::Result<()> {
    // Check if any users exist
    let count = db::count_users(pool).await?;

    if count == 0 {
        // Generate random admin password
        let admin_password = generate_random_password(16);
        let password_hash = hash_password(&admin_password)?;

        // Create admin user
        let now = chrono::Utc::now().to_rfc3339();
        let admin_id = uuid::Uuid::new_v4().to_string();

        db::insert_admin_user(pool, &admin_id, &password_hash, &now).await?;

        // Save password to file
        save_admin_password(&admin_password)?;

        tracing::info!("============================================");
        tracing::info!("Admin user created automatically");
        tracing::info!("Username: admin");
        tracing::info!("Password saved to: admin_password.txt");
        tracing::info!("============================================");
    }

    Ok(())
}

fn create_router(state: AppState) -> Router {
    // API routes
    let api_routes = Router::new()
        // Auth routes
        .route("/api/auth/login", post(routes::login))
        .route("/api/auth/logout", post(routes::logout))
        .route("/api/auth/me", get(routes::get_current_user))
        // Dashboard
        .route("/api/dashboard", get(routes::get_dashboard))
        // Agents CRUD
        .route("/api/agents", get(routes::list_agents).post(routes::create_agent))
        .route("/api/agents/{id}", get(routes::get_agent).put(routes::update_agent).delete(routes::delete_agent))
        .route("/api/agents/{id}/freqtrade/start", post(routes::freqtrade_start))
        .route("/api/agents/{id}/freqtrade/stop", post(routes::freqtrade_stop))
        .route("/api/agents/{id}/freqtrade/status", get(routes::freqtrade_status))
        // Trades
        .route("/api/trades", get(routes::get_trades))
        .route("/api/agents/{id}/trades", get(routes::get_agent_trades_handler))
        .route("/api/agents/{id}/performance", get(routes::get_agent_performance_handler))
        // Freqtrade typed endpoints (used by the console's Bot Detail screen)
        .route("/api/agents/{id}/logs", get(routes::freqtrade_logs))
        .route("/api/agents/{id}/open_trades", get(routes::freqtrade_open_trades))
        .route("/api/agents/{id}/balance", get(routes::freqtrade_balance))
        .route("/api/agents/{id}/profit", get(routes::freqtrade_profit))
        .route("/api/agents/{id}/closed_trades", get(routes::freqtrade_closed_trades))
        .route("/api/agents/{id}/forceexit", post(routes::freqtrade_forceexit))
        .route("/api/agents/{id}/ft_performance", get(routes::freqtrade_performance))
        .route("/api/agents/{id}/whitelist", get(routes::freqtrade_whitelist))
        .route("/api/agents/{id}/show_config", get(routes::freqtrade_show_config))
        .route("/api/agents/{id}/reload_config", post(routes::freqtrade_reload_config))
        .route("/api/agents/{id}/pair_candles", get(routes::freqtrade_pair_candles))
        // Freqtrade API Proxy (for zuoyou-ui integration)
        .route("/api/agents/{id}/ft/{*path}", any(routes::proxy_freqtrade));

    // Serve static files from web/dist
    let static_files = ServeDir::new("web/dist")
        .not_found_service(ServeDir::new("web/dist").fallback(ServeDir::new("web/dist/index.html")));

    Router::new()
        .merge(api_routes)
        .fallback_service(static_files)
        .layer(CorsLayer::permissive())
        .with_state(state)
}

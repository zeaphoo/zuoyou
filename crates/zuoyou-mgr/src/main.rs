mod auth;
mod config;
mod db;
#[path = "freqtrade/mod.rs"]
mod freqtrade;
mod models;
mod routes;
mod state;

use axum::{
    body::Body,
    extract::Request,
    middleware::{self, Next},
    response::Response,
    routing::{get, post, any},
    Router,
};
use crate::auth::{generate_random_password, hash_password, save_admin_password, verify_token};
use crate::config::AppConfig;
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

    // Load configuration
    let config = AppConfig::load();
    tracing::info!("Starting {} v{} (released: {})", config.app_name, config.version, config.release_date);
    tracing::info!("Data directory: {}", config.data_dir.display());

    // Ensure data directory exists
    if let Err(e) = tokio::fs::create_dir_all(&config.data_dir).await {
        tracing::warn!("Failed to create data directory: {}", e);
    }

    // Initialize database
    let db_path = config.data_dir.join("zuoyou.db");

    // Resolve to absolute path
    let db_path = if db_path.is_absolute() {
        db_path
    } else {
        std::env::current_dir().unwrap_or_default().join(&db_path)
    };

    // Ensure parent directory exists
    if let Some(parent) = db_path.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }

    // Create empty db file if not exists
    if !db_path.exists() {
        tokio::fs::File::create(&db_path).await?;
    }

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| format!("sqlite:{}", db_path.to_string_lossy()));

    let pool = SqlitePool::connect(&database_url).await?;
    
    // Run migrations
    sqlx::migrate!("./migrations").run(&pool).await?;
    tracing::info!("Database migrations completed");

    // Check and create admin user if needed
    if let Err(e) = check_and_create_admin(&pool, &config).await {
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

async fn check_and_create_admin(pool: &SqlitePool, config: &AppConfig) -> anyhow::Result<()> {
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

        // Save password to data directory
        let password_path = config.data_path("admin_password.txt");
        save_admin_password(&admin_password, &password_path)?;

        tracing::info!("============================================");
        tracing::info!("Admin user created automatically");
        tracing::info!("Username: admin");
        tracing::info!("Password saved to: {}", password_path.display());
        tracing::info!("============================================");
    }

    Ok(())
}

fn create_router(state: AppState) -> Router {
    // Public API routes (no auth required)
    let public_routes = Router::new()
        .route("/api/auth/login", post(routes::login));

    // Protected API routes (auth required)
    let protected_routes = Router::new()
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
        // Freqtrade typed endpoints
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
        // Freqtrade API Proxy
        .route("/api/agents/{id}/ft/{*path}", any(routes::proxy_freqtrade))
        .route_layer(middleware::from_fn(auth_middleware));

    // Serve static files
    let static_files = ServeDir::new("web/dist");

    Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .fallback_service(static_files)
        .layer(CorsLayer::permissive())
        .with_state(state)
}

/// Auth middleware: verify JWT token on protected routes
async fn auth_middleware(
    headers: axum::http::HeaderMap,
    request: Request<Body>,
    next: Next,
) -> Response {
    let auth_header = headers
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "));

    let token = match auth_header {
        Some(t) => t,
        None => {
            let mut response = Response::new(Body::from("Unauthorized: missing token"));
            *response.status_mut() = axum::http::StatusCode::UNAUTHORIZED;
            return response;
        }
    };

    if verify_token(token).is_err() {
        let mut response = Response::new(Body::from("Unauthorized: invalid token"));
        *response.status_mut() = axum::http::StatusCode::UNAUTHORIZED;
        return response;
    }

    next.run(request).await
}

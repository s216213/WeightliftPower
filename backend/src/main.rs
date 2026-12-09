//! Dwubój API — Rust nightly, Axum, PostgreSQL + Redis.
//! Zasada widoczności planu jest wymuszana w services/plan_visibility.rs,
//! nie tylko w UI: zawodnik dostaje plan tylko na dziś + od 18:00 na jutro.
mod auth;
mod config;
mod error;
mod models;
mod routes;
mod services;
mod ws;

use axum::{Router, routing::get};
use config::Config;
use services::WsEvent;
use sqlx::postgres::PgPoolOptions;
use std::{
    collections::HashMap,
    net::{IpAddr, SocketAddr},
    sync::Arc,
    time::Instant,
};
use tokio::{
    net::TcpListener,
    signal,
    sync::{Mutex, broadcast},
};
use tower_http::{
    compression::CompressionLayer,
    cors::{AllowHeaders, AllowMethods, AllowOrigin, CorsLayer},
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::TraceLayer,
};

/// Stan aplikacji, współdzielony przez handlery (Clone — tanie uchwyty).
#[derive(Clone)]
pub struct AppState {
    pub pool: sqlx::PgPool,
    pub config: Config,
    /// Broadcast zdarzeń WS (plan_published / plan_updated / pr_new / reminder).
    pub events_tx: broadcast::Sender<WsEvent>,
    /// Klient Redis — None, gdy Redis niedostępny (degradacja, nie crash).
    pub redis_client: Option<redis::Client>,
    /// Rate-limit logowania w pamięci: IP -> czasy prób w ostatniej minucie.
    pub login_attempts: Arc<Mutex<HashMap<IpAddr, Vec<Instant>>>>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // .env tylko lokalnie; w Dockerze zmienne przychodzą z compose.
    let _ = dotenvy::dotenv();
    tracing_subscriber::fmt()
        .with_env_filter(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "dwuboj_api=info,tower_http=info".into()),
        )
        .init();

    let config = Config::from_env()?;
    tracing::info!(
        next_day_from_hour = config.next_day_from_hour,
        pool_max = config.pool_max,
        "start dwuboj-api"
    );

    let pool = PgPoolOptions::new()
        .max_connections(config.pool_max)
        .connect(&config.database_url)
        .await?;
    // Migracje przy starcie (embedded — bez potrzeby plików na dysku).
    sqlx::migrate!("./migrations").run(&pool).await?;
    tracing::info!("migracje OK");

    // Opcjonalny seed pierwszego trenera (tylko gdy brak użytkownika o tym e-mailu).
    if let (Some(email), Some(password)) = (&config.seed_coach_email, &config.seed_coach_password) {
        seed_coach(&pool, email, password).await?;
    }

    // Redis: opcjonalny. Brak połączenia = WS i API działają lokalnie.
    let (events_tx, _) = broadcast::channel::<WsEvent>(256);
    let redis_client = match &config.redis_url {
        Some(url) => match redis::Client::open(url.as_str()) {
            Ok(client) => {
                // Szybki test połączenia (2 s); porażka -> None, nie crash.
                let probe = tokio::time::timeout(
                    std::time::Duration::from_secs(2),
                    client.get_multiplexed_async_connection(),
                )
                .await;
                match probe {
                    Ok(Ok(_)) => {
                        tracing::info!("Redis połączony");
                        let sub_client = client.clone();
                        let sub_tx = events_tx.clone();
                        tokio::spawn(async move {
                            services::redis_subscriber_task(sub_client, sub_tx).await;
                        });
                        Some(client)
                    }
                    _ => {
                        tracing::warn!("Redis niedostępny — działam bez niego");
                        None
                    }
                }
            }
            Err(e) => {
                tracing::warn!(error = %e, "nieprawidłowy REDIS_URL — działam bez Redisa");
                None
            }
        },
        None => {
            tracing::info!("REDIS_URL nieustawiony — WS działa w trybie in-memory");
            None
        }
    };

    let state = AppState {
        pool,
        config: config.clone(),
        events_tx,
        redis_client,
        login_attempts: Arc::new(Mutex::new(HashMap::new())),
    };

    let app = Router::new()
        .route(
            "/health",
            get(|| async { axum::Json(serde_json::json!({"status": "ok"})) }),
        )
        .nest("/api/v1", routes::api_router())
        .route("/ws", get(ws::ws_handler))
        .with_state(state)
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .layer(PropagateRequestIdLayer::new(
            axum::http::HeaderName::from_static("x-request-id"),
        ))
        .layer(SetRequestIdLayer::new(
            axum::http::HeaderName::from_static("x-request-id"),
            MakeRequestUuid,
        ))
        .layer(cors_layer(&config));

    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    let listener = TcpListener::bind(addr).await?;
    tracing::info!("listening on {addr}");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;
    Ok(())
}

/// CORS zawężony do env ALLOWED_ORIGINS (domyślnie localhost).
fn cors_layer(config: &Config) -> CorsLayer {
    let origins: Vec<axum::http::HeaderValue> = config
        .allowed_origins
        .iter()
        .filter_map(|o| o.parse().ok())
        .collect();
    CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods(AllowMethods::list([
            axum::http::Method::GET,
            axum::http::Method::POST,
            axum::http::Method::PUT,
            axum::http::Method::DELETE,
            axum::http::Method::OPTIONS,
        ]))
        .allow_headers(AllowHeaders::list([
            axum::http::header::AUTHORIZATION,
            axum::http::header::CONTENT_TYPE,
            axum::http::header::ACCEPT,
        ]))
}

/// Graceful shutdown: SIGINT (Ctrl+C) lub SIGTERM (Docker/K8s).
async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("nie udało się nasłuchiwać SIGINT");
    };
    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("nie udało się nasłuchiwać SIGTERM")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => tracing::info!("SIGINT — zamykanie"),
        _ = terminate => tracing::info!("SIGTERM — zamykanie"),
    }
}

/// Tworzy konto trenera z env SEED_COACH_* — tylko gdy e-mail nie istnieje.
/// Hasło hashowane Argon2id; trener nie ma flagi must_change_password.
async fn seed_coach(pool: &sqlx::PgPool, email: &str, password: &str) -> anyhow::Result<()> {
    let exists =
        sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM users WHERE email = $1)")
            .bind(email.trim().to_lowercase())
            .fetch_one(pool)
            .await?;
    if exists {
        tracing::info!("seed trenera pominięty — konto istnieje");
        return Ok(());
    }
    let hash = auth::hash_password(password).map_err(|e| anyhow::anyhow!("seed trenera: {e}"))?;
    sqlx::query(
        "INSERT INTO users (email, password_hash, role, name, must_change_password) \
         VALUES ($1, $2, 'coach', 'Trener', false)",
    )
    .bind(email.trim().to_lowercase())
    .bind(hash)
    .execute(pool)
    .await?;
    tracing::info!("seed: utworzono konto trenera");
    Ok(())
}

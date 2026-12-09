mod api;
mod frontend;
mod state;

use crate::state::{AppState, WsEvent};
use axum::Router;
use prism_core::config::Config;
use prism_core::db;
use tokio::sync::broadcast;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "prism=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env()?;
    tracing::info!("Starting Prism on {}:{}", config.host, config.port);

    let db = db::init_pool(&config.database_url).await?;
    let (tx, _) = broadcast::channel::<WsEvent>(512);

    let state = AppState {
        db,
        config: config.clone(),
        tx,
    };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .merge(api::router())
        .fallback(frontend::static_handler)
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let addr = format!("{}:{}", config.host, config.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("Prism listening on http://{}", addr);

    axum::serve(listener, app).await?;
    Ok(())
}

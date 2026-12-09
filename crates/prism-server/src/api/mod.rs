pub mod analytics;
pub mod auth;
pub mod reports;
pub mod send;
pub mod shares;
pub mod teams;
pub mod websites;
pub mod ws;

use crate::state::AppState;
use axum::{
    routing::{delete, get, post},
    Json, Router,
};
use serde_json::json;

async fn info_handler() -> Json<serde_json::Value> {
    Json(json!({
        "ok": true,
        "name": "Prism",
        "version": env!("CARGO_PKG_VERSION"),
        "runtime": "rust-axum-postgres",
    }))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/info", get(info_handler))
        // Public Tracking Ingestion & JS Tracker
        .route("/script.js", get(send::tracker_script))
        .route("/api/send", post(send::ingest_event))
        .route("/api/share/{slug}", get(shares::get_public_share))
        // Auth & API Keys
        .route("/api/auth/status", get(auth::auth_status))
        .route("/api/auth/setup", post(auth::setup))
        .route("/api/auth/login", post(auth::login))
        .route("/api/auth/me", get(auth::me))
        .route("/api/api-keys", get(auth::list_api_keys).post(auth::create_api_key))
        .route("/api/api-keys/{id}", delete(auth::delete_api_key))
        // Teams
        .route("/api/teams", get(teams::list_teams).post(teams::create_team))
        .route("/api/teams/{id}", delete(teams::delete_team))
        // Websites & Shares
        .route("/api/websites", get(websites::list_websites).post(websites::create_website))
        .route(
            "/api/websites/{id}",
            get(websites::get_website).delete(websites::delete_website),
        )
        .route("/api/websites/{id}/reset", post(websites::reset_website))
        .route(
            "/api/websites/{id}/shares",
            get(websites::list_shares).post(websites::create_share),
        )
        // Analytics, Funnels & Retention
        .route("/api/websites/{id}/stats", get(analytics::get_stats))
        .route("/api/websites/{id}/pageviews", get(analytics::get_pageviews))
        .route("/api/websites/{id}/metrics", get(analytics::get_metrics))
        .route("/api/websites/{id}/active", get(analytics::get_active))
        .route("/api/websites/{id}/realtime", get(analytics::get_realtime))
        .route("/api/websites/{id}/retention", get(reports::get_retention))
        .route(
            "/api/websites/{id}/funnels",
            get(reports::list_funnels).post(reports::create_funnel),
        )
        .route(
            "/api/websites/{id}/funnels/{funnel_id}",
            delete(reports::delete_funnel),
        )
        .route(
            "/api/websites/{id}/funnels/{funnel_id}/stats",
            get(reports::get_funnel_stats),
        )
        // WebSocket
        .route("/ws", get(ws::ws_handler))
}

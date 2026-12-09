use prism_core::config::Config;
use serde::Serialize;
use sqlx::PgPool;
use tokio::sync::broadcast;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "event", content = "data")]
pub enum WsEvent {
    #[serde(rename = "event_ingested")]
    EventIngested {
        website_id: Uuid,
        url_path: String,
        event_type: i32,
        event_name: Option<String>,
        country: Option<String>,
    },
}

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub config: Config,
    pub tx: broadcast::Sender<WsEvent>,
}

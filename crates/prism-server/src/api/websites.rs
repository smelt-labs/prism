use crate::api::auth::AuthUser;
use crate::state::AppState;
use axum::{
    extract::{Path, State},
    Json,
};
use prism_core::db::models::{Share, Website};
use prism_core::error::{AppError, AppResult};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct WebsiteInput {
    pub name: String,
    pub domain: String,
}

#[derive(Deserialize)]
pub struct ShareInput {
    pub name: Option<String>,
}

pub async fn list_websites(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let websites: Vec<Website> = sqlx::query_as(
        "SELECT * FROM websites WHERE user_id = $1 AND deleted_at IS NULL ORDER BY created_at DESC",
    )
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(json!({ "ok": true, "websites": websites })))
}

pub async fn create_website(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(input): Json<WebsiteInput>,
) -> AppResult<Json<serde_json::Value>> {
    if input.name.trim().is_empty() || input.domain.trim().is_empty() {
        return Err(AppError::BadRequest("Name and domain are required".to_string()));
    }
    let website: Website = sqlx::query_as(
        "INSERT INTO websites (user_id, name, domain) VALUES ($1, $2, $3) RETURNING *",
    )
    .bind(auth.user_id)
    .bind(input.name.trim())
    .bind(input.domain.trim())
    .fetch_one(&state.db)
    .await?;

    Ok(Json(json!({ "ok": true, "website": website })))
}

pub async fn get_website(
    auth: AuthUser,
    Path(id): Path<Uuid>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let website: Website = sqlx::query_as(
        "SELECT * FROM websites WHERE website_id = $1 AND user_id = $2 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Website not found".to_string()))?;

    Ok(Json(json!({ "ok": true, "website": website })))
}

pub async fn delete_website(
    auth: AuthUser,
    Path(id): Path<Uuid>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    sqlx::query("UPDATE websites SET deleted_at = NOW() WHERE website_id = $1 AND user_id = $2")
        .bind(id)
        .bind(auth.user_id)
        .execute(&state.db)
        .await?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn reset_website(
    auth: AuthUser,
    Path(id): Path<Uuid>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let exists: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM websites WHERE website_id = $1 AND user_id = $2 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(auth.user_id)
    .fetch_one(&state.db)
    .await?;
    if exists == 0 {
        return Err(AppError::NotFound("Website not found".to_string()));
    }

    sqlx::query("DELETE FROM website_events WHERE website_id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;
    sqlx::query("DELETE FROM sessions WHERE website_id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;
    sqlx::query("UPDATE websites SET reset_at = NOW() WHERE website_id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;

    Ok(Json(json!({ "ok": true })))
}

pub async fn list_shares(
    auth: AuthUser,
    Path(website_id): Path<Uuid>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let shares: Vec<Share> = sqlx::query_as(
        "SELECT s.* FROM shares s
         JOIN websites w ON s.website_id = w.website_id
         WHERE s.website_id = $1 AND w.user_id = $2
         ORDER BY s.created_at DESC",
    )
    .bind(website_id)
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(json!({ "ok": true, "shares": shares })))
}

pub async fn create_share(
    auth: AuthUser,
    Path(website_id): Path<Uuid>,
    State(state): State<AppState>,
    Json(input): Json<ShareInput>,
) -> AppResult<Json<serde_json::Value>> {
    let exists: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM websites WHERE website_id = $1 AND user_id = $2 AND deleted_at IS NULL",
    )
    .bind(website_id)
    .bind(auth.user_id)
    .fetch_one(&state.db)
    .await?;
    if exists == 0 {
        return Err(AppError::NotFound("Website not found".to_string()));
    }

    let slug = Uuid::new_v4().to_string().replace('-', "")[..12].to_string();
    let share: Share = sqlx::query_as(
        "INSERT INTO shares (website_id, name, slug) VALUES ($1, $2, $3) RETURNING *",
    )
    .bind(website_id)
    .bind(input.name.as_deref().unwrap_or("Public Share"))
    .bind(&slug)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(json!({ "ok": true, "share": share })))
}

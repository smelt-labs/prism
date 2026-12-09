use crate::api::analytics::{query_metrics, query_stats, query_timeseries, resolve_range, RangeQuery};
use crate::state::AppState;
use axum::{
    extract::{Path, Query, State},
    Json,
};
use prism_core::db::models::Website;
use prism_core::error::{AppError, AppResult};
use serde_json::json;

pub async fn get_public_share(
    Path(slug): Path<String>,
    Query(q): Query<RangeQuery>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let website: Website = sqlx::query_as(
        "SELECT w.* FROM websites w
         JOIN shares s ON w.website_id = s.website_id
         WHERE s.slug = $1 AND w.deleted_at IS NULL",
    )
    .bind(&slug)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Share link not found".to_string()))?;

    let (start, end) = resolve_range(&q);
    let unit = match q.unit.as_deref() {
        Some("hour") => "hour",
        Some("month") => "month",
        _ => "day",
    };

    let stats = query_stats(&state, website.website_id, start, end).await?;
    let (pageviews, sessions) =
        query_timeseries(&state, website.website_id, start, end, unit).await?;
    let paths = query_metrics(&state, website.website_id, start, end, "path", 10).await?;
    let referrers =
        query_metrics(&state, website.website_id, start, end, "referrer", 10).await?;
    let browsers = query_metrics(&state, website.website_id, start, end, "browser", 10).await?;
    let countries = query_metrics(&state, website.website_id, start, end, "country", 10).await?;

    Ok(Json(json!({
        "ok": true,
        "website": { "website_id": website.website_id, "name": website.name, "domain": website.domain },
        "stats": stats,
        "pageviews": pageviews,
        "sessions": sessions,
        "paths": paths,
        "referrers": referrers,
        "browsers": browsers,
        "countries": countries,
    })))
}

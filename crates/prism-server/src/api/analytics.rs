use crate::api::auth::AuthUser;
use crate::state::AppState;
use axum::{
    extract::{Path, Query, State},
    Json,
};
use chrono::{DateTime, Duration, Utc};
use prism_core::db::models::{MetricPoint, TimeseriesPoint};
use prism_core::error::{AppError, AppResult};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct RangeQuery {
    #[serde(rename = "startAt")]
    pub start_at: Option<i64>,
    #[serde(rename = "endAt")]
    pub end_at: Option<i64>,
    pub unit: Option<String>,
    #[serde(rename = "type")]
    pub metric_type: Option<String>,
    pub limit: Option<i64>,
}

pub fn resolve_range(q: &RangeQuery) -> (DateTime<Utc>, DateTime<Utc>) {
    let end = q
        .end_at
        .and_then(DateTime::from_timestamp_millis)
        .unwrap_or_else(Utc::now);
    let start = q
        .start_at
        .and_then(DateTime::from_timestamp_millis)
        .unwrap_or_else(|| end - Duration::days(7));
    (start, end)
}

async fn ensure_owner(state: &AppState, website_id: Uuid, user_id: Uuid) -> AppResult<()> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM websites WHERE website_id = $1 AND user_id = $2 AND deleted_at IS NULL",
    )
    .bind(website_id)
    .bind(user_id)
    .fetch_one(&state.db)
    .await?;
    if count == 0 {
        return Err(AppError::NotFound("Website not found".to_string()));
    }
    Ok(())
}

pub async fn get_stats(
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Query(q): Query<RangeQuery>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    ensure_owner(&state, id, auth.user_id).await?;
    let (start, end) = resolve_range(&q);
    let stats = query_stats(&state, id, start, end).await?;
    Ok(Json(json!({ "ok": true, "stats": stats })))
}

pub async fn query_stats(
    state: &AppState,
    website_id: Uuid,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> AppResult<serde_json::Value> {
    let row: (i64, i64, i64, i64, i64) = sqlx::query_as(
        "WITH visits AS (
            SELECT
                session_id,
                visit_id,
                COUNT(*) FILTER (WHERE event_type = 1) AS pv,
                COUNT(*) FILTER (WHERE event_type = 2) AS ce,
                EXTRACT(EPOCH FROM (MAX(created_at) - MIN(created_at)))::BIGINT AS dur
            FROM website_events
            WHERE website_id = $1 AND created_at >= $2 AND created_at <= $3
            GROUP BY session_id, visit_id
            HAVING COUNT(*) FILTER (WHERE event_type = 1) > 0
        )
        SELECT
            COALESCE(SUM(pv), 0)::BIGINT AS pageviews,
            COUNT(DISTINCT session_id)::BIGINT AS visitors,
            COUNT(DISTINCT visit_id)::BIGINT AS visits,
            COUNT(*) FILTER (WHERE pv = 1 AND ce = 0)::BIGINT AS bounces,
            COALESCE(SUM(dur), 0)::BIGINT AS totaltime
        FROM visits",
    )
    .bind(website_id)
    .bind(start)
    .bind(end)
    .fetch_one(&state.db)
    .await?;

    Ok(json!({
        "pageviews": row.0,
        "visitors": row.1,
        "visits": row.2,
        "bounces": row.3,
        "totaltime": row.4,
    }))
}

pub async fn get_pageviews(
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Query(q): Query<RangeQuery>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    ensure_owner(&state, id, auth.user_id).await?;
    let (start, end) = resolve_range(&q);
    let unit = match q.unit.as_deref() {
        Some("hour") => "hour",
        Some("month") => "month",
        _ => "day",
    };

    let (pageviews, sessions) = query_timeseries(&state, id, start, end, unit).await?;
    Ok(Json(json!({
        "ok": true,
        "pageviews": pageviews,
        "sessions": sessions,
    })))
}

pub async fn query_timeseries(
    state: &AppState,
    website_id: Uuid,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    unit: &str,
) -> AppResult<(Vec<TimeseriesPoint>, Vec<TimeseriesPoint>)> {
    let pv_sql = format!(
        "SELECT to_char(date_trunc('{unit}', created_at), 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS x,
                COUNT(*)::BIGINT AS y
         FROM website_events
         WHERE website_id = $1 AND event_type = 1 AND created_at >= $2 AND created_at <= $3
         GROUP BY 1 ORDER BY 1 ASC"
    );
    let pageviews: Vec<TimeseriesPoint> = sqlx::query_as(&pv_sql)
        .bind(website_id)
        .bind(start)
        .bind(end)
        .fetch_all(&state.db)
        .await?;

    let ses_sql = format!(
        "SELECT to_char(date_trunc('{unit}', created_at), 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS x,
                COUNT(DISTINCT session_id)::BIGINT AS y
         FROM website_events
         WHERE website_id = $1 AND created_at >= $2 AND created_at <= $3
         GROUP BY 1 ORDER BY 1 ASC"
    );
    let sessions: Vec<TimeseriesPoint> = sqlx::query_as(&ses_sql)
        .bind(website_id)
        .bind(start)
        .bind(end)
        .fetch_all(&state.db)
        .await?;

    Ok((pageviews, sessions))
}

pub async fn get_metrics(
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Query(q): Query<RangeQuery>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    ensure_owner(&state, id, auth.user_id).await?;
    let (start, end) = resolve_range(&q);
    let metric_type = q.metric_type.as_deref().unwrap_or("path");
    let limit = q.limit.unwrap_or(20).clamp(1, 200);
    let metrics = query_metrics(&state, id, start, end, metric_type, limit).await?;
    Ok(Json(json!({ "ok": true, "metrics": metrics })))
}

pub async fn query_metrics(
    state: &AppState,
    website_id: Uuid,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    metric_type: &str,
    limit: i64,
) -> AppResult<Vec<MetricPoint>> {
    let sql = match metric_type {
        "referrer" | "domain" => {
            "SELECT COALESCE(referrer_domain, '(direct)') AS x, COUNT(DISTINCT session_id)::BIGINT AS y
             FROM website_events
             WHERE website_id = $1 AND event_type = 1 AND created_at >= $2 AND created_at <= $3
             GROUP BY 1 ORDER BY y DESC LIMIT $4"
        }
        "title" => {
            "SELECT COALESCE(page_title, '(untitled)') AS x, COUNT(DISTINCT session_id)::BIGINT AS y
             FROM website_events
             WHERE website_id = $1 AND event_type = 1 AND created_at >= $2 AND created_at <= $3
             GROUP BY 1 ORDER BY y DESC LIMIT $4"
        }
        "utmSource" => {
            "SELECT utm_source AS x, COUNT(DISTINCT session_id)::BIGINT AS y
             FROM website_events
             WHERE website_id = $1 AND utm_source IS NOT NULL AND created_at >= $2 AND created_at <= $3
             GROUP BY 1 ORDER BY y DESC LIMIT $4"
        }
        "event" => {
            "SELECT event_name AS x, COUNT(*)::BIGINT AS y
             FROM website_events
             WHERE website_id = $1 AND event_type = 2 AND event_name IS NOT NULL AND created_at >= $2 AND created_at <= $3
             GROUP BY 1 ORDER BY y DESC LIMIT $4"
        }
        "browser" => {
            "SELECT COALESCE(s.browser, 'unknown') AS x, COUNT(DISTINCT e.session_id)::BIGINT AS y
             FROM website_events e JOIN sessions s ON e.session_id = s.session_id
             WHERE e.website_id = $1 AND e.created_at >= $2 AND e.created_at <= $3
             GROUP BY 1 ORDER BY y DESC LIMIT $4"
        }
        "os" => {
            "SELECT COALESCE(s.os, 'unknown') AS x, COUNT(DISTINCT e.session_id)::BIGINT AS y
             FROM website_events e JOIN sessions s ON e.session_id = s.session_id
             WHERE e.website_id = $1 AND e.created_at >= $2 AND e.created_at <= $3
             GROUP BY 1 ORDER BY y DESC LIMIT $4"
        }
        "device" => {
            "SELECT COALESCE(s.device, 'unknown') AS x, COUNT(DISTINCT e.session_id)::BIGINT AS y
             FROM website_events e JOIN sessions s ON e.session_id = s.session_id
             WHERE e.website_id = $1 AND e.created_at >= $2 AND e.created_at <= $3
             GROUP BY 1 ORDER BY y DESC LIMIT $4"
        }
        "country" => {
            "SELECT COALESCE(s.country, 'XX') AS x, COUNT(DISTINCT e.session_id)::BIGINT AS y
             FROM website_events e JOIN sessions s ON e.session_id = s.session_id
             WHERE e.website_id = $1 AND e.created_at >= $2 AND e.created_at <= $3
             GROUP BY 1 ORDER BY y DESC LIMIT $4"
        }
        "language" => {
            "SELECT COALESCE(LOWER(LEFT(s.language, 2)), 'unknown') AS x, COUNT(DISTINCT e.session_id)::BIGINT AS y
             FROM website_events e JOIN sessions s ON e.session_id = s.session_id
             WHERE e.website_id = $1 AND e.created_at >= $2 AND e.created_at <= $3
             GROUP BY 1 ORDER BY y DESC LIMIT $4"
        }
        _ => {
            "SELECT url_path AS x, COUNT(DISTINCT session_id)::BIGINT AS y
             FROM website_events
             WHERE website_id = $1 AND event_type = 1 AND created_at >= $2 AND created_at <= $3
             GROUP BY 1 ORDER BY y DESC LIMIT $4"
        }
    };

    let rows: Vec<MetricPoint> = sqlx::query_as(sql)
        .bind(website_id)
        .bind(start)
        .bind(end)
        .bind(limit)
        .fetch_all(&state.db)
        .await?;

    Ok(rows)
}

pub async fn get_active(
    auth: AuthUser,
    Path(id): Path<Uuid>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    ensure_owner(&state, id, auth.user_id).await?;
    let visitors: i64 = sqlx::query_scalar(
        "SELECT COUNT(DISTINCT session_id)::BIGINT FROM website_events
         WHERE website_id = $1 AND created_at >= NOW() - INTERVAL '5 minutes'",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(json!({ "ok": true, "visitors": visitors })))
}

pub async fn get_realtime(
    auth: AuthUser,
    Path(id): Path<Uuid>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    ensure_owner(&state, id, auth.user_id).await?;
    let end = Utc::now();
    let start = end - Duration::minutes(30);

    let events: Vec<(Uuid, String, i32, Option<String>, Option<String>, DateTime<Utc>)> =
        sqlx::query_as(
            "SELECT e.event_id, e.url_path, e.event_type, e.event_name, s.country, e.created_at
             FROM website_events e
             JOIN sessions s ON e.session_id = s.session_id
             WHERE e.website_id = $1 AND e.created_at >= $2
             ORDER BY e.created_at DESC LIMIT 50",
        )
        .bind(id)
        .bind(start)
        .fetch_all(&state.db)
        .await?;

    let stats = query_stats(&state, id, start, end).await?;
    let urls = query_metrics(&state, id, start, end, "path", 10).await?;
    let countries = query_metrics(&state, id, start, end, "country", 10).await?;

    let feed: Vec<serde_json::Value> = events
        .into_iter()
        .map(|(eid, path, etype, ename, country, ts)| {
            json!({
                "event_id": eid,
                "url_path": path,
                "event_type": etype,
                "event_name": ename,
                "country": country,
                "created_at": ts,
            })
        })
        .collect();

    Ok(Json(json!({
        "ok": true,
        "totals": stats,
        "urls": urls,
        "countries": countries,
        "events": feed,
    })))
}

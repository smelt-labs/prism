use crate::api::analytics::{resolve_range, RangeQuery};
use crate::api::auth::AuthUser;
use crate::state::AppState;
use axum::{
    extract::{Path, Query, State},
    Json,
};
use prism_core::db::models::Report;
use prism_core::error::{AppError, AppResult};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunnelStep {
    #[serde(rename = "type")]
    pub step_type: String, // "path" | "event"
    pub value: String,
}

#[derive(Deserialize)]
pub struct CreateFunnelInput {
    pub name: String,
    pub description: Option<String>,
    pub steps: Vec<FunnelStep>,
}

pub async fn list_funnels(
    auth: AuthUser,
    Path(website_id): Path<Uuid>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let funnels: Vec<Report> = sqlx::query_as(
        "SELECT r.* FROM reports r
         JOIN websites w ON r.website_id = w.website_id
         WHERE r.website_id = $1 AND w.user_id = $2 AND r.type = 'funnel'
         ORDER BY r.created_at DESC",
    )
    .bind(website_id)
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(json!({ "ok": true, "funnels": funnels })))
}

pub async fn create_funnel(
    auth: AuthUser,
    Path(website_id): Path<Uuid>,
    State(state): State<AppState>,
    Json(input): Json<CreateFunnelInput>,
) -> AppResult<Json<serde_json::Value>> {
    if input.name.trim().is_empty() || input.steps.is_empty() {
        return Err(AppError::BadRequest(
            "Funnel name and at least one step are required".to_string(),
        ));
    }

    let params = json!({ "steps": input.steps });
    let report: Report = sqlx::query_as(
        "INSERT INTO reports (user_id, website_id, type, name, description, parameters)
         VALUES ($1, $2, 'funnel', $3, $4, $5) RETURNING *",
    )
    .bind(auth.user_id)
    .bind(website_id)
    .bind(input.name.trim())
    .bind(input.description.as_deref().unwrap_or(""))
    .bind(&params)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(json!({ "ok": true, "funnel": report })))
}

pub async fn delete_funnel(
    auth: AuthUser,
    Path((website_id, funnel_id)): Path<(Uuid, Uuid)>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    sqlx::query(
        "DELETE FROM reports WHERE report_id = $1 AND website_id = $2 AND user_id = $3",
    )
    .bind(funnel_id)
    .bind(website_id)
    .bind(auth.user_id)
    .execute(&state.db)
    .await?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn get_funnel_stats(
    auth: AuthUser,
    Path((website_id, funnel_id)): Path<(Uuid, Uuid)>,
    Query(q): Query<RangeQuery>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let report: Report = sqlx::query_as(
        "SELECT r.* FROM reports r
         JOIN websites w ON r.website_id = w.website_id
         WHERE r.report_id = $1 AND r.website_id = $2 AND w.user_id = $3",
    )
    .bind(funnel_id)
    .bind(website_id)
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Funnel not found".to_string()))?;

    let steps: Vec<FunnelStep> =
        serde_json::from_value(report.parameters["steps"].clone()).unwrap_or_default();
    let (start, end) = resolve_range(&q);

    // Fetch session events in range ordered by time to evaluate sequential funnel steps
    let rows: Vec<(Uuid, i32, String, Option<String>)> = sqlx::query_as(
        "SELECT session_id, event_type, url_path, event_name
         FROM website_events
         WHERE website_id = $1 AND created_at >= $2 AND created_at <= $3
         ORDER BY session_id, created_at ASC",
    )
    .bind(website_id)
    .bind(start)
    .bind(end)
    .fetch_all(&state.db)
    .await?;

    let mut step_counts = vec![0i64; steps.len()];
    let mut curr_session: Option<Uuid> = None;
    let mut matched_step: usize = 0;

    for (sid, etype, path, ename) in rows {
        if curr_session != Some(sid) {
            curr_session = Some(sid);
            matched_step = 0;
        }
        if matched_step < steps.len() {
            let step = &steps[matched_step];
            let is_match = if step.step_type == "event" {
                etype == 2 && ename.as_deref() == Some(step.value.as_str())
            } else {
                etype == 1 && path == step.value
            };
            if is_match {
                step_counts[matched_step] += 1;
                matched_step += 1;
            }
        }
    }

    let first = step_counts.first().copied().unwrap_or(0);
    let results: Vec<serde_json::Value> = steps
        .iter()
        .enumerate()
        .map(|(idx, s)| {
            let visitors = step_counts[idx];
            let prev = if idx == 0 { first } else { step_counts[idx - 1] };
            let dropoff = (prev - visitors).max(0);
            let conversion = if first > 0 {
                ((visitors as f64 / first as f64) * 10000.0).round() / 100.0
            } else {
                0.0
            };
            json!({
                "type": s.step_type,
                "value": s.value,
                "visitors": visitors,
                "dropoff": dropoff,
                "conversionPercentage": conversion,
            })
        })
        .collect();

    Ok(Json(json!({ "ok": true, "funnel": report, "steps": results })))
}

pub async fn get_retention(
    auth: AuthUser,
    Path(website_id): Path<Uuid>,
    Query(q): Query<RangeQuery>,
    State(state): State<AppState>,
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

    let (start, end) = resolve_range(&q);

    let rows: Vec<(String, i32, i64, i64)> = sqlx::query_as(
        "WITH cohort_items AS (
            SELECT session_id, DATE(MIN(created_at)) AS cohort_date
            FROM website_events
            WHERE website_id = $1 AND created_at >= $2 AND created_at <= $3
            GROUP BY session_id
        ),
        user_activities AS (
            SELECT DISTINCT e.session_id, (DATE(e.created_at) - c.cohort_date)::INTEGER AS day_number
            FROM website_events e
            JOIN cohort_items c ON e.session_id = c.session_id
            WHERE e.website_id = $1 AND e.created_at >= $2 AND e.created_at <= $3
        ),
        cohort_size AS (
            SELECT cohort_date, COUNT(*)::BIGINT AS total_users
            FROM cohort_items
            GROUP BY cohort_date
        )
        SELECT
            to_char(c.cohort_date, 'YYYY-MM-DD') AS date,
            a.day_number AS day,
            s.total_users AS visitors,
            COUNT(DISTINCT a.session_id)::BIGINT AS return_visitors
        FROM user_activities a
        JOIN cohort_items c ON a.session_id = c.session_id
        JOIN cohort_size s ON c.cohort_date = s.cohort_date
        WHERE a.day_number >= 0 AND a.day_number <= 30
        GROUP BY c.cohort_date, a.day_number, s.total_users
        ORDER BY c.cohort_date ASC, a.day_number ASC",
    )
    .bind(website_id)
    .bind(start)
    .bind(end)
    .fetch_all(&state.db)
    .await?;

    let retention: Vec<serde_json::Value> = rows
        .into_iter()
        .map(|(date, day, visitors, return_visitors)| {
            let pct = if visitors > 0 {
                ((return_visitors as f64 / visitors as f64) * 10000.0).round() / 100.0
            } else {
                0.0
            };
            json!({
                "date": date,
                "day": day,
                "visitors": visitors,
                "returnVisitors": return_visitors,
                "percentage": pct,
            })
        })
        .collect();

    Ok(Json(json!({ "ok": true, "retention": retention })))
}

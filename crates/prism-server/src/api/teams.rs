use crate::api::auth::AuthUser;
use crate::state::AppState;
use axum::{
    extract::{Path, State},
    Json,
};
use prism_core::db::models::Team;
use prism_core::error::{AppError, AppResult};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct CreateTeamInput {
    pub name: String,
}

pub async fn list_teams(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let teams: Vec<Team> = sqlx::query_as(
        "SELECT t.* FROM teams t
         JOIN team_users tu ON t.team_id = tu.team_id
         WHERE tu.user_id = $1
         ORDER BY t.created_at DESC",
    )
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(json!({ "ok": true, "teams": teams })))
}

pub async fn create_team(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(input): Json<CreateTeamInput>,
) -> AppResult<Json<serde_json::Value>> {
    if input.name.trim().is_empty() {
        return Err(AppError::BadRequest("Team name is required".to_string()));
    }

    let access_code = Uuid::new_v4().to_string().replace('-', "")[..10].to_string();
    let mut tx = state.db.begin().await?;

    let team: Team = sqlx::query_as(
        "INSERT INTO teams (name, access_code) VALUES ($1, $2) RETURNING *",
    )
    .bind(input.name.trim())
    .bind(&access_code)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        "INSERT INTO team_users (team_id, user_id, role) VALUES ($1, $2, 'team-owner')",
    )
    .bind(team.team_id)
    .bind(auth.user_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(Json(json!({ "ok": true, "team": team })))
}

pub async fn delete_team(
    auth: AuthUser,
    Path(id): Path<Uuid>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    sqlx::query(
        "DELETE FROM teams t USING team_users tu
         WHERE t.team_id = tu.team_id AND t.team_id = $1 AND tu.user_id = $2 AND tu.role = 'team-owner'",
    )
    .bind(id)
    .bind(auth.user_id)
    .execute(&state.db)
    .await?;

    Ok(Json(json!({ "ok": true })))
}

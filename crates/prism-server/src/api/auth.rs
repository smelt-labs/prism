use crate::state::AppState;
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::{
    extract::{FromRequestParts, Path, State},
    http::{header::AUTHORIZATION, request::Parts},
    Json,
};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use prism_core::db::models::{ApiKey, User};
use prism_core::error::{AppError, AppResult};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: Uuid,
    pub username: String,
    pub role: String,
    pub exp: usize,
}

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub username: String,
    pub role: String,
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let raw_api_key = parts
            .headers
            .get("x-api-key")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string())
            .or_else(|| {
                parts
                    .headers
                    .get(AUTHORIZATION)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.strip_prefix("Bearer "))
                    .filter(|t| t.starts_with("pr_"))
                    .map(|s| s.to_string())
            });

        if let Some(api_key) = raw_api_key {
            let key_hash = hash_api_key(&api_key);
            let row: Option<(Uuid, String, String)> = sqlx::query_as(
                "SELECT u.user_id, u.username, u.role FROM api_keys ak
                 JOIN users u ON ak.user_id = u.user_id
                 WHERE ak.key_hash = $1",
            )
            .bind(&key_hash)
            .fetch_optional(&state.db)
            .await?;

            let (user_id, username, role) =
                row.ok_or_else(|| AppError::Unauthorized("Invalid API key".to_string()))?;
            return Ok(AuthUser {
                user_id,
                username,
                role,
            });
        }

        let auth_header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| AppError::Unauthorized("Missing Authorization header".to_string()))?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or_else(|| AppError::Unauthorized("Invalid Authorization format".to_string()))?;

        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(state.config.app_secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|_| AppError::Unauthorized("Invalid or expired token".to_string()))?;

        Ok(AuthUser {
            user_id: token_data.claims.sub,
            username: token_data.claims.username,
            role: token_data.claims.role,
        })
    }
}

#[derive(Deserialize)]
pub struct AuthRequest {
    pub username: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct CreateApiKeyInput {
    pub name: String,
}

pub async fn auth_status(State(state): State<AppState>) -> AppResult<Json<serde_json::Value>> {
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&state.db)
        .await?;
    Ok(Json(json!({ "ok": true, "needSetup": count == 0 })))
}

pub async fn setup(
    State(state): State<AppState>,
    Json(req): Json<AuthRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&state.db)
        .await?;
    if count > 0 {
        return Err(AppError::Conflict("Admin user already exists".to_string()));
    }
    if req.username.trim().is_empty() || req.password.len() < 6 {
        return Err(AppError::BadRequest(
            "Username required and password must be at least 6 characters".to_string(),
        ));
    }

    let hash = hash_password(&req.password)?;
    let user: User = sqlx::query_as(
        "INSERT INTO users (username, password_hash, role, display_name)
         VALUES ($1, $2, 'admin', $1) RETURNING *",
    )
    .bind(req.username.trim())
    .bind(&hash)
    .fetch_one(&state.db)
    .await?;

    let token = create_jwt(user.user_id, &user.username, &user.role, &state.config.app_secret)?;
    Ok(Json(json!({ "ok": true, "token": token, "user": user })))
}

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<AuthRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let user: Option<User> = sqlx::query_as("SELECT * FROM users WHERE username = $1")
        .bind(req.username.trim())
        .fetch_optional(&state.db)
        .await?;

    let user = user.ok_or_else(|| AppError::Unauthorized("Invalid credentials".to_string()))?;
    if !verify_password(&req.password, &user.password_hash) {
        return Err(AppError::Unauthorized("Invalid credentials".to_string()));
    }

    let token = create_jwt(user.user_id, &user.username, &user.role, &state.config.app_secret)?;
    Ok(Json(json!({ "ok": true, "token": token, "user": user })))
}

pub async fn me(auth: AuthUser) -> AppResult<Json<serde_json::Value>> {
    Ok(Json(json!({
        "ok": true,
        "user": { "user_id": auth.user_id, "username": auth.username, "role": auth.role }
    })))
}

pub async fn list_api_keys(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let keys: Vec<ApiKey> = sqlx::query_as(
        "SELECT * FROM api_keys WHERE user_id = $1 ORDER BY created_at DESC",
    )
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(json!({ "ok": true, "apiKeys": keys })))
}

pub async fn create_api_key(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(input): Json<CreateApiKeyInput>,
) -> AppResult<Json<serde_json::Value>> {
    if input.name.trim().is_empty() {
        return Err(AppError::BadRequest("Name is required".to_string()));
    }
    let raw = format!("pr_{}", Uuid::new_v4().to_string().replace('-', ""));
    let prefix = raw[..10].to_string();
    let hashed = hash_api_key(&raw);

    let api_key: ApiKey = sqlx::query_as(
        "INSERT INTO api_keys (user_id, name, key_prefix, key_hash)
         VALUES ($1, $2, $3, $4) RETURNING *",
    )
    .bind(auth.user_id)
    .bind(input.name.trim())
    .bind(&prefix)
    .bind(&hashed)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(json!({ "ok": true, "apiKey": api_key, "key": raw })))
}

pub async fn delete_api_key(
    auth: AuthUser,
    Path(id): Path<Uuid>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    sqlx::query("DELETE FROM api_keys WHERE api_key_id = $1 AND user_id = $2")
        .bind(id)
        .bind(auth.user_id)
        .execute(&state.db)
        .await?;
    Ok(Json(json!({ "ok": true })))
}

pub fn hash_api_key(raw: &str) -> String {
    let digest = Sha256::digest(raw.as_bytes());
    digest.iter().map(|b| format!("{:02x}", b)).collect()
}

fn hash_password(password: &str) -> AppResult<String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Hash error: {}", e)))
}

fn verify_password(password: &str, hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

fn create_jwt(user_id: Uuid, username: &str, role: &str, secret: &str) -> AppResult<String> {
    let exp = (chrono::Utc::now() + chrono::Duration::days(30)).timestamp() as usize;
    let claims = Claims {
        sub: user_id,
        username: username.to_string(),
        role: role.to_string(),
        exp,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(anyhow::anyhow!("JWT error: {}", e)))
}

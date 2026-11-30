use axum::{extract::State, Json};
use serde_json::{json, Value};
use sqlx::PgPool;

use crate::{
    error::AppError,
    middleware::{create_jwt, hash_password, verify_password, AuthUser},
    models::{AuthResponse, LoginRequest, RegisterRequest, User, UserDto},
};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub jwt_secret: String,
}

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    if payload.email.trim().is_empty() || payload.password.trim().len() < 6 {
        return Err(AppError::BadRequest(
            "Email must not be empty and password must be at least 6 characters".to_string(),
        ));
    }

    let existing_user = sqlx::query_as::<_, User>(
        "SELECT id, email, password_hash, full_name, role, avatar_url, created_at, updated_at FROM users WHERE email = $1",
    )
    .bind(&payload.email)
    .fetch_optional(&state.db)
    .await?;

    if existing_user.is_some() {
        return Err(AppError::BadRequest("An account with this email already exists".to_string()));
    }

    let password_hash = hash_password(&payload.password)?;

    let user = sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (email, password_hash, full_name, role)
        VALUES ($1, $2, $3, 'customer')
        RETURNING id, email, password_hash, full_name, role, avatar_url, created_at, updated_at
        "#,
    )
    .bind(&payload.email)
    .bind(&password_hash)
    .bind(&payload.full_name)
    .fetch_one(&state.db)
    .await?;

    let token = create_jwt(user.id, &user.email, &user.role, &state.jwt_secret)?;

    Ok(Json(AuthResponse {
        token,
        user: UserDto::from(user),
    }))
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let user = sqlx::query_as::<_, User>(
        "SELECT id, email, password_hash, full_name, role, avatar_url, created_at, updated_at FROM users WHERE email = $1",
    )
    .bind(&payload.email)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::Unauthorized("Invalid email or password".to_string()))?;

    let is_valid = verify_password(&payload.password, &user.password_hash)?;
    if !is_valid {
        return Err(AppError::Unauthorized("Invalid email or password".to_string()));
    }

    let token = create_jwt(user.id, &user.email, &user.role, &state.jwt_secret)?;

    Ok(Json(AuthResponse {
        token,
        user: UserDto::from(user),
    }))
}

pub async fn me(
    auth_user: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let user = sqlx::query_as::<_, User>(
        "SELECT id, email, password_hash, full_name, role, avatar_url, created_at, updated_at FROM users WHERE id = $1",
    )
    .bind(auth_user.id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    Ok(Json(json!({
        "success": true,
        "user": UserDto::from(user)
    })))
}

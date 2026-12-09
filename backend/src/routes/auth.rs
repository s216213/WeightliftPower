//! Auth: login, refresh (rotacja), zmiana hasła, zakładanie zawodnika przez trenera.
use super::{ok_json, validate_input};
use crate::{
    AppState,
    auth::{
        ACCESS_TOKEN_TTL_MIN, AuthUser, REFRESH_TOKEN_TTL_DAYS, check_login_rate_limit,
        hash_password, hash_refresh_token, issue_access_token, new_refresh_token, verify_password,
    },
    error::{ApiError, ApiResult},
    models::*,
    services::audit_log,
};
use axum::{
    Json,
    extract::{ConnectInfo, State},
    http::StatusCode,
};
use chrono::{Duration, Utc};
use std::net::SocketAddr;
use uuid::Uuid;

/// POST /api/v1/auth/login — rate-limit 5/min/IP, Argon2id.
/// Zwraca access (15 min) + refresh (30 dni) oraz flagę must_change_password.
pub async fn login(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Json(body): Json<LoginRequest>,
) -> ApiResult<Json<TokenResponse>> {
    check_login_rate_limit(&state, addr.ip()).await?;
    validate_input(&body)?;

    let user = sqlx::query_as::<_, UserRow>(
        "SELECT id, email, password_hash, role, name, must_change_password, created_at \
         FROM users WHERE email = $1",
    )
    .bind(body.email.trim().to_lowercase())
    .fetch_optional(&state.pool)
    .await
    .map_err(ApiError::from_db)?;

    // Celowo ten sam błąd dla złego e-maila i hasła (bez wycieku, który istnieje).
    let Some(user) = user else {
        return Err(ApiError::Unauthorized);
    };
    if !verify_password(&body.password, &user.password_hash) {
        return Err(ApiError::Unauthorized);
    }

    // Dla zawodnika: athletes.id do claimu tokenu.
    let athlete_id = if user.role == Role::Athlete {
        sqlx::query_as::<_, (Uuid,)>("SELECT id FROM athletes WHERE user_id = $1")
            .bind(user.id)
            .fetch_optional(&state.pool)
            .await
            .map_err(ApiError::from_db)?
            .map(|(id,)| id)
    } else {
        None
    };

    let access = issue_access_token(user.id, user.role, athlete_id, &state.config.jwt_secret)?;
    let (refresh_token, refresh_hash) = new_refresh_token();
    sqlx::query("INSERT INTO refresh_tokens (user_id, token_hash, expires_at) VALUES ($1, $2, $3)")
        .bind(user.id)
        .bind(refresh_hash)
        .bind(Utc::now() + Duration::days(REFRESH_TOKEN_TTL_DAYS))
        .execute(&state.pool)
        .await
        .map_err(ApiError::from_db)?;

    Ok(Json(TokenResponse {
        access_token: access,
        refresh_token,
        token_type: "Bearer",
        expires_in: ACCESS_TOKEN_TTL_MIN * 60,
        must_change_password: user.must_change_password,
        role: user.role,
        user_id: user.id,
    }))
}

/// POST /api/v1/auth/refresh — rotacja: stary refresh jest unieważniany,
/// wydawana jest nowa para access + refresh.
pub async fn refresh(
    State(state): State<AppState>,
    Json(body): Json<RefreshRequest>,
) -> ApiResult<Json<TokenResponse>> {
    validate_input(&body)?;
    let hash = hash_refresh_token(&body.refresh_token);

    let token_row = sqlx::query_as::<_, RefreshTokenRow>(
        "SELECT id, user_id, expires_at, revoked_at FROM refresh_tokens \
         WHERE token_hash = $1 AND revoked_at IS NULL AND expires_at > now()",
    )
    .bind(&hash)
    .fetch_optional(&state.pool)
    .await
    .map_err(ApiError::from_db)?;
    let Some(token_row) = token_row else {
        return Err(ApiError::Unauthorized);
    };

    let user = sqlx::query_as::<_, UserRow>(
        "SELECT id, email, password_hash, role, name, must_change_password, created_at \
         FROM users WHERE id = $1",
    )
    .bind(token_row.user_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(ApiError::from_db)?
    .ok_or(ApiError::Unauthorized)?;

    // Rotacja w jednej transakcji: revoke starego + zapis nowego.
    let mut tx = state.pool.begin().await.map_err(ApiError::from_db)?;
    sqlx::query("UPDATE refresh_tokens SET revoked_at = now() WHERE id = $1")
        .bind(token_row.id)
        .execute(&mut *tx)
        .await
        .map_err(ApiError::from_db)?;
    let (refresh_token, refresh_hash) = new_refresh_token();
    sqlx::query("INSERT INTO refresh_tokens (user_id, token_hash, expires_at) VALUES ($1, $2, $3)")
        .bind(user.id)
        .bind(refresh_hash)
        .bind(Utc::now() + Duration::days(REFRESH_TOKEN_TTL_DAYS))
        .execute(&mut *tx)
        .await
        .map_err(ApiError::from_db)?;
    tx.commit().await.map_err(ApiError::from_db)?;

    let athlete_id = if user.role == Role::Athlete {
        sqlx::query_as::<_, (Uuid,)>("SELECT id FROM athletes WHERE user_id = $1")
            .bind(user.id)
            .fetch_optional(&state.pool)
            .await
            .map_err(ApiError::from_db)?
            .map(|(id,)| id)
    } else {
        None
    };
    let access = issue_access_token(user.id, user.role, athlete_id, &state.config.jwt_secret)?;

    Ok(Json(TokenResponse {
        access_token: access,
        refresh_token,
        token_type: "Bearer",
        expires_in: ACCESS_TOKEN_TTL_MIN * 60,
        must_change_password: user.must_change_password,
        role: user.role,
        user_id: user.id,
    }))
}

/// POST /api/v1/auth/change-password — wymuszane przy pierwszym logowaniu
/// zawodnika (must_change_password). Unieważnia wszystkie refresh tokeny.
pub async fn change_password(
    user: AuthUser,
    State(state): State<AppState>,
    Json(body): Json<ChangePasswordRequest>,
) -> ApiResult<Json<serde_json::Value>> {
    validate_input(&body)?;
    let row = sqlx::query_as::<_, (String,)>("SELECT password_hash FROM users WHERE id = $1")
        .bind(user.user_id)
        .fetch_optional(&state.pool)
        .await
        .map_err(ApiError::from_db)?
        .ok_or(ApiError::Unauthorized)?;
    if !verify_password(&body.current_password, &row.0) {
        return Err(ApiError::Unauthorized);
    }
    let new_hash = hash_password(&body.new_password)?;
    let mut tx = state.pool.begin().await.map_err(ApiError::from_db)?;
    sqlx::query("UPDATE users SET password_hash = $1, must_change_password = false WHERE id = $2")
        .bind(new_hash)
        .bind(user.user_id)
        .execute(&mut *tx)
        .await
        .map_err(ApiError::from_db)?;
    sqlx::query(
        "UPDATE refresh_tokens SET revoked_at = now() WHERE user_id = $1 AND revoked_at IS NULL",
    )
    .bind(user.user_id)
    .execute(&mut *tx)
    .await
    .map_err(ApiError::from_db)?;
    tx.commit().await.map_err(ApiError::from_db)?;
    audit_log(
        &state.pool,
        Some(user.user_id),
        "password_changed",
        "user",
        Some(user.user_id),
        serde_json::json!({}),
    )
    .await;
    Ok(ok_json())
}

/// POST /api/v1/coach/athletes — trener zakłada konto zawodnika.
/// Zawodnik dostaje login/hasło i musi je zmienić przy pierwszym logowaniu.
pub async fn create_athlete(
    user: AuthUser,
    State(state): State<AppState>,
    Json(body): Json<CreateAthleteRequest>,
) -> ApiResult<(StatusCode, Json<AthleteResponse>)> {
    user.require_role(Role::Coach)?;
    validate_input(&body)?;

    let password_hash = hash_password(&body.password)?;
    let mut tx = state.pool.begin().await.map_err(ApiError::from_db)?;
    let user_id = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO users (email, password_hash, role, name, must_change_password) \
         VALUES ($1, $2, 'athlete', $3, true) RETURNING id",
    )
    .bind(body.email.trim().to_lowercase())
    .bind(password_hash)
    .bind(&body.name)
    .fetch_one(&mut *tx)
    .await
    .map_err(ApiError::from_db)?;
    let athlete_id = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO athletes (user_id, coach_id, birth_date, bodyweight_kg, club) \
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(user_id)
    .bind(user.user_id)
    .bind(body.birth_date)
    .bind(body.bodyweight_kg)
    .bind(body.club.as_deref())
    .fetch_one(&mut *tx)
    .await
    .map_err(ApiError::from_db)?;
    tx.commit().await.map_err(ApiError::from_db)?;

    audit_log(
        &state.pool,
        Some(user.user_id),
        "athlete_created",
        "athlete",
        Some(athlete_id),
        serde_json::json!({"email": body.email}),
    )
    .await;

    Ok((
        StatusCode::CREATED,
        Json(AthleteResponse {
            athlete_id,
            user_id,
            email: body.email,
            name: body.name,
            birth_date: body.birth_date,
            bodyweight_kg: body.bodyweight_kg,
            club: body.club,
            must_change_password: true,
        }),
    ))
}

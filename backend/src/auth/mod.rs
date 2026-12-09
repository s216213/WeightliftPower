//! Auth: JWT (access 15 min + refresh 30 dni), Argon2id, RBAC.
//!
//! Założenie (API.md mówi skrótowo `athlete_id == token.sub`): w tokenie
//! `sub` to **id użytkownika** (`users.id`), a dla zawodnika dodatkowo
//! claim `athlete_id` (`athletes.id`). Endpointy `athlete/*` porównują
//! `athlete_id` z claimu, nie `sub` — inaczej trener i zawodnik mieliby
//! ten sam identyfikator, co jest nieprawdą w modelu z ARCHITEKTURA.md pkt 3.
use crate::{AppState, error::ApiError, models::Role};
use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use axum::{
    extract::FromRequestParts,
    http::{header, request::Parts},
};
use chrono::{Duration, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const ACCESS_TOKEN_TTL_MIN: i64 = 15;
pub const REFRESH_TOKEN_TTL_DAYS: i64 = 30;

/// Claims JWT. Rola w tokenie — RBAC sprawdza ją na każdym endpoincie.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    /// users.id
    pub sub: String,
    pub role: Role,
    /// athletes.id — tylko dla roli athlete
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub athlete_id: Option<String>,
    pub exp: usize,
    pub iat: usize,
}

/// Użytkownik wyciągnięty z Bearer JWT — ekstraktor dla handlerów.
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub role: Role,
    /// athletes.id — tylko dla zawodnika
    pub athlete_id: Option<Uuid>,
}

impl AuthUser {
    /// Zawodnik: zwraca swoje athletes.id albo 403 (token bez athlete_id).
    pub fn require_athlete_id(&self) -> Result<Uuid, ApiError> {
        self.athlete_id.ok_or(ApiError::Forbidden)
    }

    /// Wymusza rolę; inna rola -> 403.
    pub fn require_role(&self, role: Role) -> Result<(), ApiError> {
        if self.role == role {
            Ok(())
        } else {
            Err(ApiError::Forbidden)
        }
    }
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let auth = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or(ApiError::Unauthorized)?;
        let token = auth.strip_prefix("Bearer ").ok_or(ApiError::Unauthorized)?;
        let claims = decode_claims(token, &state.config.jwt_secret)?;
        let user_id = Uuid::parse_str(&claims.sub).map_err(|_| ApiError::Unauthorized)?;
        let athlete_id = match claims.athlete_id {
            Some(ref s) => Some(Uuid::parse_str(s).map_err(|_| ApiError::Unauthorized)?),
            None => None,
        };
        Ok(Self {
            user_id,
            role: claims.role,
            athlete_id,
        })
    }
}

/// Dekoduje i weryfikuje JWT (podpis + exp). Błąd -> 401, bez szczegółów.
pub fn decode_claims(token: &str, secret: &str) -> Result<Claims, ApiError> {
    let key = DecodingKey::from_secret(secret.as_bytes());
    decode::<Claims>(token, &key, &Validation::default())
        .map(|data| data.claims)
        .map_err(|_| ApiError::Unauthorized)
}

/// Wystawia access token (15 min) dla użytkownika.
pub fn issue_access_token(
    user_id: Uuid,
    role: Role,
    athlete_id: Option<Uuid>,
    secret: &str,
) -> Result<String, ApiError> {
    let now = Utc::now();
    let claims = Claims {
        sub: user_id.to_string(),
        role,
        athlete_id: athlete_id.map(|id| id.to_string()),
        exp: (now + Duration::minutes(ACCESS_TOKEN_TTL_MIN)).timestamp() as usize,
        iat: now.timestamp() as usize,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| ApiError::Internal(anyhow::anyhow!("nie udało się wystawić JWT: {e}")))
}

/// Generuje refresh token (losowy, 256 bitów entropii) i zwraca
/// (token jawny dla klienta, hash SHA-256 do zapisania w DB).
pub fn new_refresh_token() -> (String, String) {
    use sha2::{Digest, Sha256};
    // Dwa UUID v4 = 244 bity entropii; jawny token nigdy nie trafia do DB.
    let token = format!(
        "{}{}",
        Uuid::new_v4().as_simple(),
        Uuid::new_v4().as_simple()
    );
    let hash = format!("{:x}", Sha256::digest(token.as_bytes()));
    (token, hash)
}

/// Hashuje refresh token tak samo jak przy zapisie — do porównania w DB.
pub fn hash_refresh_token(token: &str) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(token.as_bytes()))
}

/// Hash Argon2id hasła. Salt losowy per hasło.
pub fn hash_password(password: &str) -> Result<String, ApiError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| ApiError::Internal(anyhow::anyhow!("hashowanie hasła: {e}")))
}

/// Weryfikuje hasło względem hasha Argon2id (stały czas, bez wycieku powodu).
pub fn verify_password(password: &str, hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

/// Prosty rate-limit w pamięci: maks. 5 prób logowania / minutę / IP.
/// Zwraca Err(RateLimited) przy przekroczeniu. Bez Redisa — stan lokalny.
pub async fn check_login_rate_limit(
    state: &AppState,
    ip: std::net::IpAddr,
) -> Result<(), ApiError> {
    const MAX_PER_MINUTE: usize = 5;
    let mut map = state.login_attempts.lock().await;
    let now = std::time::Instant::now();
    let window_start = now - std::time::Duration::from_secs(60);
    let attempts = map.entry(ip).or_default();
    attempts.retain(|t| *t > window_start);
    if attempts.len() >= MAX_PER_MINUTE {
        return Err(ApiError::RateLimited);
    }
    attempts.push(now);
    Ok(())
}

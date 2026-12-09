//! Konfiguracja z env (DATABASE_URL, REDIS_URL, JWT_SECRET, PLAN_NEXT_DAY_FROM...).
//! Żadnych haseł ani tokenów w logach — wartości sekretów nigdy nie są wypisywane.
use std::env;

/// Konfiguracja aplikacji, wczytywana raz przy starcie.
#[derive(Debug, Clone)]
pub struct Config {
    /// Adres bazy Postgres (wymagany).
    pub database_url: String,
    /// Adres Redisa; brak = praca bez Redisa (degradacja, nie crash).
    pub redis_url: Option<String>,
    /// Sekret podpisywania JWT (access + refresh).
    pub jwt_secret: String,
    /// Godzina, od której zawodnik widzi plan na jutro (Europe/Warsaw), np. "18:00".
    pub next_day_from_hour: u32,
    /// Dozwolone originy CORS (lista po przecinku).
    pub allowed_origins: Vec<String>,
    /// Port HTTP.
    pub port: u16,
    /// Maks. połączeń w poolu Postgres.
    pub pool_max: u32,
    /// Opcjonalny seed pierwszego trenera (gdy brak użytkowników z tym e-mailem).
    pub seed_coach_email: Option<String>,
    pub seed_coach_password: Option<String>,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let database_url = env::var("DATABASE_URL").map_err(|_| {
            anyhow::anyhow!(
                "brak DATABASE_URL w env — ustaw np. postgres://dwuboj:dwuboj@localhost:5432/dwuboj"
            )
        })?;

        let jwt_secret = match env::var("JWT_SECRET") {
            Ok(s) if !s.trim().is_empty() => s,
            _ => {
                // MVP/dev: jawne ostrzeżenie zamiast cichego sekretu.
                tracing::warn!(
                    "JWT_SECRET nieustawiony — używam sekretu deweloperskiego, NIE używaj tego w produkcji!"
                );
                "dev-secret-change-me-in-production".to_string()
            }
        };

        let next_day_from_hour = parse_hour(env::var("PLAN_NEXT_DAY_FROM").ok());
        let allowed_origins = env::var("ALLOWED_ORIGINS")
            .unwrap_or_else(|_| "http://localhost:3000,http://localhost:8080".to_string())
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let port = env::var("PORT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(8080);
        let pool_max = env::var("DB_POOL_MAX")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(15);

        Ok(Self {
            database_url,
            redis_url: env::var("REDIS_URL").ok().filter(|s| !s.trim().is_empty()),
            jwt_secret,
            next_day_from_hour,
            allowed_origins,
            port,
            pool_max,
            seed_coach_email: env::var("SEED_COACH_EMAIL").ok().filter(|s| !s.is_empty()),
            seed_coach_password: env::var("SEED_COACH_PASSWORD")
                .ok()
                .filter(|s| !s.is_empty()),
        })
    }
}

/// Parsuje "18:00" / "18" na godzinę 0..=23; przy błędzie wraca do 18:00.
fn parse_hour(raw: Option<String>) -> u32 {
    let Some(raw) = raw else {
        return 18;
    };
    let hour_part = raw.split(':').next().unwrap_or("");
    match hour_part.trim().parse::<u32>() {
        Ok(h) if h <= 23 => h,
        _ => {
            tracing::warn!("Nieprawidłowe PLAN_NEXT_DAY_FROM={raw:?} — używam 18:00");
            18
        }
    }
}

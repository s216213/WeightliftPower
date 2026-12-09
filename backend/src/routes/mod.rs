//! Routy API v1 — dokładnie jak w docs/API.md.
//! RBAC: `athlete/*` sprawdza athlete_id z tokenu, `coach/*` sprawdza,
//! czy zawodnik należy do tego trenera.
pub mod athlete;
pub mod auth;
pub mod coach;

use crate::{AppState, error::ApiError, models::*};
use axum::{
    Json, Router,
    routing::{get, post},
};
use chrono::{DateTime, Utc};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;
use validator::Validate;

/// Składanie routera /api/v1.
pub fn api_router() -> Router<AppState> {
    Router::new()
        .route("/auth/login", post(auth::login))
        .route("/auth/refresh", post(auth::refresh))
        .route("/auth/change-password", post(auth::change_password))
        .route("/athlete/today-plan", get(athlete::today_plan))
        .route("/athlete/next-plan", get(athlete::next_plan))
        .route("/athlete/logs", post(athlete::create_log))
        .route("/athlete/records", get(athlete::records))
        .route("/athlete/attendance/me", get(athlete::attendance_me))
        .route(
            "/coach/athletes",
            post(auth::create_athlete).get(coach::list_athletes),
        )
        .route("/coach/exercises", get(coach::list_exercises))
        .route(
            "/coach/plans",
            post(coach::create_plan).get(coach::list_plans),
        )
        .route(
            "/coach/plans/:id",
            get(coach::get_plan).put(coach::update_plan),
        )
        .route(
            "/coach/attendance",
            post(coach::mark_attendance).get(coach::list_attendance),
        )
        .route(
            "/coach/records",
            post(coach::create_record).get(coach::list_records),
        )
}

/// Walidacja DTO (`validator`) -> 400 z czytelnym komunikatem.
pub(crate) fn validate_input<T: Validate>(input: &T) -> Result<(), ApiError> {
    input
        .validate()
        .map_err(|e| ApiError::validation(e.to_string()))
}

/// Aktualny czas w Europe/Warsaw (reguła widoczności liczy się w tym czasie).
pub(crate) fn warsaw_now() -> DateTime<chrono_tz::Tz> {
    Utc::now().with_timezone(&chrono_tz::Europe::Warsaw)
}

/// Pobiera plan wraz z ćwiczeniami (albo None, gdy brak).
pub(crate) async fn fetch_plan_with_items(
    pool: &PgPool,
    plan_id: Uuid,
) -> Result<Option<PlanResponse>, ApiError> {
    let plan = sqlx::query_as::<_, TrainingPlanRow>(
        "SELECT id, coach_id, athlete_id, date, title, notes, status \
         FROM training_plans WHERE id = $1",
    )
    .bind(plan_id)
    .fetch_optional(pool)
    .await
    .map_err(ApiError::from_db)?;
    let Some(plan) = plan else {
        return Ok(None);
    };
    let items = fetch_plan_items(pool, plan_id).await?;
    Ok(Some(PlanResponse {
        id: plan.id,
        athlete_id: plan.athlete_id,
        date: plan.date,
        title: plan.title,
        notes: plan.notes,
        status: plan.status,
        items,
    }))
}

pub(crate) async fn fetch_plan_items(
    pool: &PgPool,
    plan_id: Uuid,
) -> Result<Vec<PlanItemResponse>, ApiError> {
    let rows = sqlx::query_as::<_, PlanItemRow>(
        "SELECT pi.id, pi.plan_id, pi.exercise_id, pi.\"order\", pi.sets, pi.reps, \
                pi.load_kg, pi.load_pct_1rm, pi.rest_s, pi.notes, \
                e.name AS exercise_name, e.category AS exercise_category \
         FROM plan_items pi JOIN exercises e ON e.id = pi.exercise_id \
         WHERE pi.plan_id = $1 ORDER BY pi.\"order\"",
    )
    .bind(plan_id)
    .fetch_all(pool)
    .await
    .map_err(ApiError::from_db)?;
    Ok(rows
        .into_iter()
        .map(|r| PlanItemResponse {
            id: r.id,
            exercise_id: r.exercise_id,
            exercise_name: r.exercise_name,
            exercise_category: r.exercise_category,
            sets: r.sets,
            reps: r.reps,
            load_kg: r.load_kg,
            load_pct_1rm: r.load_pct_1rm,
            rest_s: r.rest_s,
            notes: r.notes,
        })
        .collect())
}

/// Sprawdza, czy zawodnik należy do trenera; zwraca user_id zawodnika
/// (potrzebny do powiadomień / WS). Inaczej 404 — nie zdradzamy,
/// czy taki zawodnik w ogóle istnieje u innego trenera.
pub(crate) async fn coach_athlete_user_id(
    pool: &PgPool,
    coach_id: Uuid,
    athlete_id: Uuid,
) -> Result<Uuid, ApiError> {
    let row = sqlx::query_as::<_, (Uuid,)>(
        "SELECT user_id FROM athletes WHERE id = $1 AND coach_id = $2",
    )
    .bind(athlete_id)
    .bind(coach_id)
    .fetch_optional(pool)
    .await
    .map_err(ApiError::from_db)?;
    row.map(|(user_id,)| user_id)
        .ok_or_else(|| ApiError::not_found("zawodnik"))
}

/// Odpowiedź {"ok": true} dla akcji bez ciała.
pub(crate) fn ok_json() -> Json<serde_json::Value> {
    Json(json!({"ok": true}))
}

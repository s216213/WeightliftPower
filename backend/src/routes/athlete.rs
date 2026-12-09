//! Endpointy zawodnika (rola athlete, tylko własne dane).
//! Plan: reguła widoczności z services/plan_visibility — dziś zawsze,
//! jutro tylko od 18:00 (env PLAN_NEXT_DAY_FROM); brak planu = {has_plan:false}.
use super::{fetch_plan_with_items, validate_input, warsaw_now};
use crate::{
    AppState,
    auth::AuthUser,
    error::{ApiError, ApiResult},
    models::*,
    services::{WsEvent, plan_visibility::can_view_plan_at, publish_event, store_notification},
};
use axum::{Json, extract::State, http::StatusCode};
use serde_json::json;
use sqlx::types::Json as SqlxJson;

/// GET /api/v1/athlete/today-plan — plan na dziś albo {has_plan:false}.
pub async fn today_plan(
    user: AuthUser,
    State(state): State<AppState>,
) -> ApiResult<Json<AthletePlanResponse>> {
    user.require_role(Role::Athlete)?;
    let athlete_id = user.require_athlete_id()?;
    let today = warsaw_now().date_naive();
    Ok(Json(plan_for_date(&state, athlete_id, today).await?))
}

/// GET /api/v1/athlete/next-plan — plan na jutro, tylko od 18:00.
/// Przed 18:00 zwraca {has_plan:false} — nigdy 403 dla tego endpointu.
pub async fn next_plan(
    user: AuthUser,
    State(state): State<AppState>,
) -> ApiResult<Json<AthletePlanResponse>> {
    user.require_role(Role::Athlete)?;
    let athlete_id = user.require_athlete_id()?;
    let now = warsaw_now();
    let tomorrow = now.date_naive().succ_opt().unwrap_or(now.date_naive());
    if !can_view_plan_at(
        tomorrow,
        now.fixed_offset(),
        state.config.next_day_from_hour,
    ) {
        return Ok(Json(AthletePlanResponse {
            has_plan: false,
            plan: None,
        }));
    }
    Ok(Json(plan_for_date(&state, athlete_id, tomorrow).await?))
}

async fn plan_for_date(
    state: &AppState,
    athlete_id: uuid::Uuid,
    date: chrono::NaiveDate,
) -> ApiResult<AthletePlanResponse> {
    // Tylko opublikowane plany — szkic (draft) jest niewidoczny dla zawodnika.
    let plan_id = sqlx::query_as::<_, (uuid::Uuid,)>(
        "SELECT id FROM training_plans \
         WHERE athlete_id = $1 AND date = $2 AND status = 'published'",
    )
    .bind(athlete_id)
    .bind(date)
    .fetch_optional(&state.pool)
    .await
    .map_err(ApiError::from_db)?;
    let Some((plan_id,)) = plan_id else {
        return Ok(AthletePlanResponse {
            has_plan: false,
            plan: None,
        });
    };
    let plan = fetch_plan_with_items(&state.pool, plan_id).await?;
    Ok(AthletePlanResponse {
        has_plan: plan.is_some(),
        plan,
    })
}

/// POST /api/v1/athlete/logs — zapis wykonanych serii (kg, powt., RPE).
/// Wykrywa nowe rekordy życiowe z logu (auto-PR, bez weryfikacji trenera).
pub async fn create_log(
    user: AuthUser,
    State(state): State<AppState>,
    Json(body): Json<CreateLogRequest>,
) -> ApiResult<(StatusCode, Json<LogResponse>)> {
    user.require_role(Role::Athlete)?;
    let athlete_id = user.require_athlete_id()?;
    validate_input(&body)?;

    // Pozycja planu musi należeć do planu tego zawodnika.
    let item = sqlx::query_as::<_, (uuid::Uuid, uuid::Uuid, String)>(
        "SELECT pi.exercise_id, p.athlete_id, e.name \
         FROM plan_items pi \
         JOIN training_plans p ON p.id = pi.plan_id \
         JOIN exercises e ON e.id = pi.exercise_id \
         WHERE pi.id = $1",
    )
    .bind(body.plan_item_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(ApiError::from_db)?
    .ok_or_else(|| ApiError::not_found("pozycja planu"))?;
    let (exercise_id, owner_athlete_id, exercise_name) = item;
    if owner_athlete_id != athlete_id {
        return Err(ApiError::Forbidden);
    }

    let sets_json = SqlxJson(body.sets_done.clone());
    let log_id = sqlx::query_scalar::<_, uuid::Uuid>(
        "INSERT INTO workout_logs (athlete_id, plan_item_id, date, sets_done) \
         VALUES ($1, $2, $3, $4) \
         ON CONFLICT (athlete_id, plan_item_id, date) \
         DO UPDATE SET sets_done = EXCLUDED.sets_done RETURNING id",
    )
    .bind(athlete_id)
    .bind(body.plan_item_id)
    .bind(body.date)
    .bind(sets_json)
    .fetch_one(&state.pool)
    .await
    .map_err(ApiError::from_db)?;

    // Auto-PR: najcięższa wykonana seria vs dotychczasowy rekord.
    let mut new_prs = Vec::new();
    let max_load = body
        .sets_done
        .iter()
        .filter(|s| s.done)
        .filter_map(|s| s.load_kg)
        .fold(f64::NEG_INFINITY, f64::max);
    if max_load.is_finite() && max_load > 0.0 {
        let current: Option<f64> = sqlx::query_scalar(
            "SELECT MAX(load_kg) FROM personal_records WHERE athlete_id = $1 AND exercise_id = $2",
        )
        .bind(athlete_id)
        .bind(exercise_id)
        .fetch_one(&state.pool)
        .await
        .map_err(ApiError::from_db)?;
        if current.is_none_or(|c| max_load > c) {
            let pr = sqlx::query_as::<_, PersonalRecordRow>(
                "INSERT INTO personal_records (athlete_id, exercise_id, load_kg, date, source, verified_by_coach) \
                 VALUES ($1, $2, $3, $4, 'log', false) RETURNING id, athlete_id, exercise_id, load_kg, date, source, verified_by_coach, NULL AS exercise_name",
            )
            .bind(athlete_id)
            .bind(exercise_id)
            .bind(max_load)
            .bind(body.date)
            .fetch_one(&state.pool)
            .await
            .map_err(ApiError::from_db)?;
            let mut pr = pr;
            pr.exercise_name = Some(exercise_name.clone());
            publish_event(
                &state,
                WsEvent::new(
                    "pr_new",
                    Some(user.user_id),
                    json!({"exercise": exercise_name, "load_kg": max_load, "date": body.date}),
                ),
            );
            store_notification(
                &state.pool,
                user.user_id,
                "pr_new",
                "Nowy rekord życiowy!",
                &format!("{exercise_name}: {max_load} kg"),
                json!({"exercise_id": exercise_id, "load_kg": max_load}),
            )
            .await;
            new_prs.push(pr);
        }
    }

    Ok((
        StatusCode::CREATED,
        Json(LogResponse {
            id: log_id,
            plan_item_id: body.plan_item_id,
            date: body.date,
            sets_done: body.sets_done,
            new_prs,
        }),
    ))
}

/// GET /api/v1/athlete/records — rekordy życiowe zawodnika.
pub async fn records(
    user: AuthUser,
    State(state): State<AppState>,
) -> ApiResult<Json<Vec<PersonalRecordRow>>> {
    user.require_role(Role::Athlete)?;
    let athlete_id = user.require_athlete_id()?;
    let rows = sqlx::query_as::<_, PersonalRecordRow>(
        "SELECT pr.id, pr.athlete_id, pr.exercise_id, pr.load_kg, pr.date, pr.source, \
                pr.verified_by_coach, e.name AS exercise_name \
         FROM personal_records pr JOIN exercises e ON e.id = pr.exercise_id \
         WHERE pr.athlete_id = $1 ORDER BY pr.date DESC, pr.load_kg DESC LIMIT 100",
    )
    .bind(athlete_id)
    .fetch_all(&state.pool)
    .await
    .map_err(ApiError::from_db)?;
    Ok(Json(rows))
}

/// GET /api/v1/athlete/attendance/me — moja obecność.
pub async fn attendance_me(
    user: AuthUser,
    State(state): State<AppState>,
) -> ApiResult<Json<Vec<AttendanceRow>>> {
    user.require_role(Role::Athlete)?;
    let athlete_id = user.require_athlete_id()?;
    let rows = sqlx::query_as::<_, AttendanceRow>(
        "SELECT id, athlete_id, plan_id, date, status, marked_by, marked_at \
         FROM attendance WHERE athlete_id = $1 ORDER BY date DESC LIMIT 100",
    )
    .bind(athlete_id)
    .fetch_all(&state.pool)
    .await
    .map_err(ApiError::from_db)?;
    Ok(Json(rows))
}

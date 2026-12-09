//! Endpointy trenera (rola coach, tylko własni zawodnicy).
use super::{coach_athlete_user_id, fetch_plan_with_items, validate_input, warsaw_now};
use crate::{
    AppState,
    auth::AuthUser,
    error::{ApiError, ApiResult},
    models::*,
    services::{WsEvent, audit_log, publish_event, store_notification},
};
use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

/// GET /api/v1/coach/exercises — lista ćwiczeń z bazy (seed migracji 0003).
/// Opcjonalny filtr ?category=snatch|... Zwraca UUID potrzebne w planach
/// i rekordach — frontend nie musi już zgadywać UUID z mapy.
pub async fn list_exercises(
    user: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<ExerciseQuery>,
) -> ApiResult<Json<Vec<ExerciseResponse>>> {
    user.require_role(Role::Coach)?;
    let rows = sqlx::query_as::<_, ExerciseResponse>(
        "SELECT id, name, category, video_url FROM exercises \
         WHERE ($1::exercise_category IS NULL OR category = $1) \
         ORDER BY category, name",
    )
    .bind(query.category)
    .fetch_all(&state.pool)
    .await
    .map_err(ApiError::from_db)?;
    Ok(Json(rows))
}

#[derive(Debug, Deserialize)]
pub struct ExerciseQuery {
    pub category: Option<ExerciseCategory>,
}

/// GET /api/v1/coach/athletes — lista zawodników trenera.
pub async fn list_athletes(
    user: AuthUser,
    State(state): State<AppState>,
) -> ApiResult<Json<Vec<AthleteResponse>>> {
    user.require_role(Role::Coach)?;
    let rows = sqlx::query_as::<_, (Uuid, Uuid, String, String, Option<chrono::NaiveDate>, Option<f64>, Option<String>, bool)>(
        "SELECT a.id, a.user_id, u.email, u.name, a.birth_date, a.bodyweight_kg, a.club, u.must_change_password \
         FROM athletes a JOIN users u ON u.id = a.user_id \
         WHERE a.coach_id = $1 ORDER BY u.name",
    )
    .bind(user.user_id)
    .fetch_all(&state.pool)
    .await
    .map_err(ApiError::from_db)?;
    Ok(Json(
        rows.into_iter()
            .map(
                |(
                    athlete_id,
                    user_id,
                    email,
                    name,
                    birth_date,
                    bodyweight_kg,
                    club,
                    must_change_password,
                )| {
                    AthleteResponse {
                        athlete_id,
                        user_id,
                        email,
                        name,
                        birth_date,
                        bodyweight_kg,
                        club,
                        must_change_password,
                    }
                },
            )
            .collect(),
    ))
}

/// POST /api/v1/coach/plans — utwórz plan (edytor trenera).
/// Publikacja (status=published) = zawodnik widzi wg reguły widoczności + WS.
pub async fn create_plan(
    user: AuthUser,
    State(state): State<AppState>,
    Json(body): Json<CreatePlanRequest>,
) -> ApiResult<(StatusCode, Json<PlanResponse>)> {
    user.require_role(Role::Coach)?;
    validate_input(&body)?;
    let athlete_user_id = coach_athlete_user_id(&state.pool, user.user_id, body.athlete_id).await?;
    let status = body.status.unwrap_or(PlanStatus::Draft);

    let mut tx = state.pool.begin().await.map_err(ApiError::from_db)?;
    let plan_id = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO training_plans (coach_id, athlete_id, date, title, notes, status) \
         VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
    )
    .bind(user.user_id)
    .bind(body.athlete_id)
    .bind(body.date)
    .bind(&body.title)
    .bind(body.notes.as_deref())
    .bind(status)
    .fetch_one(&mut *tx)
    .await
    .map_err(ApiError::from_db)?;
    // Pozycje wstawiamy w tej samej transakcji.
    for (i, item) in body.items.iter().enumerate() {
        sqlx::query(
            "INSERT INTO plan_items (plan_id, exercise_id, \"order\", sets, reps, load_kg, load_pct_1rm, rest_s, notes) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(plan_id)
        .bind(item.exercise_id)
        .bind(i as i32)
        .bind(item.sets)
        .bind(item.reps)
        .bind(item.load_kg)
        .bind(item.load_pct_1rm)
        .bind(item.rest_s)
        .bind(item.notes.as_deref())
        .execute(&mut *tx)
        .await
        .map_err(ApiError::from_db)?;
    }
    tx.commit().await.map_err(ApiError::from_db)?;

    audit_log(
        &state.pool,
        Some(user.user_id),
        "plan_created",
        "training_plan",
        Some(plan_id),
        json!({"athlete_id": body.athlete_id, "date": body.date, "status": status}),
    )
    .await;
    if status == PlanStatus::Published {
        notify_plan(
            &state,
            athlete_user_id,
            "plan_published",
            plan_id,
            body.date,
            &body.title,
        )
        .await;
    }

    let plan = fetch_plan_with_items(&state.pool, plan_id)
        .await?
        .ok_or_else(|| ApiError::Internal(anyhow::anyhow!("plan zniknął po utworzeniu")))?;
    Ok((StatusCode::CREATED, Json(plan)))
}

/// PUT /api/v1/coach/plans/:id — edytuj plan (tytuł, status, lista ćwiczeń).
pub async fn update_plan(
    user: AuthUser,
    State(state): State<AppState>,
    Path(plan_id): Path<Uuid>,
    Json(body): Json<UpdatePlanRequest>,
) -> ApiResult<Json<PlanResponse>> {
    user.require_role(Role::Coach)?;
    validate_input(&body)?;

    // Plan musi należeć do trenera (przez athletes.coach_id).
    let owner = sqlx::query_as::<_, (Uuid, Uuid, PlanStatus)>(
        "SELECT p.athlete_id, a.user_id, p.status FROM training_plans p \
         JOIN athletes a ON a.id = p.athlete_id \
         WHERE p.id = $1 AND p.coach_id = $2",
    )
    .bind(plan_id)
    .bind(user.user_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(ApiError::from_db)?
    .ok_or_else(|| ApiError::not_found("plan"))?;
    let (athlete_id, athlete_user_id, old_status) = owner;

    let mut tx = state.pool.begin().await.map_err(ApiError::from_db)?;
    sqlx::query(
        "UPDATE training_plans SET title = COALESCE($1, title), notes = COALESCE($2, notes), \
         status = COALESCE($3, status) WHERE id = $4",
    )
    .bind(body.title.as_deref())
    .bind(body.notes.as_deref())
    .bind(body.status)
    .bind(plan_id)
    .execute(&mut *tx)
    .await
    .map_err(ApiError::from_db)?;
    if let Some(items) = &body.items {
        sqlx::query("DELETE FROM plan_items WHERE plan_id = $1")
            .bind(plan_id)
            .execute(&mut *tx)
            .await
            .map_err(ApiError::from_db)?;
        for (i, item) in items.iter().enumerate() {
            sqlx::query(
                "INSERT INTO plan_items (plan_id, exercise_id, \"order\", sets, reps, load_kg, load_pct_1rm, rest_s, notes) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
            )
            .bind(plan_id)
            .bind(item.exercise_id)
            .bind(i as i32)
            .bind(item.sets)
            .bind(item.reps)
            .bind(item.load_kg)
            .bind(item.load_pct_1rm)
            .bind(item.rest_s)
            .bind(item.notes.as_deref())
            .execute(&mut *tx)
            .await
            .map_err(ApiError::from_db)?;
        }
    }
    tx.commit().await.map_err(ApiError::from_db)?;

    let new_status = body.status.unwrap_or(old_status);
    audit_log(
        &state.pool,
        Some(user.user_id),
        "plan_updated",
        "training_plan",
        Some(plan_id),
        json!({"athlete_id": athlete_id, "status": new_status}),
    )
    .await;
    if new_status == PlanStatus::Published {
        let plan_row = sqlx::query_as::<_, (chrono::NaiveDate, String)>(
            "SELECT date, title FROM training_plans WHERE id = $1",
        )
        .bind(plan_id)
        .fetch_one(&state.pool)
        .await
        .map_err(ApiError::from_db)?;
        notify_plan(
            &state,
            athlete_user_id,
            "plan_updated",
            plan_id,
            plan_row.0,
            &plan_row.1,
        )
        .await;
    }

    let plan = fetch_plan_with_items(&state.pool, plan_id)
        .await?
        .ok_or_else(|| ApiError::not_found("plan"))?;
    Ok(Json(plan))
}

/// GET /api/v1/coach/plans/:id — jeden plan trenera z pozycjami.
/// Plan innego trenera zwraca 404 (nie zdradzamy cudzych planów).
pub async fn get_plan(
    user: AuthUser,
    State(state): State<AppState>,
    Path(plan_id): Path<Uuid>,
) -> ApiResult<Json<PlanResponse>> {
    user.require_role(Role::Coach)?;
    let owned = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM training_plans WHERE id = $1 AND coach_id = $2)",
    )
    .bind(plan_id)
    .bind(user.user_id)
    .fetch_one(&state.pool)
    .await
    .map_err(ApiError::from_db)?;
    if !owned {
        return Err(ApiError::not_found("plan"));
    }
    let plan = fetch_plan_with_items(&state.pool, plan_id)
        .await?
        .ok_or_else(|| ApiError::not_found("plan"))?;
    Ok(Json(plan))
}

#[derive(Debug, Deserialize)]
pub struct PlanQuery {
    pub athlete_id: Option<Uuid>,
    pub date: Option<chrono::NaiveDate>,
}

/// GET /api/v1/coach/plans?athlete_id&date — plany trenera bez limitu widoczności.
pub async fn list_plans(
    user: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<PlanQuery>,
) -> ApiResult<Json<Vec<PlanResponse>>> {
    user.require_role(Role::Coach)?;
    let rows = sqlx::query_as::<_, TrainingPlanRow>(
        "SELECT p.id, p.coach_id, p.athlete_id, p.date, p.title, p.notes, p.status \
         FROM training_plans p JOIN athletes a ON a.id = p.athlete_id \
         WHERE p.coach_id = $1 \
           AND ($2::uuid IS NULL OR p.athlete_id = $2) \
           AND ($3::date IS NULL OR p.date = $3) \
         ORDER BY p.date DESC LIMIT 200",
    )
    .bind(user.user_id)
    .bind(query.athlete_id)
    .bind(query.date)
    .fetch_all(&state.pool)
    .await
    .map_err(ApiError::from_db)?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let items = super::fetch_plan_items(&state.pool, row.id).await?;
        out.push(PlanResponse {
            id: row.id,
            athlete_id: row.athlete_id,
            date: row.date,
            title: row.title,
            notes: row.notes,
            status: row.status,
            items,
        });
    }
    Ok(Json(out))
}

#[derive(Debug, Deserialize)]
pub struct RecordQuery {
    pub athlete_id: Option<Uuid>,
}

/// GET /api/v1/coach/records — rekordy zawodników trenera.
/// Opcjonalny filtr ?athlete_id= (zawodnik innego trenera -> 404).
pub async fn list_records(
    user: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<RecordQuery>,
) -> ApiResult<Json<Vec<PersonalRecordRow>>> {
    user.require_role(Role::Coach)?;
    if let Some(athlete_id) = query.athlete_id {
        coach_athlete_user_id(&state.pool, user.user_id, athlete_id).await?;
    }
    let rows = sqlx::query_as::<_, PersonalRecordRow>(
        "SELECT pr.id, pr.athlete_id, pr.exercise_id, pr.load_kg, pr.date, pr.source, \
                pr.verified_by_coach, e.name AS exercise_name \
         FROM personal_records pr \
         JOIN exercises e ON e.id = pr.exercise_id \
         JOIN athletes a ON a.id = pr.athlete_id \
         WHERE a.coach_id = $1 AND ($2::uuid IS NULL OR pr.athlete_id = $2) \
         ORDER BY pr.date DESC, pr.load_kg DESC LIMIT 200",
    )
    .bind(user.user_id)
    .bind(query.athlete_id)
    .fetch_all(&state.pool)
    .await
    .map_err(ApiError::from_db)?;
    Ok(Json(rows))
}

#[derive(Debug, Deserialize)]
pub struct AttendanceQuery {
    pub athlete_id: Option<Uuid>,
    pub date: Option<chrono::NaiveDate>,
}

/// GET /api/v1/coach/attendance — obecności zawodników trenera.
/// Filtry ?date= i ?athlete_id= (zawodnik innego trenera -> 404).
pub async fn list_attendance(
    user: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<AttendanceQuery>,
) -> ApiResult<Json<Vec<AttendanceRow>>> {
    user.require_role(Role::Coach)?;
    if let Some(athlete_id) = query.athlete_id {
        coach_athlete_user_id(&state.pool, user.user_id, athlete_id).await?;
    }
    let rows = sqlx::query_as::<_, AttendanceRow>(
        "SELECT at.id, at.athlete_id, at.plan_id, at.date, at.status, at.marked_by, at.marked_at \
         FROM attendance at JOIN athletes a ON a.id = at.athlete_id \
         WHERE a.coach_id = $1 \
           AND ($2::uuid IS NULL OR at.athlete_id = $2) \
           AND ($3::date IS NULL OR at.date = $3) \
         ORDER BY at.date DESC, at.marked_at DESC LIMIT 200",
    )
    .bind(user.user_id)
    .bind(query.athlete_id)
    .bind(query.date)
    .fetch_all(&state.pool)
    .await
    .map_err(ApiError::from_db)?;
    Ok(Json(rows))
}

/// POST /api/v1/coach/attendance — oznacz obecność (upsert na dzień zawodnika).
pub async fn mark_attendance(
    user: AuthUser,
    State(state): State<AppState>,
    Json(body): Json<MarkAttendanceRequest>,
) -> ApiResult<(StatusCode, Json<AttendanceRow>)> {
    user.require_role(Role::Coach)?;
    validate_input(&body)?;
    coach_athlete_user_id(&state.pool, user.user_id, body.athlete_id).await?;

    let row = sqlx::query_as::<_, AttendanceRow>(
        "INSERT INTO attendance (athlete_id, plan_id, date, status, marked_by) \
         VALUES ($1, $2, $3, $4, $5) \
         ON CONFLICT (athlete_id, date) DO UPDATE \
         SET status = EXCLUDED.status, plan_id = EXCLUDED.plan_id, \
             marked_by = EXCLUDED.marked_by, marked_at = now() \
         RETURNING id, athlete_id, plan_id, date, status, marked_by, marked_at",
    )
    .bind(body.athlete_id)
    .bind(body.plan_id)
    .bind(body.date)
    .bind(body.status)
    .bind(user.user_id)
    .fetch_one(&state.pool)
    .await
    .map_err(ApiError::from_db)?;

    audit_log(
        &state.pool,
        Some(user.user_id),
        "attendance_marked",
        "attendance",
        Some(row.id),
        json!({"athlete_id": body.athlete_id, "date": body.date, "status": body.status}),
    )
    .await;
    Ok((StatusCode::CREATED, Json(row)))
}

/// POST /api/v1/coach/records — dodaj / zweryfikuj PR zawodnika.
pub async fn create_record(
    user: AuthUser,
    State(state): State<AppState>,
    Json(body): Json<CreateRecordRequest>,
) -> ApiResult<(StatusCode, Json<PersonalRecordRow>)> {
    user.require_role(Role::Coach)?;
    validate_input(&body)?;
    let athlete_user_id = coach_athlete_user_id(&state.pool, user.user_id, body.athlete_id).await?;
    let exercise_name = sqlx::query_as::<_, (String,)>("SELECT name FROM exercises WHERE id = $1")
        .bind(body.exercise_id)
        .fetch_optional(&state.pool)
        .await
        .map_err(ApiError::from_db)?
        .ok_or_else(|| ApiError::not_found("ćwiczenie"))?
        .0;

    let date = body.date.unwrap_or_else(|| warsaw_now().date_naive());
    let mut pr = sqlx::query_as::<_, PersonalRecordRow>(
        "INSERT INTO personal_records (athlete_id, exercise_id, load_kg, date, source, verified_by_coach) \
         VALUES ($1, $2, $3, $4, 'manual', $5) \
         RETURNING id, athlete_id, exercise_id, load_kg, date, source, verified_by_coach, NULL AS exercise_name",
    )
    .bind(body.athlete_id)
    .bind(body.exercise_id)
    .bind(body.load_kg)
    .bind(date)
    .bind(body.verified)
    .fetch_one(&state.pool)
    .await
    .map_err(ApiError::from_db)?;
    pr.exercise_name = Some(exercise_name.clone());

    publish_event(
        &state,
        WsEvent::new(
            "pr_new",
            Some(athlete_user_id),
            json!({"exercise": exercise_name, "load_kg": body.load_kg, "date": date}),
        ),
    );
    store_notification(
        &state.pool,
        athlete_user_id,
        "pr_new",
        "Nowy rekord życiowy!",
        &format!("{exercise_name}: {} kg", body.load_kg),
        json!({"exercise_id": body.exercise_id, "load_kg": body.load_kg}),
    )
    .await;
    Ok((StatusCode::CREATED, Json(pr)))
}

/// Powiadomienie + WS dla zawodnika o publikacji / zmianie planu.
async fn notify_plan(
    state: &AppState,
    athlete_user_id: Uuid,
    event: &'static str,
    plan_id: Uuid,
    date: chrono::NaiveDate,
    title: &str,
) {
    publish_event(
        state,
        WsEvent::new(
            event,
            Some(athlete_user_id),
            json!({"plan_id": plan_id, "date": date, "title": title}),
        ),
    );
    let (notif_title, notif_body) = if event == "plan_published" {
        ("Nowy plan treningowy", format!("Plan na {date}: {title}"))
    } else {
        (
            "Zmiana planu treningowego",
            format!("Plan na {date}: {title}"),
        )
    };
    store_notification(
        &state.pool,
        athlete_user_id,
        event,
        &notif_title,
        &notif_body,
        json!({"plan_id": plan_id, "date": date}),
    )
    .await;
}

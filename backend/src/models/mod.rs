//! Modele: wiersze DB (sqlx::FromRow, tylko runtime `query_as` —
//! bez makr `query!` wymagających bazy przy kompilacji) oraz DTO
//! request/response z walidacją (`validator`).
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "user_role", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Coach,
    Athlete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "exercise_category", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum ExerciseCategory {
    Snatch,
    CleanJerk,
    Squat,
    Pull,
    Accessory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "plan_status", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum PlanStatus {
    Draft,
    Published,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "attendance_status", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum AttendanceStatus {
    Present,
    Absent,
    Late,
    Excused,
}

// ---------------------------------------------------------------------------
// Wiersze DB
// ---------------------------------------------------------------------------

#[derive(Debug, FromRow)]
pub struct UserRow {
    pub id: Uuid,
    #[allow(dead_code)]
    pub email: String,
    pub password_hash: String,
    pub role: Role,
    #[allow(dead_code)]
    pub name: String,
    pub must_change_password: bool,
    #[allow(dead_code)]
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
pub struct TrainingPlanRow {
    pub id: Uuid,
    #[allow(dead_code)]
    pub coach_id: Uuid,
    pub athlete_id: Uuid,
    pub date: NaiveDate,
    pub title: String,
    pub notes: Option<String>,
    pub status: PlanStatus,
}

#[derive(Debug, FromRow)]
pub struct PlanItemRow {
    pub id: Uuid,
    #[allow(dead_code)]
    pub plan_id: Uuid,
    pub exercise_id: Uuid,
    #[allow(dead_code)]
    pub order: i32,
    pub sets: Option<i32>,
    pub reps: Option<i32>,
    pub load_kg: Option<f64>,
    pub load_pct_1rm: Option<f64>,
    pub rest_s: Option<i32>,
    pub notes: Option<String>,
    // Z JOIN z exercises (SELECT ... e.name, e.category).
    pub exercise_name: Option<String>,
    pub exercise_category: Option<ExerciseCategory>,
}

#[derive(Debug, FromRow, Serialize)]
pub struct AttendanceRow {
    pub id: Uuid,
    pub athlete_id: Uuid,
    pub plan_id: Option<Uuid>,
    pub date: NaiveDate,
    pub status: AttendanceStatus,
    pub marked_by: Option<Uuid>,
    pub marked_at: DateTime<Utc>,
}

#[derive(Debug, FromRow, Serialize)]
pub struct PersonalRecordRow {
    pub id: Uuid,
    pub athlete_id: Uuid,
    pub exercise_id: Uuid,
    pub load_kg: f64,
    pub date: NaiveDate,
    pub source: String,
    pub verified_by_coach: bool,
    pub exercise_name: Option<String>,
}

#[derive(Debug, FromRow, Serialize)]
pub struct ExerciseResponse {
    pub id: Uuid,
    pub name: String,
    pub category: ExerciseCategory,
    pub video_url: Option<String>,
}

#[derive(Debug, FromRow)]
pub struct RefreshTokenRow {
    pub id: Uuid,
    pub user_id: Uuid,
    #[allow(dead_code)]
    pub expires_at: DateTime<Utc>,
    #[allow(dead_code)]
    pub revoked_at: Option<DateTime<Utc>>,
}

// ---------------------------------------------------------------------------
// DTO: logowanie ćwiczeń
// ---------------------------------------------------------------------------

/// Jedna wykonana seria: {set, reps, load_kg, rpe, done}.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetDone {
    pub set: i32,
    pub reps: Option<i32>,
    pub load_kg: Option<f64>,
    pub rpe: Option<f64>,
    #[serde(default = "default_true")]
    pub done: bool,
}

fn default_true() -> bool {
    true
}

// ---------------------------------------------------------------------------
// DTO: requesty
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(email(message = "nieprawidłowy e-mail"))]
    pub email: String,
    #[validate(length(min = 1, message = "hasło jest wymagane"))]
    pub password: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct RefreshRequest {
    #[validate(length(min = 1, message = "refresh token jest wymagany"))]
    pub refresh_token: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ChangePasswordRequest {
    #[validate(length(min = 1, message = "obecne hasło jest wymagane"))]
    pub current_password: String,
    #[validate(length(min = 8, message = "nowe hasło musi mieć min. 8 znaków"))]
    pub new_password: String,
}

/// Trener zakłada konto zawodnika (ARCHITEKTURA.md pkt 5.1).
/// Zawodnik dostaje login/hasło i musi je zmienić przy pierwszym logowaniu.
#[derive(Debug, Deserialize, Validate)]
pub struct CreateAthleteRequest {
    #[validate(email(message = "nieprawidłowy e-mail"))]
    pub email: String,
    #[validate(length(min = 8, message = "hasło musi mieć min. 8 znaków"))]
    pub password: String,
    #[validate(length(min = 1, message = "imię i nazwisko jest wymagane"))]
    pub name: String,
    pub birth_date: Option<NaiveDate>,
    #[validate(range(min = 20.0, max = 300.0, message = "masa ciała poza zakresem"))]
    pub bodyweight_kg: Option<f64>,
    pub club: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct PlanItemInput {
    pub exercise_id: Uuid,
    #[validate(range(min = 1, max = 20, message = "liczba serii 1–20"))]
    pub sets: Option<i32>,
    #[validate(range(min = 1, max = 100, message = "liczba powtórzeń 1–100"))]
    pub reps: Option<i32>,
    #[validate(range(min = 0.0, message = "obciążenie nie może być ujemne"))]
    pub load_kg: Option<f64>,
    #[validate(range(min = 0.0, max = 150.0, message = "%1RM poza zakresem"))]
    pub load_pct_1rm: Option<f64>,
    pub rest_s: Option<i32>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreatePlanRequest {
    pub athlete_id: Uuid,
    pub date: NaiveDate,
    #[validate(length(min = 1, max = 200, message = "tytuł jest wymagany"))]
    pub title: String,
    pub notes: Option<String>,
    #[serde(default)]
    pub status: Option<PlanStatus>,
    #[validate(length(min = 1, message = "plan musi mieć co najmniej jedno ćwiczenie"))]
    #[validate(nested)]
    pub items: Vec<PlanItemInput>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdatePlanRequest {
    #[validate(length(min = 1, max = 200))]
    pub title: Option<String>,
    pub notes: Option<String>,
    pub status: Option<PlanStatus>,
    /// Gdy podane — zastępuje całą listę ćwiczeń planu.
    #[validate(nested)]
    pub items: Option<Vec<PlanItemInput>>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateLogRequest {
    pub plan_item_id: Uuid,
    pub date: NaiveDate,
    #[validate(length(min = 1, message = "log musi mieć co najmniej jedną serię"))]
    pub sets_done: Vec<SetDone>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct MarkAttendanceRequest {
    pub athlete_id: Uuid,
    pub plan_id: Option<Uuid>,
    pub date: NaiveDate,
    pub status: AttendanceStatus,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateRecordRequest {
    pub athlete_id: Uuid,
    pub exercise_id: Uuid,
    #[validate(range(min = 0.0, max = 1000.0, message = "obciążenie poza zakresem"))]
    pub load_kg: f64,
    pub date: Option<NaiveDate>,
    /// Domyślnie true — rekord dodany przez trenera jest zweryfikowany.
    #[serde(default = "default_true")]
    pub verified: bool,
}

// ---------------------------------------------------------------------------
// DTO: odpowiedzi
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: &'static str,
    pub expires_in: i64,
    pub must_change_password: bool,
    pub role: Role,
    pub user_id: Uuid,
}

#[derive(Debug, Serialize)]
pub struct AthleteResponse {
    pub athlete_id: Uuid,
    pub user_id: Uuid,
    pub email: String,
    pub name: String,
    pub birth_date: Option<NaiveDate>,
    pub bodyweight_kg: Option<f64>,
    pub club: Option<String>,
    pub must_change_password: bool,
}

#[derive(Debug, Serialize)]
pub struct PlanItemResponse {
    pub id: Uuid,
    pub exercise_id: Uuid,
    pub exercise_name: Option<String>,
    pub exercise_category: Option<ExerciseCategory>,
    pub sets: Option<i32>,
    pub reps: Option<i32>,
    pub load_kg: Option<f64>,
    pub load_pct_1rm: Option<f64>,
    pub rest_s: Option<i32>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct PlanResponse {
    pub id: Uuid,
    pub athlete_id: Uuid,
    pub date: NaiveDate,
    pub title: String,
    pub notes: Option<String>,
    pub status: PlanStatus,
    pub items: Vec<PlanItemResponse>,
}

/// Odpowiedź planu dla zawodnika: brak planu to {has_plan:false} -> "Brak zajęć".
/// Nigdy 403 dla today/next-plan — reguła widoczności, nie błąd autoryzacji.
#[derive(Debug, Serialize)]
pub struct AthletePlanResponse {
    pub has_plan: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan: Option<PlanResponse>,
}

#[derive(Debug, Serialize)]
pub struct LogResponse {
    pub id: Uuid,
    pub plan_item_id: Uuid,
    pub date: NaiveDate,
    pub sets_done: Vec<SetDone>,
    /// Nowo wykryte rekordy życiowe z tego logu (jeśli były).
    pub new_prs: Vec<PersonalRecordRow>,
}

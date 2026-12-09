package com.dwuboj.app.data.model

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

// ---------------------------------------------------------------------------
// DTO — 1:1 z backendem (backend/src/models/mod.rs, docs/API.md).
// Daty to String "yyyy-MM-dd" — backend zwraca NaiveDate w tym formacie.
// ---------------------------------------------------------------------------

@Serializable
enum class Role { @SerialName("coach") COACH, @SerialName("athlete") ATHLETE }

@Serializable
enum class ExerciseCategory {
    @SerialName("snatch") SNATCH,
    @SerialName("clean_jerk") CLEAN_JERK,
    @SerialName("squat") SQUAT,
    @SerialName("pull") PULL,
    @SerialName("accessory") ACCESSORY,
}

@Serializable
enum class PlanStatus { @SerialName("draft") DRAFT, @SerialName("published") PUBLISHED }

@Serializable
enum class AttendanceStatus {
    @SerialName("present") PRESENT,
    @SerialName("absent") ABSENT,
    @SerialName("late") LATE,
    @SerialName("excused") EXCUSED,
}

@Serializable
data class LoginRequest(val email: String, val password: String)

@Serializable
data class RefreshRequest(@SerialName("refresh_token") val refreshToken: String)

@Serializable
data class ChangePasswordRequest(
    @SerialName("current_password") val currentPassword: String,
    @SerialName("new_password") val newPassword: String,
)

@Serializable
data class TokenResponse(
    @SerialName("access_token") val accessToken: String,
    @SerialName("refresh_token") val refreshToken: String,
    @SerialName("token_type") val tokenType: String = "Bearer",
    @SerialName("expires_in") val expiresIn: Long = 900,
    @SerialName("must_change_password") val mustChangePassword: Boolean = false,
    val role: Role,
    @SerialName("user_id") val userId: String,
)

/** Jedna wykonana seria: {set, reps, load_kg, rpe, done} — jak w backendzie. */
@Serializable
data class SetDone(
    val set: Int,
    val reps: Int? = null,
    @SerialName("load_kg") val loadKg: Double? = null,
    val rpe: Double? = null,
    val done: Boolean = true,
)

@Serializable
data class PlanItem(
    val id: String,
    @SerialName("exercise_id") val exerciseId: String,
    @SerialName("exercise_name") val exerciseName: String? = null,
    @SerialName("exercise_category") val exerciseCategory: ExerciseCategory? = null,
    val sets: Int? = null,
    val reps: Int? = null,
    @SerialName("load_kg") val loadKg: Double? = null,
    @SerialName("load_pct_1rm") val loadPct1rm: Double? = null,
    @SerialName("rest_s") val restSeconds: Int? = null,
    val notes: String? = null,
)

@Serializable
data class TrainingPlan(
    val id: String,
    @SerialName("athlete_id") val athleteId: String,
    val date: String,
    val title: String,
    val notes: String? = null,
    val status: PlanStatus,
    val items: List<PlanItem> = emptyList(),
)

/**
 * Odpowiedź planu dla zawodnika. Brak planu to {has_plan:false} -> w UI
 * dokładnie "Brak zajęć". Backend nigdy nie zwraca tu 403.
 */
@Serializable
data class AthletePlanResponse(
    @SerialName("has_plan") val hasPlan: Boolean,
    val plan: TrainingPlan? = null,
)

@Serializable
data class CreateLogRequest(
    @SerialName("plan_item_id") val planItemId: String,
    val date: String,
    @SerialName("sets_done") val setsDone: List<SetDone>,
)

@Serializable
data class LogResponse(
    val id: String,
    @SerialName("plan_item_id") val planItemId: String,
    val date: String,
    @SerialName("sets_done") val setsDone: List<SetDone>,
    @SerialName("new_prs") val newPrs: List<PersonalRecord> = emptyList(),
)

@Serializable
data class PersonalRecord(
    val id: String,
    @SerialName("athlete_id") val athleteId: String,
    @SerialName("exercise_id") val exerciseId: String,
    @SerialName("load_kg") val loadKg: Double,
    val date: String,
    val source: String, // "log" (auto-PR) albo "manual"
    @SerialName("verified_by_coach") val verifiedByCoach: Boolean = false,
    @SerialName("exercise_name") val exerciseName: String? = null,
)

@Serializable
data class Attendance(
    val id: String,
    @SerialName("athlete_id") val athleteId: String,
    @SerialName("plan_id") val planId: String? = null,
    val date: String,
    val status: AttendanceStatus,
    @SerialName("marked_by") val markedBy: String? = null,
    @SerialName("marked_at") val markedAt: String? = null,
)

// ---------------------------------------------------------------------------
// Pomocnicze: dwubój (rwanie + podrzut) liczony z rekordów.
// ---------------------------------------------------------------------------

/** Kategoria ćwiczenia po polsku, do UI. */
fun ExerciseCategory.labelPl(): String = when (this) {
    ExerciseCategory.SNATCH -> "Rwanie"
    ExerciseCategory.CLEAN_JERK -> "Podrzut"
    ExerciseCategory.SQUAT -> "Przysiad"
    ExerciseCategory.PULL -> "Ciąg"
    ExerciseCategory.ACCESSORY -> "Dodatkowe"
}

fun AttendanceStatus.labelPl(): String = when (this) {
    AttendanceStatus.PRESENT -> "Obecny"
    AttendanceStatus.ABSENT -> "Nieobecny"
    AttendanceStatus.LATE -> "Spóźniony"
    AttendanceStatus.EXCUSED -> "Usprawiedliwiony"
}

/** Suma dwuboju z rekordów: najlepszy rwanie + najlepszy podrzut. */
data class TotalResult(val snatchKg: Double?, val cleanJerkKg: Double?, val totalKg: Double?) {
    companion object {
        fun from(records: List<PersonalRecord>): TotalResult {
            val snatch = records.filter { it.exerciseName?.contains("Rwanie", ignoreCase = true) == true }
                .maxOfOrNull { it.loadKg }
            val cj = records.filter {
                it.exerciseName?.contains("Podrzut", ignoreCase = true) == true ||
                    it.exerciseName?.contains("Zarzut", ignoreCase = true) == true
            }.maxOfOrNull { it.loadKg }
            return TotalResult(snatch, cj, if (snatch != null && cj != null) snatch + cj else null)
        }
    }
}

/** Formatowanie obciążenia: 100.0 -> "100 kg", 102.5 -> "102,5 kg". */
fun Double.formatKg(): String {
    val text = if (this % 1.0 == 0.0) this.toInt().toString() else this.toString().replace('.', ',')
    return "$text kg"
}

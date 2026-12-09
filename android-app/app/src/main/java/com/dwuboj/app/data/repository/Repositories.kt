package com.dwuboj.app.data.repository

import com.dwuboj.app.data.api.ApiService
import com.dwuboj.app.data.api.TokenManager
import com.dwuboj.app.data.local.AppDatabase
import com.dwuboj.app.data.local.CachedPlanEntity
import com.dwuboj.app.data.local.CachedRecordEntity
import com.dwuboj.app.data.local.PendingLogEntity
import com.dwuboj.app.data.model.AthletePlanResponse
import com.dwuboj.app.data.model.ChangePasswordRequest
import com.dwuboj.app.data.model.CreateLogRequest
import com.dwuboj.app.data.model.LogResponse
import com.dwuboj.app.data.model.LoginRequest
import com.dwuboj.app.data.model.PersonalRecord
import com.dwuboj.app.data.model.RefreshRequest
import com.dwuboj.app.data.model.SetDone
import com.dwuboj.app.data.model.TokenResponse
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import retrofit2.HttpException
import java.time.LocalDate
import javax.inject.Inject
import javax.inject.Singleton

private val json = Json { ignoreUnknownKeys = true }

/** Błąd, który UI pokazuje po polsku. */
class ApiFailure(message: String, val status: Int? = null) : Exception(message)

internal fun Throwable.toApiFailure(): ApiFailure = when (this) {
    is HttpException -> ApiFailure(
        when (code()) {
            401 -> "Nieprawidłowy e-mail lub hasło."
            403 -> "Nie masz dostępu do tych danych."
            404 -> "Nie znaleziono."
            429 -> "Za dużo prób. Odczekaj chwilę."
            in 500..599 -> "Serwer chwilowo niedostępny. Spróbuj ponownie."
            else -> "Błąd serwera (${code()})."
        }, code(),
    )
    is java.io.IOException -> ApiFailure("Brak połączenia z internetem. Sprawdź sieć — zapisane dane wyślemy później.")
    else -> ApiFailure("Nieoczekiwany błąd: ${message ?: "spróbuj ponownie"}")
}

/** Wynik logowania: tokeny albo wymuszona zmiana hasła przy pierwszym logowaniu. */
sealed interface LoginResult {
    data class LoggedIn(val tokens: TokenResponse) : LoginResult
    data class MustChangePassword(val tokens: TokenResponse) : LoginResult
}

@Singleton
class AuthRepository @Inject constructor(
    private val api: ApiService,
    private val tokens: TokenManager,
) {
    suspend fun isLoggedIn(): Boolean = tokens.currentAccess() != null

    suspend fun login(email: String, password: String): LoginResult {
        val cleanEmail = email.trim().lowercase()
        val response = try {
            api.login(LoginRequest(cleanEmail, password))
        } catch (e: Exception) { throw e.toApiFailure() }
        if (response.role.name != "ATHLETE") {
            // Trener nie ma aplikacji — konto trenera nie zaloguje się na Androidzie.
            tokens.clear()
            throw ApiFailure("To konto trenera. Zawodnicy logują się kontem założonym przez trenera.")
        }
        tokens.saveTokens(response.accessToken, response.refreshToken, cleanEmail)
        return if (response.mustChangePassword) LoginResult.MustChangePassword(response)
        else LoginResult.LoggedIn(response)
    }

    suspend fun changePassword(current: String, new: String) {
        try {
            api.changePassword(ChangePasswordRequest(current, new))
        } catch (e: Exception) { throw e.toApiFailure() }
    }

    /** Odświeżenie access tokenu (rotacja refreshu). Zwraca false, gdy trzeba się zalogować od nowa. */
    suspend fun refreshOrLogout(): Boolean {
        val refresh = tokens.currentRefresh() ?: return false
        return try {
            val response = api.refresh(RefreshRequest(refresh))
            tokens.saveTokens(response.accessToken, response.refreshToken)
            true
        } catch (e: Exception) {
            tokens.clear()
            false
        }
    }

    suspend fun logout() = tokens.clear()

    /** Wywołanie API z jedną próbą odświeżenia tokenu po 401. */
    suspend fun <T> withAuthRetry(block: suspend () -> T): T {
        return try {
            block()
        } catch (e: HttpException) {
            if (e.code() == 401 && refreshOrLogout()) block() else throw e.toApiFailure()
        } catch (e: Exception) { throw e.toApiFailure() }
    }
}

@Singleton
class PlanRepository @Inject constructor(
    private val api: ApiService,
    private val auth: AuthRepository,
    private val db: AppDatabase,
) {
    /** Plan na dziś: sieć, a przy braku sieci — cache z Room. */
    suspend fun todayPlan(date: LocalDate): AthletePlanResponse {
        return try {
            val response = auth.withAuthRetry { api.todayPlan() }
            db.planDao().putPlan(
                CachedPlanEntity(
                    date = date.toString(),
                    planJson = json.encodeToString(response.plan),
                    hasPlan = response.hasPlan,
                    cachedAtMillis = System.currentTimeMillis(),
                ),
            )
            response
        } catch (e: Exception) {
            db.planDao().getPlan(date.toString())?.let { cached ->
                AthletePlanResponse(
                    hasPlan = cached.hasPlan,
                    plan = if (cached.planJson == "null") null
                    else runCatching { json.decodeFromString<com.dwuboj.app.data.model.TrainingPlan>(cached.planJson) }.getOrNull(),
                )
            } ?: throw e
        }
    }

    /** Plan na jutro — wywoływane TYLKO po 18:00 (sprawdza PlanViewModel). */
    suspend fun nextPlan(date: LocalDate): AthletePlanResponse {
        val response = auth.withAuthRetry { api.nextPlan() }
        db.planDao().putPlan(
            CachedPlanEntity(date.toString(), json.encodeToString(response.plan), response.hasPlan, System.currentTimeMillis()),
        )
        return response
    }

    suspend fun records(): List<PersonalRecord> {
        return try {
            val list = auth.withAuthRetry { api.records() }
            db.recordDao().clear()
            db.recordDao().putAll(list.map {
                CachedRecordEntity(it.id, it.exerciseName, it.loadKg, it.date, it.source, it.verifiedByCoach)
            })
            list
        } catch (e: Exception) {
            db.recordDao().all().map {
                PersonalRecord(it.id, "", "", it.loadKg, it.date, it.source, it.verifiedByCoach, it.exerciseName)
            }.ifEmpty { throw e }
        }
    }

    suspend fun myAttendance() = auth.withAuthRetry { api.myAttendance() }

    /**
     * Zapis logu: najpierw lokalnie (PendingLog), potem do sieci.
     * Przy braku sieci log czeka w Room i wraca false (zapisano offline).
     * Zwraca odpowiedź serwera (z ewentualnymi nowymi PR) albo null przy offline.
     */
    suspend fun saveLog(planItemId: String, date: LocalDate, sets: List<SetDone>): LogResponse? {
        val pendingId = db.pendingLogDao().insert(
            PendingLogEntity(
                planItemId = planItemId, date = date.toString(),
                setsJson = json.encodeToString(sets), createdAtMillis = System.currentTimeMillis(),
            ),
        )
        return try {
            val response = auth.withAuthRetry {
                api.createLog(CreateLogRequest(planItemId, date.toString(), sets))
            }
            db.pendingLogDao().delete(pendingId)
            response
        } catch (e: Exception) {
            null // zostaje w kolejce — SyncWorker wyśle przy połączeniu
        }
    }

    /** Wysyłka wszystkich zaległych logów (używane przez SyncWorker). */
    suspend fun flushPendingLogs(): Int {
        var sent = 0
        for (pending in db.pendingLogDao().allPending()) {
            try {
                val sets = json.decodeFromString<List<SetDone>>(pending.setsJson)
                auth.withAuthRetry {
                    api.createLog(CreateLogRequest(pending.planItemId, pending.date, sets))
                }
                db.pendingLogDao().delete(pending.localId)
                sent++
            } catch (e: Exception) {
                break // przerwij — reszta poczeka na następny sync
            }
        }
        return sent
    }

    suspend fun pendingCount(): Int = db.pendingLogDao().allPending().size
}

package com.dwuboj.app.data.api

import com.dwuboj.app.data.model.AthletePlanResponse
import com.dwuboj.app.data.model.Attendance
import com.dwuboj.app.data.model.ChangePasswordRequest
import com.dwuboj.app.data.model.CreateLogRequest
import com.dwuboj.app.data.model.LogResponse
import com.dwuboj.app.data.model.LoginRequest
import com.dwuboj.app.data.model.PersonalRecord
import com.dwuboj.app.data.model.RefreshRequest
import com.dwuboj.app.data.model.TokenResponse
import retrofit2.http.Body
import retrofit2.http.GET
import retrofit2.http.POST

/**
 * API v1 — dokładnie jak w docs/API.md i backend/src/routes/mod.rs.
 * Base URL: BuildConfig.API_BASE_URL (kończy się "/api/v1/").
 * Tylko rola athlete — trener nie ma aplikacji, więc nie ma tu endpointów coach/*.
 */
interface ApiService {

    @POST("auth/login")
    suspend fun login(@Body body: LoginRequest): TokenResponse

    @POST("auth/refresh")
    suspend fun refresh(@Body body: RefreshRequest): TokenResponse

    @POST("auth/change-password")
    suspend fun changePassword(@Body body: ChangePasswordRequest): Map<String, Boolean>

    /** Plan na dziś albo {has_plan:false} -> "Brak zajęć". */
    @GET("athlete/today-plan")
    suspend fun todayPlan(): AthletePlanResponse

    /**
     * Plan na jutro. Backend sam zwraca {has_plan:false} przed 18:00 —
     * aplikacja dodatkowo w ogóle nie wywołuje tego endpointu przed 18:00
     * (zob. PlanViewModel.NEXT_DAY_FROM_HOUR).
     */
    @GET("athlete/next-plan")
    suspend fun nextPlan(): AthletePlanResponse

    /** Zapis wykonanych serii. Odpowiedź zawiera ewentualne nowe PR (auto-PR). */
    @POST("athlete/logs")
    suspend fun createLog(@Body body: CreateLogRequest): LogResponse

    @GET("athlete/records")
    suspend fun records(): List<PersonalRecord>

    @GET("athlete/attendance/me")
    suspend fun myAttendance(): List<Attendance>
}

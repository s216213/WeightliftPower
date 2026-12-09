package com.dwuboj.app.data.api

import com.dwuboj.app.BuildConfig
import retrofit2.converter.kotlinx.serialization.asConverterFactory
import kotlinx.serialization.json.Json
import okhttp3.Interceptor
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.logging.HttpLoggingInterceptor
import retrofit2.Retrofit
import java.util.concurrent.TimeUnit
import javax.inject.Inject
import javax.inject.Singleton

/**
 * Retrofit + OkHttp. Nagłówek Authorization: Bearer <access> na każdym żądaniu
 * (oprócz logowania / refreshu — te endpointy nie wymagają tokenu, a pusty
 * Bearer nie szkodzi, więc interceptor jest prosty i bezpieczny).
 * Odpowiedź 401 NIE jest tu automatycznie odświeżana — robi to AuthRepository
 * (jedno miejsce, bez ryzyka pętli w interceptorze).
 */
@Singleton
class AuthInterceptor @Inject constructor(
    private val tokens: TokenManager,
) : Interceptor {
    override fun intercept(chain: Interceptor.Chain): okhttp3.Response {
        val request = chain.request()
        val token = kotlinx.coroutines.runBlocking { tokens.currentAccess() }
        val authed = if (token.isNullOrBlank()) request
        else request.newBuilder().addHeader("Authorization", "Bearer $token").build()
        return chain.proceed(authed)
    }
}

@Singleton
class RetrofitClient @Inject constructor(
    authInterceptor: AuthInterceptor,
) {
    private val json = Json {
        ignoreUnknownKeys = true // backend może dodać pole bez psucia aplikacji
        coerceInputValues = true
        encodeDefaults = true
    }

    private val client: OkHttpClient = OkHttpClient.Builder()
        .addInterceptor(authInterceptor)
        .addInterceptor(
            HttpLoggingInterceptor().apply {
                // W release logujemy tylko błędy — tokeny i hasła nigdy nie trafiają do logów.
                level = if (BuildConfig.DEBUG) HttpLoggingInterceptor.Level.BODY
                else HttpLoggingInterceptor.Level.NONE
            },
        )
        .connectTimeout(15, TimeUnit.SECONDS)
        .readTimeout(30, TimeUnit.SECONDS)
        .writeTimeout(30, TimeUnit.SECONDS)
        .build()

    val api: ApiService = Retrofit.Builder()
        // BuildConfig.API_BASE_URL kończy się "/"; Retrofit wymaga "/api/v1/" na końcu.
        .baseUrl(ensureApiV1(BuildConfig.API_BASE_URL))
        .client(client)
        .addConverterFactory(json.asConverterFactory("application/json".toMediaType()))
        .build()
        .create(ApiService::class.java)

    companion object {
        fun ensureApiV1(base: String): String {
            val trimmed = base.trimEnd('/')
            return if (trimmed.endsWith("/api/v1")) "$trimmed/" else "$trimmed/api/v1/"
        }
    }
}

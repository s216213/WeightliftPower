package com.dwuboj.app.data.api

import android.content.Context
import androidx.datastore.core.DataStore
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import dagger.hilt.android.qualifiers.ApplicationContext
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import javax.inject.Inject
import javax.inject.Singleton

private val Context.authDataStore: DataStore<Preferences> by preferencesDataStore("auth")

/**
 * Tokeny JWT w DataStore (nie w SharedPreferences, nie w logach).
 * Access: 15 min, refresh: 30 dni z rotacją po stronie backendu.
 */
@Singleton
class TokenManager @Inject constructor(
    @ApplicationContext context: Context,
) {
    private val store = context.authDataStore

    private val accessKey = stringPreferencesKey("access_token")
    private val refreshKey = stringPreferencesKey("refresh_token")
    private val emailKey = stringPreferencesKey("email")

    val accessToken: Flow<String?> = store.data.map { it[accessKey] }
    val refreshToken: Flow<String?> = store.data.map { it[refreshKey] }
    val savedEmail: Flow<String?> = store.data.map { it[emailKey] }

    suspend fun saveTokens(access: String, refresh: String, email: String? = null) {
        store.edit {
            it[accessKey] = access
            it[refreshKey] = refresh
            if (email != null) it[emailKey] = email
        }
    }

    suspend fun saveAccess(access: String) {
        store.edit { it[accessKey] = access }
    }

    suspend fun currentAccess(): String? = accessToken.first()
    suspend fun currentRefresh(): String? = refreshToken.first()

    suspend fun clear() {
        store.edit { it.remove(accessKey); it.remove(refreshKey) }
    }
}

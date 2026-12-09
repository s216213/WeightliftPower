package com.dwuboj.app.ui.login

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.dwuboj.app.data.api.TokenManager
import com.dwuboj.app.data.repository.ApiFailure
import com.dwuboj.app.data.repository.AuthRepository
import com.dwuboj.app.data.repository.LoginResult
import dagger.hilt.android.lifecycle.HiltViewModel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import javax.inject.Inject

data class LoginUiState(
    val email: String = "",
    val password: String = "",
    val loading: Boolean = false,
    val error: String? = null,
    /** Trener zakłada konto z tymczasowym hasłem — zawodnik musi je zmienić przy pierwszym logowaniu. */
    val mustChangePassword: Boolean = false,
    val newPassword: String = "",
)

@HiltViewModel
class LoginViewModel @Inject constructor(
    private val auth: AuthRepository,
    private val tokens: TokenManager,
) : ViewModel() {

    private val _state = MutableStateFlow(LoginUiState())
    val state: StateFlow<LoginUiState> = _state.asStateFlow()

    private val _loggedIn = MutableStateFlow(false)
    val loggedIn: StateFlow<Boolean> = _loggedIn.asStateFlow()

    init {
        viewModelScope.launch {
            _state.value = _state.value.copy(email = tokens.savedEmail.first() ?: "")
        }
    }

    fun onEmailChange(v: String) { _state.value = _state.value.copy(email = v, error = null) }
    fun onPasswordChange(v: String) { _state.value = _state.value.copy(password = v, error = null) }
    fun onNewPasswordChange(v: String) { _state.value = _state.value.copy(newPassword = v, error = null) }

    fun login() {
        val s = _state.value
        if (s.email.isBlank() || s.password.isBlank()) {
            _state.value = s.copy(error = "Podaj e-mail i hasło.")
            return
        }
        viewModelScope.launch {
            _state.value = s.copy(loading = true, error = null)
            try {
                when (val result = auth.login(s.email, s.password)) {
                    is LoginResult.LoggedIn -> _loggedIn.value = true
                    is LoginResult.MustChangePassword ->
                        _state.value = _state.value.copy(loading = false, mustChangePassword = true)
                }
            } catch (e: ApiFailure) {
                _state.value = _state.value.copy(loading = false, error = e.message)
            }
        }
    }

    fun changePasswordAndContinue() {
        val s = _state.value
        if (s.newPassword.length < 8) {
            _state.value = s.copy(error = "Nowe hasło musi mieć min. 8 znaków.")
            return
        }
        viewModelScope.launch {
            _state.value = s.copy(loading = true, error = null)
            try {
                auth.changePassword(s.password, s.newPassword)
                _loggedIn.value = true
            } catch (e: ApiFailure) {
                _state.value = _state.value.copy(loading = false, error = e.message)
            }
        }
    }
}

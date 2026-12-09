package com.dwuboj.app.ui.plan

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.dwuboj.app.data.model.AthletePlanResponse
import com.dwuboj.app.data.model.TrainingPlan
import com.dwuboj.app.data.repository.ApiFailure
import com.dwuboj.app.data.repository.PlanRepository
import dagger.hilt.android.lifecycle.HiltViewModel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import java.time.LocalDate
import java.time.LocalTime
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import javax.inject.Inject

/**
 * ZASADA WIDOCZNOŚCI (ARCHITEKTURA.md pkt 4, backend services/plan_visibility):
 * - dziś: zawsze,
 * - jutro: TYLKO od 18:00 czasu lokalnego (Europe/Warsaw),
 * - brak planu: hasPlan=false -> UI pokazuje dokładnie "Brak zajęć".
 *
 * Backend sam też to wymusza (next-plan przed 18:00 zwraca {has_plan:false}),
 * ale aplikacja dodatkowo W OGÓLE nie wywołuje next-plan przed 18:00
 * i nie pokazuje jutra wcale — ani karty, ani podglądu, ani licznika.
 */
data class PlanUiState(
    val loading: Boolean = true,
    val today: AthletePlanResponse? = null,
    val tomorrow: AthletePlanResponse? = null,
    /** Czy (lokalnie) jest już wieczór — jutro wolno pokazać. */
    val tomorrowVisible: Boolean = false,
    val pendingLogs: Int = 0,
    val error: String? = null,
    val todayDate: LocalDate = LocalDate.now(ZoneId.of("Europe/Warsaw")),
)

@HiltViewModel
class PlanViewModel @Inject constructor(
    private val plans: PlanRepository,
) : ViewModel() {

    private val _state = MutableStateFlow(PlanUiState())
    val state: StateFlow<PlanUiState> = _state.asStateFlow()

    companion object {
        const val NEXT_DAY_FROM_HOUR = 18
        val WARSAW: ZoneId = ZoneId.of("Europe/Warsaw")
        val DATE_FMT: DateTimeFormatter = DateTimeFormatter.ofPattern("d MMMM yyyy", java.util.Locale("pl", "PL"))
        val DAY_FMT: DateTimeFormatter = DateTimeFormatter.ofPattern("EEEE, d MMMM", java.util.Locale("pl", "PL"))

        /** Czysta funkcja — łatwa do przetestowania: jutro widać od 18:00. */
        fun isTomorrowVisible(now: LocalTime): Boolean = now.hour >= NEXT_DAY_FROM_HOUR
    }

    init { refresh() }

    fun refresh() {
        viewModelScope.launch {
            val today = LocalDate.now(WARSAW)
            val tomorrowVisible = isTomorrowVisible(LocalTime.now(WARSAW))
            _state.value = _state.value.copy(loading = true, error = null, todayDate = today, tomorrowVisible = tomorrowVisible)
            try {
                val todayPlan = plans.todayPlan(today)
                // Jutro pobieramy TYLKO po 18:00. Przed 18:00 tomorrow zostaje null
                // i ekran w ogóle nie renderuje sekcji jutra.
                val tomorrowPlan = if (tomorrowVisible) plans.nextPlan(today.plusDays(1)) else null
                _state.value = _state.value.copy(
                    loading = false,
                    today = todayPlan,
                    tomorrow = tomorrowPlan,
                    pendingLogs = plans.pendingCount(),
                )
            } catch (e: ApiFailure) {
                _state.value = _state.value.copy(loading = false, error = e.message)
            }
        }
    }

    fun planForLog(plan: TrainingPlan): TrainingPlan = plan
}

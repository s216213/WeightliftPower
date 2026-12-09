package com.dwuboj.app.ui.records

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Card
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.hilt.navigation.compose.hiltViewModel
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.dwuboj.app.data.model.PersonalRecord
import com.dwuboj.app.data.model.TotalResult
import com.dwuboj.app.data.model.formatKg
import com.dwuboj.app.data.repository.ApiFailure
import com.dwuboj.app.data.repository.PlanRepository
import com.dwuboj.app.ui.components.ErrorBox
import com.dwuboj.app.ui.components.LoadingBox
import dagger.hilt.android.lifecycle.HiltViewModel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import javax.inject.Inject

data class RecordsUiState(
    val loading: Boolean = true,
    val records: List<PersonalRecord> = emptyList(),
    val error: String? = null,
)

@HiltViewModel
class RecordsViewModel @Inject constructor(private val plans: PlanRepository) : ViewModel() {
    private val _state = MutableStateFlow(RecordsUiState())
    val state: StateFlow<RecordsUiState> = _state.asStateFlow()
    init { refresh() }
    fun refresh() {
        viewModelScope.launch {
            _state.value = RecordsUiState(loading = true)
            try {
                _state.value = RecordsUiState(loading = false, records = plans.records())
            } catch (e: ApiFailure) {
                _state.value = RecordsUiState(loading = false, error = e.message)
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun RecordsScreen(viewModel: RecordsViewModel = hiltViewModel(), onBack: () -> Unit) {
    val state by viewModel.state.collectAsState()
    Column(Modifier.fillMaxSize()) {
        TopAppBar(
            title = { Text("Rekordy życiowe", fontWeight = FontWeight.Bold) },
            navigationIcon = {
                androidx.compose.material3.IconButton(onClick = onBack) {
                    androidx.compose.material3.Icon(androidx.compose.material.icons.Icons.AutoMirrored.Filled.ArrowBack, "Wróć")
                }
            },
        )
        if (state.loading) { LoadingBox(); return@Column }
        state.error?.let { ErrorBox(it, onRetry = viewModel::refresh); return@Column }

        val total = TotalResult.from(state.records)
        LazyColumn(Modifier.fillMaxSize().padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            item {
                Card(Modifier.fillMaxWidth(), colors = androidx.compose.material3.CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.primaryContainer)) {
                    Column(Modifier.padding(16.dp)) {
                        Text("Dwubój", style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.Bold)
                        Text("Rwanie: ${total.snatchKg?.formatKg() ?: "—"}")
                        Text("Podrzut: ${total.cleanJerkKg?.formatKg() ?: "—"}")
                        Text(
                            "Suma: ${total.totalKg?.formatKg() ?: "—"}",
                            style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold,
                        )
                        Text("Rekordy z logów wykrywane są automatycznie; trener może je zweryfikować.", style = MaterialTheme.typography.bodySmall)
                    }
                }
            }
            if (state.records.isEmpty()) {
                item { Text("Brak rekordów. Zaloguj pierwszy trening z obciążeniem, a rekord pojawi się sam.") }
            }
            items(state.records) { pr ->
                Card(Modifier.fillMaxWidth()) {
                    Column(Modifier.padding(16.dp)) {
                        Text(pr.exerciseName ?: "Ćwiczenie", fontWeight = FontWeight.Bold)
                        Text(pr.loadKg.formatKg(), style = MaterialTheme.typography.titleLarge)
                        Text("Data: ${pr.date} · ${if (pr.source == "log") "wykryto z logu" else "dodane ręcznie"}${if (pr.verifiedByCoach) " · zweryfikowane przez trenera" else ""}")
                    }
                }
            }
            item { Spacer(Modifier.height(24.dp)) }
        }
    }
}

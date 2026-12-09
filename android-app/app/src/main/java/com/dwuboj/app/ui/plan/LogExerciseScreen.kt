package com.dwuboj.app.ui.plan

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.Checkbox
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.hilt.navigation.compose.hiltViewModel
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.dwuboj.app.data.model.PersonalRecord
import com.dwuboj.app.data.model.SetDone
import com.dwuboj.app.data.model.formatKg
import com.dwuboj.app.data.repository.ApiFailure
import com.dwuboj.app.data.repository.PlanRepository
import com.dwuboj.app.data.sync.SyncWorker
import com.dwuboj.app.data.sync.SyncWorker
import dagger.hilt.android.lifecycle.HiltViewModel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import java.time.LocalDate
import javax.inject.Inject

data class SetRow(val set: Int, val reps: String, val loadKg: String, val rpe: String, val done: Boolean)

data class LogUiState(
    val sets: List<SetRow> = emptyList(),
    val saving: Boolean = false,
    val savedOffline: Boolean = false,
    val savedOnline: Boolean = false,
    val newPrs: List<PersonalRecord> = emptyList(),
    val error: String? = null,
)

@HiltViewModel
class LogViewModel @Inject constructor(
    private val plans: PlanRepository,
) : ViewModel() {
    private val _state = MutableStateFlow(LogUiState())
    val state: StateFlow<LogUiState> = _state.asStateFlow()

    fun initSets(count: Int, defaultReps: Int?, defaultLoad: Double?) {
        if (_state.value.sets.isNotEmpty()) return
        _state.value = LogUiState(
            sets = (1..count.coerceIn(1, 20)).map {
                SetRow(it, defaultReps?.toString() ?: "", defaultLoad?.toString() ?: "", "", false)
            },
        )
    }

    fun updateSet(index: Int, transform: (SetRow) -> SetRow) {
        _state.value = _state.value.copy(sets = _state.value.sets.mapIndexed { i, row -> if (i == index) transform(row) else row })
    }

    fun addSet() {
        val sets = _state.value.sets
        _state.value = _state.value.copy(sets = sets + SetRow(sets.size + 1, "", "", "", false))
    }

    fun save(planItemId: String, date: LocalDate, onSynced: () -> Unit) {
        val sets = _state.value.sets.map {
            SetDone(
                set = it.set,
                reps = it.reps.toIntOrNull(),
                loadKg = it.loadKg.replace(',', '.').toDoubleOrNull(),
                rpe = it.rpe.replace(',', '.').toDoubleOrNull(),
                done = it.done,
            )
        }
        if (sets.none { it.done }) {
            _state.value = _state.value.copy(error = "Zaznacz co najmniej jedną wykonaną serię.")
            return
        }
        viewModelScope.launch {
            _state.value = _state.value.copy(saving = true, error = null)
            try {
                val response = plans.saveLog(planItemId, date, sets)
                if (response != null) {
                    _state.value = _state.value.copy(saving = false, savedOnline = true, newPrs = response.newPrs)
                } else {
                    // Offline: log jest w Room, SyncWorker wyśle go przy sieci.
                    _state.value = _state.value.copy(saving = false, savedOffline = true)
                    onSynced()
                }
            } catch (e: ApiFailure) {
                _state.value = _state.value.copy(saving = false, error = e.message)
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun LogExerciseScreen(
    planItemId: String,
    date: String,
    viewModel: LogViewModel = hiltViewModel(),
    onDone: () -> Unit,
) {
    val state by viewModel.state.collectAsState()
    val parsedDate = runCatching { LocalDate.parse(date) }.getOrElse { LocalDate.now() }
    val context = androidx.compose.ui.platform.LocalContext.current
    // Domyślnie 4 serie — dokładne serie/powtórzenia/kg bierze się z planu;
    // tu uproszczony start, zawodnik dopisuje resztę ręcznie.
    androidx.compose.runtime.LaunchedEffect(Unit) {
        viewModel.initSets(count = 4, defaultReps = null, defaultLoad = null)
    }

    Column(Modifier.fillMaxSize()) {
        TopAppBar(title = { Text("Logowanie ćwiczenia", fontWeight = FontWeight.Bold) })
        LazyColumn(Modifier.fillMaxSize().padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            itemsIndexed(state.sets) { index, row ->
                Card(Modifier.fillMaxWidth()) {
                    Row(Modifier.padding(12.dp), verticalAlignment = Alignment.CenterVertically) {
                        Checkbox(checked = row.done, onCheckedChange = { viewModel.updateSet(index) { it.copy(done = it) } })
                        Text("Seria ${row.set}", fontWeight = FontWeight.Bold)
                        Spacer(Modifier.width(8.dp))
                        OutlinedTextField(
                            value = row.reps, onValueChange = { viewModel.updateSet(index) { it.copy(reps = it.filter(Char::isDigit)) } },
                            label = { Text("Powt.") }, keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                            modifier = Modifier.weight(1f), singleLine = true,
                        )
                        Spacer(Modifier.width(8.dp))
                        OutlinedTextField(
                            value = row.loadKg, onValueChange = { viewModel.updateSet(index) { it.copy(loadKg = it) } },
                            label = { Text("kg") }, keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
                            modifier = Modifier.weight(1f), singleLine = true,
                        )
                        Spacer(Modifier.width(8.dp))
                        OutlinedTextField(
                            value = row.rpe, onValueChange = { viewModel.updateSet(index) { it.copy(rpe = it) } },
                            label = { Text("RPE") }, keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
                            modifier = Modifier.weight(1f), singleLine = true,
                        )
                    }
                }
            }
            item {
                androidx.compose.material3.OutlinedButton(onClick = viewModel::addSet, modifier = Modifier.fillMaxWidth()) {
                    Text("+ Dodaj serię")
                }
            }
            item {
                if (state.saving) CircularProgressIndicator() else Button(
                    onClick = {
                        viewModel.save(planItemId, parsedDate) {
                            // Offline zapisano — WorkManager wyśle log, gdy pojawi się internet.
                            SyncWorker.enqueueNow(context)
                        }
                    },
                    modifier = Modifier.fillMaxWidth(),
                ) { Text("Zapisz wykonanie") }
            }
            if (state.savedOffline) {
                item { Text("Zapisano offline — wyślemy, gdy pojawi się internet.", color = MaterialTheme.colorScheme.primary) }
            }
            if (state.savedOnline) {
                item {
                    Text("Zapisano.", color = MaterialTheme.colorScheme.primary, fontWeight = FontWeight.Bold)
                    Spacer(Modifier.height(8.dp))
                    Button(onClick = onDone, modifier = Modifier.fillMaxWidth()) { Text("Wróć do planu") }
                }
            }
            if (state.newPrs.isNotEmpty()) {
                item {
                    Text("Nowy rekord życiowy!", fontWeight = FontWeight.Bold, color = MaterialTheme.colorScheme.primary)
                    state.newPrs.forEach { pr ->
                        Text("${pr.exerciseName ?: "Ćwiczenie"}: ${pr.loadKg.formatKg()}")
                    }
                }
            }
            state.error?.let { item { Text(it, color = MaterialTheme.colorScheme.error) } }
            item { Spacer(Modifier.height(24.dp)) }
        }
    }
}

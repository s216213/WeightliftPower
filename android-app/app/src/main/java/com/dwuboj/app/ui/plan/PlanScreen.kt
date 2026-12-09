package com.dwuboj.app.ui.plan

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.EmojiEvents
import androidx.compose.material.icons.filled.EventAvailable
import androidx.compose.material.icons.filled.Person
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.hilt.navigation.compose.hiltViewModel
import com.dwuboj.app.data.model.TrainingPlan
import com.dwuboj.app.data.model.formatKg
import com.dwuboj.app.data.model.labelPl
import com.dwuboj.app.ui.components.ErrorBox
import com.dwuboj.app.ui.components.LoadingBox
import com.dwuboj.app.ui.components.NoTrainingBox

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun PlanScreen(
    viewModel: PlanViewModel = hiltViewModel(),
    onLogClick: (planItemId: String, date: String) -> Unit,
    onRecordsClick: () -> Unit,
    onAttendanceClick: () -> Unit,
    onProfileClick: () -> Unit,
) {
    val state by viewModel.state.collectAsState()

    Column(Modifier.fillMaxSize()) {
        TopAppBar(
            title = { Text("Mój trening", fontWeight = FontWeight.Bold) },
            actions = {
                IconButton(onClick = onRecordsClick) { Icon(Icons.Default.EmojiEvents, "Rekordy") }
                IconButton(onClick = onAttendanceClick) { Icon(Icons.Default.EventAvailable, "Obecność") }
                IconButton(onClick = onProfileClick) { Icon(Icons.Default.Person, "Profil") }
                IconButton(onClick = viewModel::refresh) { Icon(Icons.Default.Refresh, "Odśwież") }
            },
        )

        if (state.loading) { LoadingBox(); return@Column }
        state.error?.let { ErrorBox(it, onRetry = viewModel::refresh); return@Column }

        LazyColumn(
            Modifier.fillMaxSize().padding(horizontal = 16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            item {
                Text(
                    PlanViewModel.DAY_FMT.format(state.todayDate),
                    style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold,
                )
                if (state.pendingLogs > 0) {
                    Spacer(Modifier.height(6.dp))
                    AssistChip(onClick = viewModel::refresh, label = { Text("Czeka na wysłanie: ${state.pendingLogs} logów") })
                }
                Spacer(Modifier.height(4.dp))
            }

            // --- DZIŚ ---
            item { Text("Dziś", style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.Bold) }
            val today = state.today
            if (today == null || !today.hasPlan || today.plan == null) {
                item { NoTrainingBox() }
            } else {
                item {
                    PlanCard(
                        plan = today.plan,
                        onLogClick = { itemId -> onLogClick(itemId, today.plan.date) },
                    )
                }
            }

            // --- JUTRO: renderowane TYLKO od 18:00. Przed 18:00 ta sekcja nie istnieje.
            if (state.tomorrowVisible) {
                item {
                    Spacer(Modifier.height(8.dp))
                    Text("Jutro", style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.Bold)
                }
                val tomorrow = state.tomorrow
                if (tomorrow == null || !tomorrow.hasPlan || tomorrow.plan == null) {
                    item { NoTrainingBox(subtitle = "Trener nie zaplanował treningu na jutro.") }
                } else {
                    item {
                        PlanCard(
                            plan = tomorrow.plan,
                            onLogClick = { itemId -> onLogClick(itemId, tomorrow.plan.date) },
                        )
                    }
                }
            }
            item { Spacer(Modifier.height(24.dp)) }
        }
    }
}

@Composable
private fun PlanCard(plan: TrainingPlan, onLogClick: (String) -> Unit) {
    Card(Modifier.fillMaxWidth(), colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface)) {
        Column(Modifier.padding(16.dp)) {
            Text(plan.title, style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold)
            plan.notes?.takeIf { it.isNotBlank() }?.let {
                Spacer(Modifier.height(4.dp))
                Text(it, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            Spacer(Modifier.height(12.dp))
            plan.items.forEach { item ->
                Row(
                    Modifier.fillMaxWidth().padding(vertical = 6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(Modifier.weight(1f)) {
                        Text(item.exerciseName ?: "Ćwiczenie", fontWeight = FontWeight.SemiBold)
                        val details = buildList {
                            item.sets?.let { s -> add("$s × ${item.reps ?: "–"}") }
                            item.loadKg?.let { add(it.formatKg()) }
                            item.loadPct1rm?.let { add("${it.toInt()}% 1RM") }
                            item.restSeconds?.let { add("przerwa ${it}s") }
                            item.exerciseCategory?.let { add(it.labelPl()) }
                        }.joinToString(" · ")
                        if (details.isNotBlank()) Text(details, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        item.notes?.takeIf { it.isNotBlank() }?.let { Text(it, style = MaterialTheme.typography.bodySmall) }
                    }
                    androidx.compose.material3.OutlinedButton(onClick = { onLogClick(item.id) }) {
                        Text("Loguj")
                    }
                }
            }
        }
    }
}

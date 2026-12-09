package com.dwuboj.app.navigation

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.navigation.NavHostController
import androidx.navigation.NavType
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.navArgument
import com.dwuboj.app.ui.attendance.AttendanceScreen
import com.dwuboj.app.ui.login.LoginScreen
import com.dwuboj.app.ui.plan.LogExerciseScreen
import com.dwuboj.app.ui.plan.PlanScreen
import com.dwuboj.app.ui.profile.ProfileScreen
import com.dwuboj.app.ui.records.RecordsScreen
import androidx.hilt.navigation.compose.hiltViewModel
import com.dwuboj.app.ui.login.LoginViewModel

/** Trasy. Tylko zawodnik — nie ma tu żadnego ekranu trenera. */
object Routes {
    const val LOGIN = "login"
    const val PLAN = "plan"
    const val LOG = "log/{planItemId}/{date}"
    const val RECORDS = "records"
    const val ATTENDANCE = "attendance"
    const val PROFILE = "profile"

    fun log(planItemId: String, date: String) = "log/$planItemId/$date"
}

@Composable
fun DwubojNavGraph(navController: NavHostController, startLoggedIn: Boolean) {
    NavHost(navController, startDestination = if (startLoggedIn) Routes.PLAN else Routes.LOGIN) {
        composable(Routes.LOGIN) {
            val vm: LoginViewModel = hiltViewModel()
            val loggedIn by vm.loggedIn.collectAsState()
            LaunchedEffect(loggedIn) {
                if (loggedIn) navController.navigate(Routes.PLAN) {
                    popUpTo(Routes.LOGIN) { inclusive = true }
                }
            }
            LoginScreen(viewModel = vm)
        }
        composable(Routes.PLAN) {
            PlanScreen(
                onLogClick = { planItemId, date -> navController.navigate(Routes.log(planItemId, date)) },
                onRecordsClick = { navController.navigate(Routes.RECORDS) },
                onAttendanceClick = { navController.navigate(Routes.ATTENDANCE) },
                onProfileClick = { navController.navigate(Routes.PROFILE) },
            )
        }
        composable(
            Routes.LOG,
            arguments = listOf(
                navArgument("planItemId") { type = NavType.StringType },
                navArgument("date") { type = NavType.StringType },
            ),
        ) { backStack ->
            LogExerciseScreen(
                planItemId = backStack.arguments?.getString("planItemId") ?: "",
                date = backStack.arguments?.getString("date") ?: "",
                onDone = { navController.popBackStack() },
            )
        }
        composable(Routes.RECORDS) { RecordsScreen(onBack = { navController.popBackStack() }) }
        composable(Routes.ATTENDANCE) { AttendanceScreen(onBack = { navController.popBackStack() }) }
        composable(Routes.PROFILE) {
            ProfileScreen(
                onBack = { navController.popBackStack() },
                onLoggedOut = {
                    navController.navigate(Routes.LOGIN) { popUpTo(Routes.PLAN) { inclusive = true } }
                },
            )
        }
    }
}

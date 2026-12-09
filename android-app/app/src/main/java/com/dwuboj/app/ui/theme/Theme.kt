package com.dwuboj.app.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

// Dwubój: ciemny granat + mocny czerwony akcent (kolory sztangi / platformy).
private val Red = Color(0xFFD32F2F)
private val RedDark = Color(0xFFEF5350)
private val Navy = Color(0xFF101828)
private val NavyLight = Color(0xFF1D2939)

private val LightColors = lightColorScheme(
    primary = Red,
    onPrimary = Color.White,
    primaryContainer = Color(0xFFFFDAD6),
    secondary = Navy,
    background = Color(0xFFF6F7F9),
    surface = Color.White,
    onSurface = Navy,
)

private val DarkColors = darkColorScheme(
    primary = RedDark,
    onPrimary = Color.White,
    primaryContainer = Color(0xFF7A1F1F),
    secondary = Color(0xFF98A2B3),
    background = Navy,
    surface = NavyLight,
    onSurface = Color(0xFFF2F4F7),
)

@Composable
fun DwubojTheme(darkTheme: Boolean = isSystemInDarkTheme(), content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = if (darkTheme) DarkColors else LightColors, content = content)
}

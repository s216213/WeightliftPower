package com.dwuboj.app

import com.dwuboj.app.data.api.RetrofitClient
import com.dwuboj.app.ui.plan.PlanViewModel
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.time.LocalTime

/**
 * Testy reguły widoczności — ta sama zasada, co w backendzie
 * (backend/src/services/plan_visibility.rs): jutro tylko od 18:00.
 */
class PlanVisibilityTest {

    @Test fun `jutro niewidoczne przed 18`() {
        assertFalse(PlanViewModel.isTomorrowVisible(LocalTime.of(17, 59)))
        assertFalse(PlanViewModel.isTomorrowVisible(LocalTime.of(9, 0)))
    }

    @Test fun `jutro widoczne od 18`() {
        assertTrue(PlanViewModel.isTomorrowVisible(LocalTime.of(18, 0)))
        assertTrue(PlanViewModel.isTomorrowVisible(LocalTime.of(23, 30)))
    }

    @Test fun `base url zawsze konczy sie na api v1`() {
        assertEquals("https://api.example.com/api/v1/", RetrofitClient.ensureApiV1("https://api.example.com"))
        assertEquals("https://api.example.com/api/v1/", RetrofitClient.ensureApiV1("https://api.example.com/api/v1"))
        assertEquals("http://10.0.2.2:8080/api/v1/", RetrofitClient.ensureApiV1("http://10.0.2.2:8080/"))
    }
}

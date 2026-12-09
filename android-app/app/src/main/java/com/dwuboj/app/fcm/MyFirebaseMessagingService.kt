package com.dwuboj.app.fcm

import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Intent
import androidx.core.app.NotificationCompat
import com.dwuboj.app.DwubojApp
import com.dwuboj.app.MainActivity
import com.dwuboj.app.R
import com.google.firebase.messaging.FirebaseMessagingService
import com.google.firebase.messaging.RemoteMessage

/**
 * Push (FCM) — działa, gdy aplikacja jest zamknięta.
 * Typy z backendu (WsEvent / notifications): plan_published, plan_updated,
 * pr_new, reminder. Token FCM należy wysłać do backendu po zalogowaniu —
 * backend nie ma jeszcze endpointu /athlete/fcm-token, więc token jest
 * zapisywany lokalnie i wysyłany, gdy endpoint powstanie (TODO w kodzie).
 * Na razie powiadomienia data-only są pokazywane lokalnie z treści wiadomości.
 */
class MyFirebaseMessagingService : FirebaseMessagingService() {

    override fun onNewToken(token: String) {
        // TODO: POST /athlete/fcm-token {token} — gdy backend doda endpoint.
        // Tokenu nie logujemy.
        getSharedPreferences("fcm", MODE_PRIVATE).edit().putString("token", token).apply()
    }

    override fun onMessageReceived(message: RemoteMessage) {
        val data = message.data
        val type = data["type"] ?: message.notification?.title
        val title = when (type) {
            "plan_published" -> "Nowy plan treningowy"
            "plan_updated" -> "Zmiana planu treningowego"
            "pr_new" -> "Nowy rekord życiowy!"
            "reminder" -> "Przypomnienie o treningu"
            else -> message.notification?.title ?: "Dwubój Olimpijski"
        }
        val body = message.notification?.body
            ?: data["body"]
            ?: data["load_kg"]?.let { "${data["exercise"] ?: "Ćwiczenie"}: $it kg" }
            ?: "Sprawdź plan na dziś."
        showNotification(title, body)
    }

    private fun showNotification(title: String, body: String) {
        val intent = Intent(this, MainActivity::class.java).apply {
            flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TASK
        }
        val pending = PendingIntent.getActivity(
            this, 0, intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        val notification = NotificationCompat.Builder(this, DwubojApp.CHANNEL_ID)
            .setSmallIcon(R.mipmap.ic_launcher)
            .setContentTitle(title)
            .setContentText(body)
            .setStyle(NotificationCompat.BigTextStyle().bigText(body))
            .setContentIntent(pending)
            .setAutoCancel(true)
            .build()
        getSystemService(NotificationManager::class.java)
            .notify(System.currentTimeMillis().toInt(), notification)
    }
}

//! Usługi: reguła widoczności planu, rozsyłanie zdarzeń WS, audyt.
pub mod plan_visibility;

use crate::AppState;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

/// Zdarzenie WebSocket (ARCHITEKTURA.md pkt 5.6):
/// plan_published / plan_updated / pr_new / reminder.
/// `user_id` = odbiorca; None = broadcast do wszystkich podłączonych.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WsEvent {
    pub event: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<Uuid>,
    pub data: Value,
}

impl WsEvent {
    pub fn new(event: &'static str, user_id: Option<Uuid>, data: Value) -> Self {
        Self {
            event: event.to_string(),
            user_id,
            data,
        }
    }
}

/// Wysyła zdarzenie do lokalnego broadcastu WS i — jeśli Redis dostępny —
/// publikuje je na kanale `dwuboj:events` (inne instancje API).
/// Redis niedostępny = degradacja: lokalny broadcast i tak działa.
pub fn publish_event(state: &AppState, event: WsEvent) {
    // Lokalnie: odbiorcy mogą nie istnieć — to nie błąd.
    let _ = state.events_tx.send(event.clone());
    if let Some(client) = &state.redis_client {
        let client = client.clone();
        let payload = match serde_json::to_string(&event) {
            Ok(p) => p,
            Err(e) => {
                tracing::error!(error = %e, "nie udało się zserializować zdarzenia WS");
                return;
            }
        };
        tokio::spawn(async move {
            let mut conn = match client.get_multiplexed_async_connection().await {
                Ok(c) => c,
                Err(e) => {
                    tracing::warn!(error = %e, "Redis niedostępny — zdarzenie WS tylko lokalnie");
                    return;
                }
            };
            let res: Result<(), redis::RedisError> = redis::cmd("PUBLISH")
                .arg("dwuboj:events")
                .arg(&payload)
                .query_async(&mut conn)
                .await;
            if let Err(e) = res {
                tracing::warn!(error = %e, "nie udało się opublikować zdarzenia w Redis");
            }
        });
    }
}

/// Zadanie w tle: subskrybuje kanał Redis i przekazuje zdarzenia z innych
/// instancji do lokalnego broadcastu. Bez Redisa — po prostu nie startuje.
pub async fn redis_subscriber_task(
    client: redis::Client,
    tx: tokio::sync::broadcast::Sender<WsEvent>,
) {
    let mut pubsub = match client.get_async_pubsub().await {
        Ok(p) => p,
        Err(e) => {
            tracing::warn!(error = %e, "nie udało się podłączyć subskrybenta Redis — WS działa lokalnie");
            return;
        }
    };
    if let Err(e) = pubsub.subscribe("dwuboj:events").await {
        tracing::warn!(error = %e, "nie udało się zasubskrybować kanału Redis");
        return;
    }
    tracing::info!("subskrybent Redis: kanał dwuboj:events");
    use futures_util::StreamExt;
    let mut stream = pubsub.on_message();
    while let Some(msg) = stream.next().await {
        let Ok(payload) = msg.get_payload::<String>() else {
            continue;
        };
        let Ok(event) = serde_json::from_str::<WsEvent>(&payload) else {
            continue;
        };
        let _ = tx.send(event);
    }
}

/// Zapis powiadomienia w DB (tabela notifications) — trafia też do WS.
pub async fn store_notification(
    pool: &PgPool,
    user_id: Uuid,
    notif_type: &str,
    title: &str,
    body: &str,
    data: Value,
) {
    let res = sqlx::query(
        "INSERT INTO notifications (user_id, type, title, body, data) VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(user_id)
    .bind(notif_type)
    .bind(title)
    .bind(body)
    .bind(data)
    .execute(pool)
    .await;
    if let Err(e) = res {
        tracing::error!(error = %e, "nie udało się zapisać powiadomienia");
    }
}

/// Audyt (ARCHITEKTURA.md pkt 6): zmiany planów i obecności.
pub async fn audit_log(
    pool: &PgPool,
    user_id: Option<Uuid>,
    action: &str,
    entity_type: &str,
    entity_id: Option<Uuid>,
    details: Value,
) {
    let res = sqlx::query(
        "INSERT INTO audit_log (user_id, action, entity_type, entity_id, details) VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(user_id)
    .bind(action)
    .bind(entity_type)
    .bind(entity_id)
    .bind(details)
    .execute(pool)
    .await;
    if let Err(e) = res {
        tracing::error!(error = %e, "nie udało się zapisać wpisu audytu");
    }
}

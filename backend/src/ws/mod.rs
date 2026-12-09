//! WebSocket GET /ws — autoryzacja tokenem (?token= lub nagłówek Authorization).
//! Zdarzenia: plan_published / plan_updated / pr_new / reminder.
//! Broadcast in-memory; Redis pub/sub dokłada zdarzenia z innych instancji,
//! ale jego brak nie psuje WS (degradacja, nie crash).
use crate::{AppState, auth::decode_claims};
use axum::{
    extract::{Query, State, WebSocketUpgrade, ws::Message},
    http::header,
    response::IntoResponse,
};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct WsQuery {
    token: Option<String>,
}

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    Query(query): Query<WsQuery>,
    headers: header::HeaderMap,
) -> impl IntoResponse {
    // Token z query (?token=) albo z nagłówka Authorization.
    let token = query.token.or_else(|| {
        headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer ").map(str::to_string))
    });
    let Some(token) = token else {
        return crate::error::ApiError::Unauthorized.into_response();
    };
    let Ok(claims) = decode_claims(&token, &state.config.jwt_secret) else {
        return crate::error::ApiError::Unauthorized.into_response();
    };
    let Ok(user_id) = Uuid::parse_str(&claims.sub) else {
        return crate::error::ApiError::Unauthorized.into_response();
    };

    ws.on_upgrade(move |socket| handle_socket(socket, state, user_id))
}

async fn handle_socket(socket: axum::extract::ws::WebSocket, state: AppState, user_id: Uuid) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.events_tx.subscribe();

    // Potwierdzenie połączenia.
    let hello = serde_json::json!({"event": "connected", "user_id": user_id});
    if sender
        .send(Message::Text(hello.to_string().into()))
        .await
        .is_err()
    {
        return;
    }

    loop {
        tokio::select! {
            // Zdarzenie z broadcastu — tylko dla tego użytkownika albo dla wszystkich.
            result = rx.recv() => {
                let Ok(event) = result else { break };
                if let Some(target) = event.user_id {
                    if target != user_id {
                        continue;
                    }
                }
                let Ok(payload) = serde_json::to_string(&event) else { continue };
                if sender.send(Message::Text(payload.into())).await.is_err() {
                    break;
                }
            }
            // Wiadomości od klienta: ping/pong/close; reszta ignorowana.
            msg = receiver.next() => {
                match msg {
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Ok(Message::Ping(data))) => {
                        if sender.send(Message::Pong(data)).await.is_err() {
                            break;
                        }
                    }
                    Some(Ok(_)) => {}
                    Some(Err(_)) => break,
                }
            }
        }
    }
}

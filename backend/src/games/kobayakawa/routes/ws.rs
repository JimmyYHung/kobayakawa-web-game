use crate::ws::hub::WsHub;
use axum::{
    extract::{Path, State, WebSocketUpgrade},
    response::Response,
};
use uuid::Uuid;

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    Path(room_id): Path<Uuid>,
    State(hub): State<WsHub>,
    // Player authentication would come from query param or header
    // For now, we'll extract from query
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Response {
    let player_id = params
        .get("player_id")
        .and_then(|s| Uuid::parse_str(s).ok())
        .unwrap_or(Uuid::nil());

    let _token = params.get("token").cloned();

    ws.on_upgrade(move |socket| async move {
        hub.connect(room_id, player_id, socket).await;
    })
}

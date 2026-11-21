use crate::ws::message::{ClientMessage, ServerMessage};
use axum::extract::ws::{Message, WebSocket};
use futures::{SinkExt, StreamExt};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{broadcast, mpsc, RwLock};
use tracing::{debug, error, info, warn};
use uuid::Uuid;

type Sender = mpsc::UnboundedSender<ServerMessage>;
type Receiver = mpsc::UnboundedReceiver<ServerMessage>;

#[derive(Clone)]
pub struct WsHub {
    // room_id -> (player_id -> sender)
    pub rooms: Arc<RwLock<HashMap<Uuid, HashMap<Uuid, Sender>>>>,
    // Global broadcast for room-level events
    room_broadcasts: Arc<RwLock<HashMap<Uuid, broadcast::Sender<ServerMessage>>>>,
}

impl WsHub {
    pub fn new() -> Self {
        Self {
            rooms: Arc::new(RwLock::new(HashMap::new())),
            room_broadcasts: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register a new WebSocket connection
    pub async fn connect(&self, room_id: Uuid, player_id: Uuid, ws: WebSocket) {
        let (tx, mut rx) = mpsc::unbounded_channel::<ServerMessage>();

        // Ensure room broadcast channel exists
        self.ensure_room_broadcast(room_id).await;

        // Register sender
        {
            let mut rooms = self.rooms.write().await;
            rooms
                .entry(room_id)
                .or_default()
                .insert(player_id, tx.clone());
        }

        info!("Player {} connected to room {}", player_id, room_id);

        // Split websocket
        let (mut ws_sender, mut ws_receiver) = ws.split();

        // Channel for pong messages
        let (tx_pong, mut rx_pong) = mpsc::unbounded_channel::<Message>();

        // Task 1: Single sender task that handles both hub messages and pong messages
        let sender_task = tokio::spawn(async move {
            loop {
                tokio::select! {
                    Some(msg) = rx.recv() => {
                        if let Ok(json) = serde_json::to_string(&msg) {
                            if ws_sender.send(Message::Text(json)).await.is_err() {
                                break;
                            }
                        }
                    }
                    Some(msg) = rx_pong.recv() => {
                        if ws_sender.send(msg).await.is_err() {
                            break;
                        }
                    }
                    else => break, // Both channels closed
                }
            }
        });

        // Task 2: Handle incoming messages from websocket
        let hub = self.clone();
        let handle_task = tokio::spawn(async move {
            while let Some(msg) = ws_receiver.next().await {
                match msg {
                    Ok(Message::Text(text)) => {
                        if let Ok(client_msg) = serde_json::from_str::<ClientMessage>(&text) {
                            hub.handle_client_message(room_id, player_id, client_msg)
                                .await;
                        } else {
                            warn!("Failed to parse client message: {}", text);
                        }
                    }
                    Ok(Message::Ping(data)) => {
                        if tx_pong.send(Message::Pong(data)).is_err() {
                            break;
                        }
                    }
                    Ok(Message::Close(_)) => {
                        break;
                    }
                    Err(e) => {
                        error!("WebSocket error: {}", e);
                        break;
                    }
                    _ => {}
                }
            }
        });

        // Wait for any task to complete
        tokio::select! {
            _ = sender_task => {},
            _ = handle_task => {},
        }

        // Cleanup on disconnect
        self.disconnect(room_id, player_id).await;
    }

    async fn ensure_room_broadcast(&self, room_id: Uuid) {
        let mut broadcasts = self.room_broadcasts.write().await;
        broadcasts
            .entry(room_id)
            .or_insert_with(|| broadcast::channel(100).0);
    }

    async fn handle_client_message(&self, room_id: Uuid, player_id: Uuid, msg: ClientMessage) {
        debug!(
            "Received message from {} in room {}: {:?}",
            player_id, room_id, msg
        );

        // This will be handled by the application layer
        // For now, just echo back as error (not implemented)
        if let Some(sender) = self.get_sender(room_id, player_id).await {
            let _ = sender.send(ServerMessage::Error {
                code: "NOT_IMPLEMENTED".to_string(),
                message: "Message handling not yet implemented".to_string(),
                request_id: None,
            });
        }
    }

    async fn get_sender(&self, room_id: Uuid, player_id: Uuid) -> Option<Sender> {
        let rooms = self.rooms.read().await;
        rooms.get(&room_id)?.get(&player_id).cloned()
    }

    /// Send a message to a specific player in a room
    pub async fn send_to_player(&self, room_id: Uuid, player_id: Uuid, msg: ServerMessage) -> bool {
        if let Some(sender) = self.get_sender(room_id, player_id).await {
            sender.send(msg).is_ok()
        } else {
            false
        }
    }

    /// Broadcast a message to all players in a room
    pub async fn broadcast_to_room(&self, room_id: Uuid, msg: ServerMessage) {
        // Send via direct channels
        let rooms = self.rooms.read().await;
        if let Some(players) = rooms.get(&room_id) {
            for sender in players.values() {
                let _ = sender.send(msg.clone());
            }
        }

        // Also send via broadcast channel
        let broadcasts = self.room_broadcasts.read().await;
        if let Some(tx) = broadcasts.get(&room_id) {
            let _ = tx.send(msg);
        }
    }

    /// Broadcast a message to all players in a room except one
    pub async fn broadcast_to_room_except(
        &self,
        room_id: Uuid,
        exclude_player: Uuid,
        msg: ServerMessage,
    ) {
        let rooms = self.rooms.read().await;
        if let Some(players) = rooms.get(&room_id) {
            for (player_id, sender) in players {
                if *player_id != exclude_player {
                    let _ = sender.send(msg.clone());
                }
            }
        }
    }

    /// Disconnect a player
    pub async fn disconnect(&self, room_id: Uuid, player_id: Uuid) {
        let mut rooms = self.rooms.write().await;
        if let Some(players) = rooms.get_mut(&room_id) {
            players.remove(&player_id);
            if players.is_empty() {
                rooms.remove(&room_id);
                // Also clean up broadcast channel
                let mut broadcasts = self.room_broadcasts.write().await;
                broadcasts.remove(&room_id);
            }
        }
        info!("Player {} disconnected from room {}", player_id, room_id);
    }

    /// Get connected player count in a room
    pub async fn player_count(&self, room_id: Uuid) -> usize {
        let rooms = self.rooms.read().await;
        rooms.get(&room_id).map(|p| p.len()).unwrap_or(0)
    }

    /// Check if player is connected
    pub async fn is_connected(&self, room_id: Uuid, player_id: Uuid) -> bool {
        let rooms = self.rooms.read().await;
        rooms
            .get(&room_id)
            .map(|p| p.contains_key(&player_id))
            .unwrap_or(false)
    }

    /// Get all connected player IDs in a room
    pub async fn connected_players(&self, room_id: Uuid) -> Vec<Uuid> {
        let rooms = self.rooms.read().await;
        rooms
            .get(&room_id)
            .map(|p| p.keys().cloned().collect())
            .unwrap_or_default()
    }
}

impl Default for WsHub {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ws::message::ServerMessage;

    #[tokio::test]
    async fn test_hub_broadcast() {
        let hub = WsHub::new();
        let room_id = Uuid::new_v4();
        let player1 = Uuid::new_v4();
        let player2 = Uuid::new_v4();

        // Simulate connections by directly adding senders
        let (tx1, mut rx1) = mpsc::unbounded_channel();
        let (tx2, mut rx2) = mpsc::unbounded_channel();

        {
            let mut rooms = hub.rooms.write().await;
            rooms.entry(room_id).or_default().insert(player1, tx1);
            rooms.entry(room_id).or_default().insert(player2, tx2);
        }

        // Broadcast
        hub.broadcast_to_room(room_id, ServerMessage::Pong).await;

        // Both should receive
        assert!(rx1.try_recv().is_ok());
        assert!(rx2.try_recv().is_ok());
    }

    #[tokio::test]
    async fn test_hub_send_to_player() {
        let hub = WsHub::new();
        let room_id = Uuid::new_v4();
        let player1 = Uuid::new_v4();
        let player2 = Uuid::new_v4();

        let (tx1, mut rx1) = mpsc::unbounded_channel();
        let (tx2, mut rx2) = mpsc::unbounded_channel();

        {
            let mut rooms = hub.rooms.write().await;
            rooms.entry(room_id).or_default().insert(player1, tx1);
            rooms.entry(room_id).or_default().insert(player2, tx2);
        }

        // Send to player1 only
        hub.send_to_player(room_id, player1, ServerMessage::Pong)
            .await;

        assert!(rx1.try_recv().is_ok());
        assert!(rx2.try_recv().is_err());
    }

    #[tokio::test]
    async fn test_hub_disconnect() {
        let hub = WsHub::new();
        let room_id = Uuid::new_v4();
        let player1 = Uuid::new_v4();

        let (tx1, _) = mpsc::unbounded_channel();

        {
            let mut rooms = hub.rooms.write().await;
            rooms.entry(room_id).or_default().insert(player1, tx1);
        }

        assert_eq!(hub.player_count(room_id).await, 1);

        hub.disconnect(room_id, player1).await;

        assert_eq!(hub.player_count(room_id).await, 0);
    }
}

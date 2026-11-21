use futures::{SinkExt, StreamExt};
use kobayakawa_web::ws::hub::WsHub;
use kobayakawa_web::ws::message::ServerMessage;
use tokio::sync::mpsc;
use uuid::Uuid;

#[tokio::test]
async fn test_ws_hub_broadcast() {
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

    hub.broadcast_to_room(room_id, ServerMessage::Pong).await;

    assert!(rx1.try_recv().is_ok());
    assert!(rx2.try_recv().is_ok());
}

#[tokio::test]
async fn test_ws_hub_send_to_player() {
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

    hub.send_to_player(room_id, player1, ServerMessage::Pong)
        .await;

    assert!(rx1.try_recv().is_ok());
    assert!(rx2.try_recv().is_err());
}

#[tokio::test]
async fn test_ws_hub_broadcast_except() {
    let hub = WsHub::new();
    let room_id = Uuid::new_v4();
    let player1 = Uuid::new_v4();
    let player2 = Uuid::new_v4();
    let player3 = Uuid::new_v4();

    let (tx1, mut rx1) = mpsc::unbounded_channel();
    let (tx2, mut rx2) = mpsc::unbounded_channel();
    let (tx3, mut rx3) = mpsc::unbounded_channel();

    {
        let mut rooms = hub.rooms.write().await;
        rooms.entry(room_id).or_default().insert(player1, tx1);
        rooms.entry(room_id).or_default().insert(player2, tx2);
        rooms.entry(room_id).or_default().insert(player3, tx3);
    }

    hub.broadcast_to_room_except(room_id, player2, ServerMessage::Pong)
        .await;

    assert!(rx1.try_recv().is_ok());
    assert!(rx2.try_recv().is_err()); // Excluded
    assert!(rx3.try_recv().is_ok());
}

#[tokio::test]
async fn test_ws_hub_disconnect() {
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

#[tokio::test]
async fn test_ws_hub_multiple_rooms() {
    let hub = WsHub::new();
    let room1 = Uuid::new_v4();
    let room2 = Uuid::new_v4();
    let player1 = Uuid::new_v4();
    let player2 = Uuid::new_v4();

    let (tx1, mut rx1) = mpsc::unbounded_channel();
    let (tx2, mut rx2) = mpsc::unbounded_channel();

    {
        let mut rooms = hub.rooms.write().await;
        rooms.entry(room1).or_default().insert(player1, tx1);
        rooms.entry(room2).or_default().insert(player2, tx2);
    }

    hub.broadcast_to_room(room1, ServerMessage::Pong).await;

    assert!(rx1.try_recv().is_ok());
    assert!(rx2.try_recv().is_err()); // Different room
}

#[tokio::test]
async fn test_ws_hub_connected_players() {
    let hub = WsHub::new();
    let room_id = Uuid::new_v4();
    let player1 = Uuid::new_v4();
    let player2 = Uuid::new_v4();

    let (tx1, _) = mpsc::unbounded_channel();
    let (tx2, _) = mpsc::unbounded_channel();

    {
        let mut rooms = hub.rooms.write().await;
        rooms.entry(room_id).or_default().insert(player1, tx1);
        rooms.entry(room_id).or_default().insert(player2, tx2);
    }

    let players = hub.connected_players(room_id).await;
    assert_eq!(players.len(), 2);
    assert!(players.contains(&player1));
    assert!(players.contains(&player2));

    assert!(hub.is_connected(room_id, player1).await);
    assert!(hub.is_connected(room_id, player2).await);
    assert!(!hub.is_connected(room_id, Uuid::new_v4()).await);
}

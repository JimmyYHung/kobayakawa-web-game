use kobayakawa_web::repositories::room_repository::RoomRepository;
use kobayakawa_web::services::persistence::PersistenceService;
use kobayakawa_web::services::room_service::RoomService;
use sqlx::SqlitePool;
use uuid::Uuid;

async fn setup_test_db() -> SqlitePool {
    let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    pool
}
#[tokio::test]
async fn test_create_and_join_room() {
    let pool = setup_test_db().await;
    let persistence = PersistenceService::new(pool.clone());
    let room_repo = RoomRepository::new(persistence.clone());
    let room_service = RoomService::new(room_repo, persistence);

    // Create room
    let (room, host_id, host_token) = room_service
        .create_room("Host".to_string(), 4)
        .await
        .unwrap();

    assert_eq!(room.max_players, 4);
    assert_eq!(room.host_player_id, Some(host_id));
    assert!(!host_token.is_empty());

    // Join room
    let (joined_room, player_id, seat, player_token) = room_service
        .join_room(&room.code, "Player2".to_string())
        .await
        .unwrap();

    assert_eq!(joined_room.id, room.id);
    assert_eq!(seat, 2);
    assert_ne!(player_id, host_id);
    assert!(!player_token.is_empty());

    // Verify player count
    let count = room_service
        .repository
        .count_players(room.id)
        .await
        .unwrap();
    assert_eq!(count, 2);
}

#[tokio::test]
async fn test_room_full() {
    let pool = setup_test_db().await;
    let persistence = PersistenceService::new(pool.clone());
    let room_repo = RoomRepository::new(persistence.clone());
    let room_service = RoomService::new(room_repo, persistence);

    let (room, _, _) = room_service
        .create_room("Host".to_string(), 3)
        .await
        .unwrap();

    // Join 2 more players (total 3 = max)
    room_service
        .join_room(&room.code, "Player2".to_string())
        .await
        .unwrap();
    room_service
        .join_room(&room.code, "Player3".to_string())
        .await
        .unwrap();

    // 4th player should fail
    let result = room_service
        .join_room(&room.code, "Player4".to_string())
        .await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_leave_room_host_transfer() {
    let pool = setup_test_db().await;
    let persistence = PersistenceService::new(pool.clone());
    let room_repo = RoomRepository::new(persistence.clone());
    let room_service = RoomService::new(room_repo, persistence);

    let (room, host_id, _) = room_service
        .create_room("Host".to_string(), 4)
        .await
        .unwrap();
    let (_, player2_id, _, _) = room_service
        .join_room(&room.code, "Player2".to_string())
        .await
        .unwrap();
    let (_, player3_id, _, _) = room_service
        .join_room(&room.code, "Player3".to_string())
        .await
        .unwrap();

    // Host leaves
    let new_host = room_service.leave_room(room.id, host_id).await.unwrap();

    // New host should be player2 (lowest seat)
    assert_eq!(new_host, Some(player2_id));

    // Verify room still exists
    let remaining_room = room_service.get_room(room.id).await.unwrap();
    assert!(remaining_room.is_some());
    assert_eq!(remaining_room.unwrap().host_player_id, Some(player2_id));
}

#[tokio::test]
async fn test_leave_room_last_player_deletes_room() {
    let pool = setup_test_db().await;
    let persistence = PersistenceService::new(pool.clone());
    let room_repo = RoomRepository::new(persistence.clone());
    let room_service = RoomService::new(room_repo, persistence);

    let (room, host_id, _) = room_service
        .create_room("Host".to_string(), 4)
        .await
        .unwrap();

    // Host leaves (only player)
    let new_host = room_service.leave_room(room.id, host_id).await.unwrap();

    assert_eq!(new_host, None);

    // Room should be deleted
    let remaining_room = room_service.get_room(room.id).await.unwrap();
    assert!(remaining_room.is_none());
}

#[tokio::test]
async fn test_set_ready() {
    let pool = setup_test_db().await;
    let persistence = PersistenceService::new(pool.clone());
    let room_repo = RoomRepository::new(persistence.clone());
    let room_service = RoomService::new(room_repo, persistence);

    let (room, host_id, _) = room_service
        .create_room("Host".to_string(), 4)
        .await
        .unwrap();
    let (_, player_id, _, _) = room_service
        .join_room(&room.code, "Player2".to_string())
        .await
        .unwrap();

    // Set ready
    room_service
        .set_ready(room.id, player_id, true)
        .await
        .unwrap();

    // Verify (would need to check player state)
}

#[tokio::test]
async fn test_start_game() {
    let pool = setup_test_db().await;
    let persistence = PersistenceService::new(pool.clone());
    let room_repo = RoomRepository::new(persistence.clone());
    let room_service = RoomService::new(room_repo, persistence);

    let (room, host_id, _) = room_service
        .create_room("Host".to_string(), 4)
        .await
        .unwrap();
    let (_, player2_id, _, _) = room_service
        .join_room(&room.code, "Player2".to_string())
        .await
        .unwrap();
    let (_, player3_id, _, _) = room_service
        .join_room(&room.code, "Player3".to_string())
        .await
        .unwrap();

    // Set all ready
    room_service
        .set_ready(room.id, host_id, true)
        .await
        .unwrap();
    room_service
        .set_ready(room.id, player2_id, true)
        .await
        .unwrap();
    room_service
        .set_ready(room.id, player3_id, true)
        .await
        .unwrap();

    // Start game
    let result = room_service.start_game(room.id, host_id).await;

    // Should succeed with 3 players
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_start_game_not_enough_players() {
    let pool = setup_test_db().await;
    let persistence = PersistenceService::new(pool.clone());
    let room_repo = RoomRepository::new(persistence.clone());
    let room_service = RoomService::new(room_repo, persistence);

    let (room, host_id, _) = room_service
        .create_room("Host".to_string(), 4)
        .await
        .unwrap();
    room_service
        .join_room(&room.code, "Player2".to_string())
        .await
        .unwrap();
    // Only 2 players

    let result = room_service.start_game(room.id, host_id).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_token_verification() {
    let pool = setup_test_db().await;
    let persistence = PersistenceService::new(pool.clone());
    let room_repo = RoomRepository::new(persistence.clone());
    let room_service = RoomService::new(room_repo, persistence);

    let token = room_service.generate_token();
    let hash = room_service.hash_token(&token).unwrap();

    assert!(room_service.verify_token(&token, &hash).unwrap());
    assert!(!room_service.verify_token("wrong_token", &hash).unwrap());
}

#[tokio::test]
async fn test_unique_room_code_generation() {
    let pool = setup_test_db().await;
    let persistence = PersistenceService::new(pool.clone());
    let room_repo = RoomRepository::new(persistence.clone());
    let room_service = RoomService::new(room_repo, persistence);

    let (room1, _, _) = room_service
        .create_room("Host1".to_string(), 4)
        .await
        .unwrap();
    let (room2, _, _) = room_service
        .create_room("Host2".to_string(), 4)
        .await
        .unwrap();

    assert_ne!(room1.code, room2.code);
    assert_eq!(room1.code.len(), 6);
    assert_eq!(room2.code.len(), 6);
}

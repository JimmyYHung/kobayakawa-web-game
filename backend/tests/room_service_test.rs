use kobayakawa_web::domain::room::RoomSettings;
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

async fn setup_service() -> (RoomService, SqlitePool) {
    let pool = setup_test_db().await;
    let persistence = PersistenceService::new(pool.clone());
    let repo = RoomRepository::new(persistence.clone());
    let service = RoomService::new(repo, persistence);
    (service, pool)
}

#[tokio::test]
async fn test_create_room_invalid_player_count() {
    let (service, _pool) = setup_service().await;

    // 少於 3 人
    let err = service
        .create_room("Host".to_string(), 2)
        .await
        .unwrap_err();
    assert!(matches!(
        err,
        kobayakawa_web::services::room_service::RoomServiceError::InvalidPlayerCount
    ));

    // 多於 6 人
    let err = service
        .create_room("Host".to_string(), 7)
        .await
        .unwrap_err();
    assert!(matches!(
        err,
        kobayakawa_web::services::room_service::RoomServiceError::InvalidPlayerCount
    ));
}

#[tokio::test]
async fn test_create_room_valid_counts() {
    let (service, _pool) = setup_service().await;

    for max_players in [3, 4, 5, 6] {
        let (room, _, _) = service
            .create_room("Host".to_string(), max_players)
            .await
            .unwrap();
        assert_eq!(room.max_players, max_players);
    }
}

#[tokio::test]
async fn test_join_nonexistent_room() {
    let (service, _pool) = setup_service().await;

    let err = service
        .join_room("NOPE01", "Player".to_string())
        .await
        .unwrap_err();
    assert!(matches!(
        err,
        kobayakawa_web::services::room_service::RoomServiceError::NotFound
    ));
}

#[tokio::test]
async fn test_join_full_room() {
    let (service, _pool) = setup_service().await;

    let (room, _, _) = service.create_room("Host".to_string(), 3).await.unwrap();

    // 加入兩名玩家，滿 3 人
    service
        .join_room(&room.code, "P2".to_string())
        .await
        .unwrap();
    service
        .join_room(&room.code, "P3".to_string())
        .await
        .unwrap();

    // 第 4 人應該 RoomFull
    let err = service
        .join_room(&room.code, "P4".to_string())
        .await
        .unwrap_err();
    assert!(matches!(
        err,
        kobayakawa_web::services::room_service::RoomServiceError::RoomFull
    ));
}

#[tokio::test]
async fn test_join_game_in_progress() {
    let (service, _pool) = setup_service().await;

    let (room, _, _) = service.create_room("Host".to_string(), 4).await.unwrap();

    // 手動將房間狀態設為 InProgress
    let mut r = service.get_room(room.id).await.unwrap().unwrap();
    r.status = kobayakawa_web::domain::room::RoomStatus::InProgress;
    service.repository.update(&r).await.unwrap();

    let err = service
        .join_room(&room.code, "P2".to_string())
        .await
        .unwrap_err();
    assert!(matches!(
        err,
        kobayakawa_web::services::room_service::RoomServiceError::GameInProgress
    ));
}

#[tokio::test]
async fn test_leave_room_host_transfer() {
    let (service, _pool) = setup_service().await;

    let (room, host_id, _) = service.create_room("Host".to_string(), 4).await.unwrap();
    let (_, p2_id, _, _) = service
        .join_room(&room.code, "P2".to_string())
        .await
        .unwrap();
    let (_, _, _, _) = service
        .join_room(&room.code, "P3".to_string())
        .await
        .unwrap();

    // Host 離開，應轉讓給座次最小的 P2
    let new_host = service.leave_room(room.id, host_id).await.unwrap().unwrap();
    assert_eq!(new_host, p2_id);

    let room = service.get_room(room.id).await.unwrap().unwrap();
    assert_eq!(room.host_player_id, Some(p2_id));
}

#[tokio::test]
async fn test_leave_room_last_player_deletes_room() {
    let (service, _pool) = setup_service().await;

    let (room, host_id, _) = service.create_room("Host".to_string(), 4).await.unwrap();

    // 最後一人離開，房間應被刪除
    let new_host = service.leave_room(room.id, host_id).await.unwrap();
    assert!(new_host.is_none());

    let room = service.get_room(room.id).await.unwrap();
    assert!(room.is_none());
}

#[tokio::test]
async fn test_leave_room_nonexistent() {
    let (service, _pool) = setup_service().await;

    let err = service
        .leave_room(Uuid::new_v4(), Uuid::new_v4())
        .await
        .unwrap_err();
    assert!(matches!(
        err,
        kobayakawa_web::services::room_service::RoomServiceError::NotFound
    ));
}

#[tokio::test]
async fn test_set_ready_nonexistent_room() {
    let (service, _pool) = setup_service().await;

    let err = service
        .set_ready(Uuid::new_v4(), Uuid::new_v4(), true)
        .await
        .unwrap_err();
    assert!(matches!(
        err,
        kobayakawa_web::services::room_service::RoomServiceError::NotFound
    ));
}

#[tokio::test]
async fn test_start_game_not_host() {
    let (service, _pool) = setup_service().await;

    let (room, _, _) = service.create_room("Host".to_string(), 4).await.unwrap();
    let non_host = Uuid::new_v4();

    let err = service.start_game(room.id, non_host).await.unwrap_err();
    assert!(matches!(
        err,
        kobayakawa_web::services::room_service::RoomServiceError::NotHost
    ));
}

#[tokio::test]
async fn test_start_game_not_enough_players() {
    let (service, _pool) = setup_service().await;

    let (room, host_id, _) = service.create_room("Host".to_string(), 4).await.unwrap();

    // 只有一人，不足 3 人
    let err = service.start_game(room.id, host_id).await.unwrap_err();
    assert!(matches!(
        err,
        kobayakawa_web::services::room_service::RoomServiceError::InvalidPlayerCount
    ));
}

#[tokio::test]
async fn test_start_game_not_all_ready() {
    let (service, _pool) = setup_service().await;

    let (room, host_id, _) = service.create_room("Host".to_string(), 3).await.unwrap();
    // 加入 P2、P3 但不設定 ready
    service
        .join_room(&room.code, "P2".to_string())
        .await
        .unwrap();
    service
        .join_room(&room.code, "P3".to_string())
        .await
        .unwrap();

    let err = service.start_game(room.id, host_id).await.unwrap_err();
    assert!(matches!(
        err,
        kobayakawa_web::services::room_service::RoomServiceError::InvalidPlayerCount
    ));
}

#[tokio::test]
async fn test_update_settings_not_host() {
    let (service, _pool) = setup_service().await;

    let (room, _, _) = service.create_room("Host".to_string(), 4).await.unwrap();
    let non_host = Uuid::new_v4();

    let err = service
        .update_settings(room.id, non_host, RoomSettings::default())
        .await
        .unwrap_err();
    assert!(matches!(
        err,
        kobayakawa_web::services::room_service::RoomServiceError::NotHost
    ));
}

#[tokio::test]
async fn test_update_settings_host() {
    let (service, _pool) = setup_service().await;

    let (room, host_id, _) = service.create_room("Host".to_string(), 4).await.unwrap();

    let settings = RoomSettings {
        keep_starting_player_on_no_bet: false,
        final_tiebreaker: kobayakawa_web::domain::room::FinalTiebreaker::Shared,
        ..Default::default()
    };

    let updated = service
        .update_settings(room.id, host_id, settings)
        .await
        .unwrap();
    assert!(!updated.settings.keep_starting_player_on_no_bet);
    assert_eq!(
        updated.settings.final_tiebreaker,
        kobayakawa_web::domain::room::FinalTiebreaker::Shared
    );
}

#[tokio::test]
async fn test_join_ai() {
    let (service, _pool) = setup_service().await;

    let (room, _, _) = service.create_room("Host".to_string(), 4).await.unwrap();

    let (_, ai_id, seat) = service.join_ai(&room.code, 1).await.unwrap();
    assert_ne!(ai_id, Uuid::nil());
    assert_eq!(seat, 2);

    let room = service.get_room(room.id).await.unwrap().unwrap();
    // AI 佔了一個座位，player_count 應為 2
    let count = service.repository.count_players(room.id).await.unwrap();
    assert_eq!(count, 2);
}

#[tokio::test]
async fn test_join_ai_room_full() {
    let (service, _pool) = setup_service().await;

    let (room, _, _) = service.create_room("Host".to_string(), 3).await.unwrap();
    service
        .join_room(&room.code, "P2".to_string())
        .await
        .unwrap();
    service
        .join_room(&room.code, "P3".to_string())
        .await
        .unwrap();

    let err = service.join_ai(&room.code, 0).await.unwrap_err();
    assert!(matches!(
        err,
        kobayakawa_web::services::room_service::RoomServiceError::RoomFull
    ));
}

#[tokio::test]
async fn test_token_verification() {
    let (service, _pool) = setup_service().await;

    let token = service.generate_token();
    let hash = service.hash_token(&token).unwrap();

    assert!(service.verify_token(&token, &hash).unwrap());
    assert!(!service.verify_token("wrong_token", &hash).unwrap());
}

#[tokio::test]
async fn test_unique_room_code_generation() {
    let (service, _pool) = setup_service().await;

    // 建立多個房間，確保 code 不重複
    let mut codes = std::collections::HashSet::new();
    for _ in 0..20 {
        let (room, _, _) = service.create_room("Host".to_string(), 4).await.unwrap();
        assert!(
            codes.insert(room.code.clone()),
            "duplicate room code: {}",
            room.code
        );
    }
}

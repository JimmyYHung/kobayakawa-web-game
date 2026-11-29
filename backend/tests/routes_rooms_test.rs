use axum::{
    body::Body,
    extract::Extension,
    http::{Method, Request, StatusCode},
    routing::{get, post},
    Router,
};
use kobayakawa_web::repositories::room_repository::RoomRepository;
use kobayakawa_web::routes::rooms::{
    create_room, get_room, get_room_by_code, join_ai_by_code, join_room, join_room_by_code,
    leave_room, set_ready, start_game, update_settings,
};
use kobayakawa_web::services::persistence::PersistenceService;
use kobayakawa_web::services::room_service::RoomService;
use serde_json::json;
use sqlx::SqlitePool;
use tower::ServiceExt;
use uuid::Uuid;

async fn setup_test_db() -> SqlitePool {
    let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    pool
}

async fn build_room_router(pool: SqlitePool) -> Router {
    let persistence = PersistenceService::new(pool.clone());
    let room_repo = RoomRepository::new(persistence.clone());
    let room_service = RoomService::new(room_repo, persistence);

    Router::new()
        .route("/api/rooms", post(create_room))
        .route("/api/rooms/:room_id", get(get_room))
        .route("/api/rooms/code/:code", get(get_room_by_code))
        .route("/api/rooms/:room_id/join", post(join_room))
        .route("/api/rooms/code/:code/join", post(join_room_by_code))
        .route("/api/rooms/code/:code/join-ai", post(join_ai_by_code))
        .route("/api/rooms/:room_id/leave", post(leave_room))
        .route("/api/rooms/:room_id/ready", post(set_ready))
        .route("/api/rooms/:room_id/start", post(start_game))
        .route("/api/rooms/:room_id/settings", post(update_settings))
        .with_state(room_service)
}

/// 建立帶有 Extension<Uuid> player_id 的請求。
fn player_request(
    uri: &str,
    method: Method,
    player_id: Uuid,
    body: Option<String>,
) -> Request<Body> {
    let mut builder = Request::builder().uri(uri).method(method);
    if body.is_some() {
        builder = builder.header("content-type", "application/json");
    }
    let body_str = body.unwrap_or_default();
    let mut req = builder.body(Body::from(body_str)).unwrap();
    req.extensions_mut().insert(player_id);
    req
}

async fn create_test_room(router: &Router, host_name: &str, max_players: u8) -> (Uuid, Uuid) {
    let body = json!({ "host_name": host_name, "max_players": max_players }).to_string();
    let req = Request::builder()
        .uri("/api/rooms")
        .method(Method::POST)
        .header("content-type", "application/json")
        .body(Body::from(body))
        .unwrap();
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    let room_id = value["room"]["id"]
        .as_str()
        .unwrap()
        .parse::<Uuid>()
        .unwrap();
    let player_id = value["player_id"]
        .as_str()
        .unwrap()
        .parse::<Uuid>()
        .unwrap();
    (room_id, player_id)
}

#[tokio::test]
async fn test_create_room() {
    let pool = setup_test_db().await;
    let router = build_room_router(pool).await;

    let (room_id, player_id) = create_test_room(&router, "Host", 4).await;
    assert_ne!(room_id, Uuid::nil());
    assert_ne!(player_id, Uuid::nil());
}

#[tokio::test]
async fn test_create_room_invalid_player_count() {
    let pool = setup_test_db().await;
    let router = build_room_router(pool).await;

    let body = json!({ "host_name": "Host", "max_players": 2 }).to_string();
    let req = Request::builder()
        .uri("/api/rooms")
        .method(Method::POST)
        .header("content-type", "application/json")
        .body(Body::from(body))
        .unwrap();
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_create_room_max_players_exceeds_six() {
    let pool = setup_test_db().await;
    let router = build_room_router(pool).await;

    let body = json!({ "host_name": "Host", "max_players": 7 }).to_string();
    let req = Request::builder()
        .uri("/api/rooms")
        .method(Method::POST)
        .header("content-type", "application/json")
        .body(Body::from(body))
        .unwrap();
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_get_room() {
    let pool = setup_test_db().await;
    let router = build_room_router(pool).await;

    let (room_id, _) = create_test_room(&router, "Host", 4).await;

    let req = Request::builder()
        .uri(format!("/api/rooms/{}", room_id))
        .method(Method::GET)
        .body(Body::empty())
        .unwrap();
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_get_room_not_found() {
    let pool = setup_test_db().await;
    let router = build_room_router(pool).await;

    let missing = Uuid::new_v4();
    let req = Request::builder()
        .uri(format!("/api/rooms/{}", missing))
        .method(Method::GET)
        .body(Body::empty())
        .unwrap();
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_get_room_by_code() {
    let pool = setup_test_db().await;
    let router = build_room_router(pool).await;

    let (room_id, _) = create_test_room(&router, "Host", 4).await;

    let res = router
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/rooms/{}", room_id))
                .method(Method::GET)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let code = value["code"].as_str().unwrap();

    let req = Request::builder()
        .uri(format!("/api/rooms/code/{}", code))
        .method(Method::GET)
        .body(Body::empty())
        .unwrap();
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_get_room_by_code_not_found() {
    let pool = setup_test_db().await;
    let router = build_room_router(pool).await;

    let req = Request::builder()
        .uri("/api/rooms/code/XXXXXX")
        .method(Method::GET)
        .body(Body::empty())
        .unwrap();
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_join_room() {
    let pool = setup_test_db().await;
    let router = build_room_router(pool).await;

    let (room_id, host_id) = create_test_room(&router, "Host", 4).await;

    let body = json!({ "player_name": "Player2" }).to_string();
    let req = Request::builder()
        .uri(format!("/api/rooms/{}/join", room_id))
        .method(Method::POST)
        .header("content-type", "application/json")
        .body(Body::from(body))
        .unwrap();
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_ne!(
        value["player_id"]
            .as_str()
            .unwrap()
            .parse::<Uuid>()
            .unwrap(),
        host_id
    );
    assert_eq!(value["seat"].as_u64().unwrap(), 2);
    assert!(!value["token"].as_str().unwrap().is_empty());
}

#[tokio::test]
async fn test_join_room_not_found() {
    let pool = setup_test_db().await;
    let router = build_room_router(pool).await;

    let missing = Uuid::new_v4();
    let body = json!({ "player_name": "Player2" }).to_string();
    let req = Request::builder()
        .uri(format!("/api/rooms/{}/join", missing))
        .method(Method::POST)
        .header("content-type", "application/json")
        .body(Body::from(body))
        .unwrap();
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_join_room_full() {
    let pool = setup_test_db().await;
    let router = build_room_router(pool).await;

    let (room_id, _) = create_test_room(&router, "Host", 3).await;
    // 加入 2 名玩家，滿 3 人
    for name in ["Player2", "Player3"] {
        let body = json!({ "player_name": name }).to_string();
        let req = Request::builder()
            .uri(format!("/api/rooms/{}/join", room_id))
            .method(Method::POST)
            .header("content-type", "application/json")
            .body(Body::from(body))
            .unwrap();
        let res = router.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }
    // 第 4 人應該被擋下
    let body = json!({ "player_name": "Player4" }).to_string();
    let req = Request::builder()
        .uri(format!("/api/rooms/{}/join", room_id))
        .method(Method::POST)
        .header("content-type", "application/json")
        .body(Body::from(body))
        .unwrap();
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CONFLICT);
}

#[tokio::test]
async fn test_leave_room() {
    let pool = setup_test_db().await;
    let router = build_room_router(pool).await;

    let (room_id, player_id) = create_test_room(&router, "Host", 4).await;

    let req = player_request(
        &format!("/api/rooms/{}/leave", room_id),
        Method::POST,
        player_id,
        None,
    );
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_leave_room_not_found() {
    let pool = setup_test_db().await;
    let router = build_room_router(pool).await;

    let missing_room = Uuid::new_v4();
    let player_id = Uuid::new_v4();
    let req = player_request(
        &format!("/api/rooms/{}/leave", missing_room),
        Method::POST,
        player_id,
        None,
    );
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_set_ready() {
    let pool = setup_test_db().await;
    let router = build_room_router(pool).await;

    let (room_id, player_id) = create_test_room(&router, "Host", 4).await;

    let body = Some(json!({ "ready": true }).to_string());
    let req = player_request(
        &format!("/api/rooms/{}/ready", room_id),
        Method::POST,
        player_id,
        body,
    );
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_set_ready_not_found() {
    let pool = setup_test_db().await;
    let router = build_room_router(pool).await;

    let missing_room = Uuid::new_v4();
    let player_id = Uuid::new_v4();
    let body = Some(json!({ "ready": true }).to_string());
    let req = player_request(
        &format!("/api/rooms/{}/ready", missing_room),
        Method::POST,
        player_id,
        body,
    );
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_start_game() {
    let pool = setup_test_db().await;
    let router = build_room_router(pool).await;

    let (room_id, host_id) = create_test_room(&router, "Host", 4).await;
    // 加入足夠玩家並設定 ready
    for name in ["Player2", "Player3"] {
        let body = json!({ "player_name": name }).to_string();
        let req = Request::builder()
            .uri(format!("/api/rooms/{}/join", room_id))
            .method(Method::POST)
            .header("content-type", "application/json")
            .body(Body::from(body))
            .unwrap();
        let res = router.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body_bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        let value: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
        let pid = value["player_id"]
            .as_str()
            .unwrap()
            .parse::<Uuid>()
            .unwrap();
        let ready_body = Some(json!({ "ready": true }).to_string());
        let ready_req = player_request(
            &format!("/api/rooms/{}/ready", room_id),
            Method::POST,
            pid,
            ready_body,
        );
        let res = router.clone().oneshot(ready_req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }

    let req = player_request(
        &format!("/api/rooms/{}/start", room_id),
        Method::POST,
        host_id,
        None,
    );
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_start_game_not_host() {
    let pool = setup_test_db().await;
    let router = build_room_router(pool).await;

    let (room_id, _host_id) = create_test_room(&router, "Host", 4).await;
    let non_host = Uuid::new_v4();

    let req = player_request(
        &format!("/api/rooms/{}/start", room_id),
        Method::POST,
        non_host,
        None,
    );
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn test_start_game_not_enough_players() {
    let pool = setup_test_db().await;
    let router = build_room_router(pool).await;

    let (room_id, host_id) = create_test_room(&router, "Host", 4).await;
    // 只有 1 人，不足 3 人無法開始

    let req = player_request(
        &format!("/api/rooms/{}/start", room_id),
        Method::POST,
        host_id,
        None,
    );
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_update_settings() {
    let pool = setup_test_db().await;
    let router = build_room_router(pool).await;

    let (room_id, host_id) = create_test_room(&router, "Host", 4).await;

    let body = Some(
        json!({
            "settings": {
                "keep_starting_player_on_no_bet": false,
                "final_tiebreaker": "shared",
                "adjust_pot_at_round_7": true
            }
        })
        .to_string(),
    );
    let req = player_request(
        &format!("/api/rooms/{}/settings", room_id),
        Method::POST,
        host_id,
        body,
    );
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_update_settings_not_host() {
    let pool = setup_test_db().await;
    let router = build_room_router(pool).await;

    let (room_id, _host_id) = create_test_room(&router, "Host", 4).await;
    let non_host = Uuid::new_v4();

    let body = Some(json!({ "settings": {} }).to_string());
    let req = player_request(
        &format!("/api/rooms/{}/settings", room_id),
        Method::POST,
        non_host,
        body,
    );
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn test_join_ai_by_code() {
    let pool = setup_test_db().await;
    let router = build_room_router(pool).await;

    let (room_id, _) = create_test_room(&router, "Host", 4).await;
    // 取得 code
    let res = router
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/rooms/{}", room_id))
                .method(Method::GET)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let code = value["code"].as_str().unwrap();

    let body = json!({ "strategy": 1 }).to_string();
    let req = Request::builder()
        .uri(format!("/api/rooms/code/{}/join-ai", code))
        .method(Method::POST)
        .header("content-type", "application/json")
        .body(Body::from(body))
        .unwrap();
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_join_room_by_code() {
    let pool = setup_test_db().await;
    let router = build_room_router(pool).await;

    let (room_id, _) = create_test_room(&router, "Host", 4).await;
    let res = router
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/rooms/{}", room_id))
                .method(Method::GET)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let code = value["code"].as_str().unwrap();

    let body = json!({ "player_name": "Player2" }).to_string();
    let req = Request::builder()
        .uri(format!("/api/rooms/code/{}/join-ai", code))
        .method(Method::POST)
        .header("content-type", "application/json")
        .body(Body::from(body))
        .unwrap();
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

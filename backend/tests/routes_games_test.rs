use axum::{
    body::Body,
    extract::Extension,
    http::{Method, Request, StatusCode},
    routing::{get, post},
    Router,
};
use kobayakawa_web::domain::action::{Action, Keep};
use kobayakawa_web::domain::player::{BetDecision, PlayerController};
use kobayakawa_web::repositories::{
    game_repository::GameRepository, room_repository::RoomRepository,
};
use kobayakawa_web::routes::games::{
    get_game_events, get_game_state, handle_action_timeout, handle_bet_timeout, process_action,
    process_bet, resolve_round, set_player_controller,
};
use kobayakawa_web::routes::rooms::{
    create_room, get_room, join_room, join_room_by_code, leave_room, set_ready, start_game,
    update_settings,
};
use kobayakawa_web::services::game_service::GameService;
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

async fn build_app(pool: SqlitePool) -> Router {
    let persistence = PersistenceService::new(pool.clone());
    let room_repo = RoomRepository::new(persistence.clone());
    let game_repo = GameRepository::new(persistence.clone());
    let room_service = RoomService::new(room_repo.clone(), persistence.clone());
    let game_service = GameService::new(
        game_repo,
        RoomRepository::new(persistence.clone()),
        persistence,
    );
    let room_service = room_service.with_game_service(game_service.clone());

    let room_router = Router::new()
        .route("/api/rooms", post(create_room))
        .route("/api/rooms/:room_id", get(get_room))
        .route("/api/rooms/:room_id/join", post(join_room))
        .route("/api/rooms/code/:code/join", post(join_room_by_code))
        .route("/api/rooms/:room_id/leave", post(leave_room))
        .route("/api/rooms/:room_id/ready", post(set_ready))
        .route("/api/rooms/:room_id/start", post(start_game))
        .route("/api/rooms/:room_id/settings", post(update_settings))
        .with_state(room_service);

    let game_router = Router::new()
        .route("/api/games/:game_id/action", post(process_action))
        .route("/api/games/:game_id/bet", post(process_bet))
        .route("/api/games/:game_id/resolve", post(resolve_round))
        .route("/api/games/:game_id/state", get(get_game_state))
        .route("/api/games/:game_id/events", get(get_game_events))
        .route(
            "/api/games/:game_id/action/timeout",
            post(handle_action_timeout),
        )
        .route("/api/games/:game_id/bet/timeout", post(handle_bet_timeout))
        .route(
            "/api/games/:game_id/controller",
            post(set_player_controller),
        )
        .with_state(game_service);

    room_router.merge(game_router)
}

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

/// 建立 3 人房間、所有人 ready、host 開始遊戲，回傳 (router, room_id, game_id, player_ids)。
async fn setup_started_game(router: &Router) -> (Router, Uuid, Uuid, Vec<Uuid>, Option<Uuid>) {
    let pool = setup_test_db().await;
    // 注意：這裡新開 pool 不會與 router 內部 pool 共享，無法取得同一 game_id。
    // 改為純透過 HTTP 流程：建立房間 -> 加入 -> ready -> start_game，從回傳取得 game_id。
    let app = router.clone();

    // 建立房間
    let body = json!({ "host_name": "Host", "max_players": 3 }).to_string();
    let req = Request::builder()
        .uri("/api/rooms")
        .method(Method::POST)
        .header("content-type", "application/json")
        .body(Body::from(body))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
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
    let host_id = value["player_id"]
        .as_str()
        .unwrap()
        .parse::<Uuid>()
        .unwrap();

    let mut player_ids = vec![host_id];

    // 加入 2 名玩家
    for name in ["Player2", "Player3"] {
        let body = json!({ "player_name": name }).to_string();
        let req = Request::builder()
            .uri(format!("/api/rooms/{}/join", room_id))
            .method(Method::POST)
            .header("content-type", "application/json")
            .body(Body::from(body))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body_bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        let value: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
        player_ids.push(
            value["player_id"]
                .as_str()
                .unwrap()
                .parse::<Uuid>()
                .unwrap(),
        );
    }

    // 所有玩家設定 ready
    for pid in &player_ids {
        let body = Some(json!({ "ready": true }).to_string());
        let req = player_request(
            &format!("/api/rooms/{}/ready", room_id),
            Method::POST,
            *pid,
            body,
        );
        let res = app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }

    // host 開始遊戲，回傳 game_id
    let req = player_request(
        &format!("/api/rooms/{}/start", room_id),
        Method::POST,
        player_ids[0],
        None,
    );
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    let game_id = value["game_id"].as_str().unwrap().parse::<Uuid>().unwrap();

    // 查詢 game state 取得實際的 current_actor（起始玩家是隨機的）
    let state_req = player_request(
        &format!("/api/games/{}/state", game_id),
        Method::GET,
        player_ids[0],
        None,
    );
    let state_res = app.clone().oneshot(state_req).await.unwrap();
    assert_eq!(state_res.status(), StatusCode::OK);
    let state_body = axum::body::to_bytes(state_res.into_body(), usize::MAX).await.unwrap();
    let state_value: serde_json::Value = serde_json::from_slice(&state_body).unwrap();
    let current_actor = state_value["current_actor"]
        .as_str()
        .and_then(|s| Uuid::parse_str(s).ok());

    (app, room_id, game_id, player_ids, current_actor)
}

#[tokio::test]
async fn test_process_action_draw_first_step() {
    let pool = setup_test_db().await;
    let app = build_app(pool).await;
    let (app, _room_id, game_id, player_ids, current_actor) = setup_started_game(&app).await;

    let actor = current_actor.unwrap_or(player_ids[0]);
    let body = Some(
        json!({
            "request_id": Uuid::new_v4(),
            "action": Action::draw_first_step()
        })
        .to_string(),
    );
    let req = player_request(
        &format!("/api/games/{}/action", game_id),
        Method::POST,
        actor,
        body,
    );
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_process_action_not_your_turn() {
    let pool = setup_test_db().await;
    let app = build_app(pool).await;
    let (app, _room_id, game_id, player_ids, current_actor) = setup_started_game(&app).await;

    // 找出不是 current_actor 的玩家
    let not_actor = player_ids
        .iter()
        .find(|pid| **pid != current_actor.unwrap_or(Uuid::nil()))
        .copied()
        .unwrap_or(player_ids[1]);
    let body = Some(
        json!({
            "request_id": Uuid::new_v4(),
            "action": Action::draw_first_step()
        })
        .to_string(),
    );
    let req = player_request(
        &format!("/api/games/{}/action", game_id),
        Method::POST,
        not_actor,
        body,
    );
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CONFLICT);
}

#[tokio::test]
async fn test_process_action_keep_then_bet() {
    let pool = setup_test_db().await;
    let app = build_app(pool).await;
    let (app, _room_id, game_id, player_ids, current_actor) = setup_started_game(&app).await;

    let actor = current_actor.unwrap_or(player_ids[0]);

    // Step 1: draw
    let body = Some(
        json!({
            "request_id": Uuid::new_v4(),
            "action": Action::draw_first_step()
        })
        .to_string(),
    );
    let req = player_request(
        &format!("/api/games/{}/action", game_id),
        Method::POST,
        actor,
        body.clone(),
    );
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    // Step 2: keep hand
    let body = Some(
        json!({
            "request_id": Uuid::new_v4(),
            "action": Action::draw_second_step(Keep::Hand)
        })
        .to_string(),
    );
    let req = player_request(
        &format!("/api/games/{}/action", game_id),
        Method::POST,
        actor,
        body,
    );
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    // 取得當前 bettor：查詢 game state
    let state_req = Request::builder()
        .uri(format!("/api/games/{}/state", game_id))
        .method(Method::GET)
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(state_req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    let current_bettor = value["current_bettor"]
        .as_str()
        .unwrap()
        .parse::<Uuid>()
        .unwrap();

    // 對當前 bettor 下注 pass
    let body = Some(
        json!({
            "request_id": Uuid::new_v4(),
            "decision": BetDecision::Pass
        })
        .to_string(),
    );
    let bet_req = player_request(
        &format!("/api/games/{}/bet", game_id),
        Method::POST,
        current_bettor,
        body,
    );
    let res = app.clone().oneshot(bet_req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_process_bet_not_your_turn() {
    let pool = setup_test_db().await;
    let app = build_app(pool).await;
    let (app, _room_id, game_id, player_ids, current_actor) = setup_started_game(&app).await;

    let actor = current_actor.unwrap_or(player_ids[0]);
    // 先完成 action 進入 betting
    let body = Some(
        json!({
            "request_id": Uuid::new_v4(),
            "action": Action::draw_first_step()
        })
        .to_string(),
    );
    let req = player_request(
        &format!("/api/games/{}/action", game_id),
        Method::POST,
        actor,
        body.clone(),
    );
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = Some(
        json!({
            "request_id": Uuid::new_v4(),
            "action": Action::draw_second_step(Keep::Hand)
        })
        .to_string(),
    );
    let req = player_request(
        &format!("/api/games/{}/action", game_id),
        Method::POST,
        actor,
        body,
    );
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    // 非當前 bettor 下注
    let not_bettor = player_ids[1];
    let body = Some(
        json!({
            "request_id": Uuid::new_v4(),
            "decision": BetDecision::Pass
        })
        .to_string(),
    );
    let req = player_request(
        &format!("/api/games/{}/bet", game_id),
        Method::POST,
        not_bettor,
        body,
    );
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CONFLICT);
}

#[tokio::test]
async fn test_get_game_state() {
    let pool = setup_test_db().await;
    let app = build_app(pool).await;
    let (app, _room_id, game_id, player_ids, current_actor) = setup_started_game(&app).await;

    let req = player_request(
        &format!("/api/games/{}/state", game_id),
        Method::GET,
        player_ids[0],
        None,
    );
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_get_game_state_not_found() {
    let pool = setup_test_db().await;
    let app = build_app(pool).await;

    let missing_game = Uuid::new_v4();
    let player_id = Uuid::new_v4();
    let req = player_request(
        &format!("/api/games/{}/state", missing_game),
        Method::GET,
        player_id,
        None,
    );
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_get_game_events() {
    let pool = setup_test_db().await;
    let app = build_app(pool).await;
    let (app, _room_id, game_id, player_ids, current_actor) = setup_started_game(&app).await;

    let req = player_request(
        &format!("/api/games/{}/events", game_id),
        Method::GET,
        player_ids[0],
        None,
    );
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_set_player_controller_to_ai() {
    let pool = setup_test_db().await;
    let app = build_app(pool).await;
    let (app, _room_id, game_id, player_ids, current_actor) = setup_started_game(&app).await;

    let body = Some(
        json!({
            "player_id": player_ids[1],
            "controller": PlayerController::Ai { strategy: 1 }
        })
        .to_string(),
    );
    let req = Request::builder()
        .uri(format!("/api/games/{}/controller", game_id))
        .method(Method::POST)
        .header("content-type", "application/json")
        .body(Body::from(body.unwrap()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_resolve_round() {
    let pool = setup_test_db().await;
    let app = build_app(pool).await;
    let (app, _room_id, game_id, player_ids, current_actor) = setup_started_game(&app).await;

    // 所有玩家完成動作
    for pid in &player_ids {
        let body = Some(
            json!({
                "request_id": Uuid::new_v4(),
                "action": Action::draw_first_step()
            })
            .to_string(),
        );
        let req = player_request(
            &format!("/api/games/{}/action", game_id),
            Method::POST,
            *pid,
            body.clone(),
        );
        let res = app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = Some(
            json!({
                "request_id": Uuid::new_v4(),
                "action": Action::draw_second_step(Keep::Hand)
            })
            .to_string(),
        );
        let req = player_request(
            &format!("/api/games/{}/action", game_id),
            Method::POST,
            *pid,
            body,
        );
        let res = app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }

    let req = Request::builder()
        .uri(format!("/api/games/{}/resolve", game_id))
        .method(Method::POST)
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_handle_action_timeout() {
    let pool = setup_test_db().await;
    let app = build_app(pool).await;
    let (app, _room_id, game_id, player_ids, current_actor) = setup_started_game(&app).await;

    let actor = current_actor.unwrap_or(player_ids[0]);
    let req = player_request(
        &format!("/api/games/{}/action/timeout", game_id),
        Method::POST,
        actor,
        None,
    );
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_handle_bet_timeout() {
    let pool = setup_test_db().await;
    let app = build_app(pool).await;
    let (app, _room_id, game_id, player_ids, current_actor) = setup_started_game(&app).await;

    // 先進入 betting 階段
    let actor = current_actor.unwrap_or(player_ids[0]);
    let body = Some(
        json!({
            "request_id": Uuid::new_v4(),
            "action": Action::draw_first_step()
        })
        .to_string(),
    );
    let req = player_request(
        &format!("/api/games/{}/action", game_id),
        Method::POST,
        actor,
        body.clone(),
    );
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = Some(
        json!({
            "request_id": Uuid::new_v4(),
            "action": Action::draw_second_step(Keep::Hand)
        })
        .to_string(),
    );
    let req = player_request(
        &format!("/api/games/{}/action", game_id),
        Method::POST,
        actor,
        body,
    );
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    // 取得當前 bettor
    let state_req = Request::builder()
        .uri(format!("/api/games/{}/state", game_id))
        .method(Method::GET)
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(state_req).await.unwrap();
    let body_bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    let current_bettor = value["current_bettor"]
        .as_str()
        .unwrap()
        .parse::<Uuid>()
        .unwrap();

    let req = player_request(
        &format!("/api/games/{}/bet/timeout", game_id),
        Method::POST,
        current_bettor,
        None,
    );
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_game_not_found() {
    let pool = setup_test_db().await;
    let app = build_app(pool).await;

    let missing_game = Uuid::new_v4();
    let player_id = Uuid::new_v4();
    let body = Some(
        json!({
            "request_id": Uuid::new_v4(),
            "action": Action::draw_first_step()
        })
        .to_string(),
    );
    let req = player_request(
        &format!("/api/games/{}/action", missing_game),
        Method::POST,
        player_id,
        body,
    );
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}

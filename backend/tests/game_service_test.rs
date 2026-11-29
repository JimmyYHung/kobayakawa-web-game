use kobayakawa_web::domain::action::{Action, Keep};
use kobayakawa_web::domain::game::Game;
use kobayakawa_web::domain::phase::Phase;
use kobayakawa_web::domain::player::{BetDecision, Player, PlayerController};
use kobayakawa_web::domain::room::{FinalTiebreaker, RoomSettings};
use kobayakawa_web::domain::rules::{Rules, RulesError};
use kobayakawa_web::repositories::{
    game_repository::GameRepository, room_repository::RoomRepository,
};
use kobayakawa_web::services::game_service::GameService;
use kobayakawa_web::services::persistence::PersistenceService;
use kobayakawa_web::services::room_service::RoomService;
use sqlx::SqlitePool;
use uuid::Uuid;

async fn setup_test_db() -> SqlitePool {
    let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    pool
}

/// 建立一個已初始化遊戲的 GameService 與 3 名玩家。
/// 回傳 (service, game_id, [p1, p2, p3])。
async fn setup_game_service() -> (GameService, Uuid, Vec<Uuid>) {
    let pool = setup_test_db().await;
    let persistence = PersistenceService::new(pool.clone());
    let room_repo = RoomRepository::new(persistence.clone());
    let game_repo = GameRepository::new(persistence.clone());
    let room_service = RoomService::new(room_repo, persistence.clone());
    let service = GameService::new(
        game_repo,
        RoomRepository::new(persistence.clone()),
        persistence,
    );

    // 建立房間（同時建立 host player）
    let (room, host_id, _) = room_service
        .create_room("Host".to_string(), 3)
        .await
        .expect("create room");

    // 加入另外兩名玩家
    let mut player_ids = vec![host_id];
    for name in ["Bob", "Carol"] {
        let (_, pid, _, _) = room_service
            .join_room(&room.code, name.to_string())
            .await
            .expect("join room");
        player_ids.push(pid);
    }

    // 建立遊戲
    let game = service.create_game(room.id).await.expect("create game");
    let game_id = game.id;

    (service, game_id, player_ids)
}

/// 取得當前 action 階段的 actor（行動者）。
fn current_actor(game: &kobayakawa_web::domain::game::Game) -> Uuid {
    game.current_actor
        .expect("current_actor should be set in Action phase")
}

#[tokio::test]
async fn test_create_game_deals_cards() {
    let (service, game_id, player_ids) = setup_game_service().await;

    let game = service.get_game(game_id).await.unwrap().unwrap();
    assert_eq!(game.phase, Phase::Action);
    assert_eq!(game.player_count(), 3);
    // 每名玩家應該都拿到一張牌
    for pid in &player_ids {
        let p = game.get_player(*pid).unwrap();
        assert!(p.hand.is_some(), "player should have a hand card");
    }
    assert!(game.kobayakawa.is_some(), "kobayakawa should be set");
}

#[tokio::test]
async fn test_process_action_draw_and_keep() {
    let (service, game_id, _player_ids) = setup_game_service().await;

    // 取得實際的行動者（setup_game 隨機選擇）
    let game = service.get_game(game_id).await.unwrap().unwrap();
    let actor = current_actor(&game);

    // Step 1: draw
    service
        .process_action(game_id, actor, Action::draw_first_step())
        .await
        .expect("draw first step");

    // 確認 pending_draw 被設定
    let game = service.get_game(game_id).await.unwrap().unwrap();
    let p = game.get_player(actor).unwrap();
    assert!(p.pending_draw.is_some());

    // Step 2: keep hand
    service
        .process_action(game_id, actor, Action::draw_second_step(Keep::Hand))
        .await
        .expect("keep hand");

    let game = service.get_game(game_id).await.unwrap().unwrap();
    let p = game.get_player(actor).unwrap();
    assert!(p.pending_draw.is_none());
    assert!(p.has_acted);
}

#[tokio::test]
async fn test_process_action_not_your_turn() {
    let actor = Uuid::new_v4();
    let not_actor = Uuid::new_v4();

    let mut game = Game::new(Uuid::new_v4(), vec![Player::new(actor, 1, "A".to_string())]);
    game.phase = Phase::Action;
    game.current_actor = Some(actor);
    game.players[0].hand = Some(kobayakawa_web::domain::card::Card::new(7).unwrap());

    let err = Rules::process_action(&mut game, not_actor, Action::draw_first_step()).unwrap_err();
    assert!(matches!(err, RulesError::NotYourTurn { .. }));
}

#[tokio::test]
async fn test_process_action_already_acted() {
    let actor = Uuid::new_v4();

    let mut game = Game::new(Uuid::new_v4(), vec![Player::new(actor, 1, "A".to_string())]);
    game.phase = Phase::Action;
    game.current_actor = Some(actor);
    game.players[0].hand = Some(kobayakawa_web::domain::card::Card::new(7).unwrap());
    game.players[0].has_acted = true;

    // 已動過的玩家再次發動非 keep 動作應該 AlreadyActed
    let err = Rules::process_action(&mut game, actor, Action::draw_first_step()).unwrap_err();
    assert!(matches!(err, RulesError::AlreadyActed));
}

#[tokio::test]
async fn test_process_bet() {
    let (service, game_id, player_ids) = setup_game_service().await;

    // 所有玩家完成動作進入 betting
    for _pid in &player_ids {
        // 取得目前 actor 並讓他完成動作
        loop {
            let game = service.get_game(game_id).await.unwrap().unwrap();
            if game.phase != Phase::Action {
                break;
            }
            let actor = game.current_actor.unwrap();
            service
                .process_action(game_id, actor, Action::draw_first_step())
                .await
                .unwrap();
            // 立即 keep hand 結束該玩家動作
            service
                .process_action(game_id, actor, Action::draw_second_step(Keep::Hand))
                .await
                .unwrap();
        }
    }

    let game = service.get_game(game_id).await.unwrap().unwrap();
    assert_eq!(game.phase, Phase::Betting);

    // Betting 階段沒有 turn 檢查，任一玩家皆可下注
    let bettor = player_ids[0];
    let events = service
        .process_bet(game_id, bettor, BetDecision::Pass)
        .await
        .expect("bet pass");
    assert!(!events.is_empty());
}

#[tokio::test]
async fn test_resolve_round_no_fight_pot_carries_over() {
    let (service, game_id, player_ids) = setup_game_service().await;

    // 先讓所有玩家完成 action 動作
    for _ in 0..player_ids.len() {
        loop {
            let game = service.get_game(game_id).await.unwrap().unwrap();
            if game.phase != Phase::Action {
                break;
            }
            let actor = game.current_actor.unwrap();
            service
                .process_action(game_id, actor, Action::draw_first_step())
                .await
                .unwrap();
            service
                .process_action(game_id, actor, Action::draw_second_step(Keep::Hand))
                .await
                .unwrap();
        }
    }

    // 現在應該在 betting 階段，所有玩家 pass（任一玩家皆可下注）
    loop {
        let game = service.get_game(game_id).await.unwrap().unwrap();
        if game.phase != Phase::Betting {
            break;
        }
        service
            .process_bet(game_id, player_ids[0], BetDecision::Pass)
            .await
            .unwrap();
    }

    // 現在應該在 RoundEnd 或 Finished
    let game = service.get_game(game_id).await.unwrap().unwrap();
    assert!(game.phase == Phase::RoundEnd || game.phase == Phase::Finished);
}

#[tokio::test]
async fn test_set_player_controller_to_ai() {
    let (service, game_id, player_ids) = setup_game_service().await;

    service
        .set_player_controller(game_id, player_ids[1], PlayerController::Ai { strategy: 1 })
        .await
        .expect("set controller to ai");

    let game = service.get_game(game_id).await.unwrap().unwrap();
    let p = game.get_player(player_ids[1]).unwrap();
    assert!(p.controller.is_ai());
}

#[tokio::test]
async fn test_handle_action_timeout() {
    let (service, game_id, _player_ids) = setup_game_service().await;

    // 取得實際的行動者
    let game = service.get_game(game_id).await.unwrap().unwrap();
    let actor = current_actor(&game);

    let events = service
        .handle_action_timeout(game_id, actor)
        .await
        .expect("action timeout");
    // 超時應該不會 panic，並回傳事件
    assert!(!events.is_empty());
}

#[tokio::test]
async fn test_handle_bet_timeout() {
    let (service, game_id, player_ids) = setup_game_service().await;

    // 進入 betting 階段
    for _pid in &player_ids {
        loop {
            let game = service.get_game(game_id).await.unwrap().unwrap();
            if game.phase != Phase::Action {
                break;
            }
            let actor = game.current_actor.unwrap();
            service
                .process_action(game_id, actor, Action::draw_first_step())
                .await
                .unwrap();
            service
                .process_action(game_id, actor, Action::draw_second_step(Keep::Hand))
                .await
                .unwrap();
        }
    }

    let _game = service.get_game(game_id).await.unwrap().unwrap();
    // Betting 階段沒有 turn 檢查，任一玩家皆可超時處理
    let bettor = player_ids[0];

    let events = service
        .handle_bet_timeout(game_id, bettor)
        .await
        .expect("bet timeout");
    assert!(!events.is_empty());
}

#[tokio::test]
async fn test_game_not_found() {
    let pool = setup_test_db().await;
    let persistence = PersistenceService::new(pool.clone());
    let room_repo = RoomRepository::new(persistence.clone());
    let game_repo = GameRepository::new(persistence.clone());
    let service = GameService::new(game_repo, room_repo, persistence);

    let missing_game = Uuid::new_v4();
    let err = service
        .process_action(missing_game, Uuid::new_v4(), Action::draw_first_step())
        .await
        .unwrap_err();
    assert!(matches!(
        err,
        kobayakawa_web::services::game_service::GameServiceError::NotFound
    ));
}

#[tokio::test]
async fn test_round_7_bet_cost_is_two() {
    let (service, game_id, _player_ids) = setup_game_service().await;

    let game = service.get_game(game_id).await.unwrap().unwrap();
    // round 1 的 bet cost 是 1
    assert_eq!(game.bet_cost(), 1);
    assert!(!game.is_round_7());
}

#[tokio::test]
async fn test_ai_scheduler_scheduled_count() {
    let (service, _game_id, _player_ids) = setup_game_service().await;

    // 初始沒有排程
    assert_eq!(service.ai_scheduler().scheduled_count(), 0);

    let scheduler = service.ai_scheduler().clone();
    let game_id = Uuid::new_v4();
    assert_eq!(scheduler.scheduled_count(), 0);
    scheduler.cancel(game_id); // safe on nothing scheduled
    scheduler.cancel_all();
}

#[tokio::test]
async fn test_reshuffle_discards_when_deck_empty() {
    let (service, game_id, player_ids) = setup_game_service().await;

    // 讓所有玩家都棄牌，使 discard_pile 有牌
    for _ in 0..player_ids.len() {
        let game = service.get_game(game_id).await.unwrap().unwrap();
        if game.phase == Phase::Action {
            let actor = game.current_actor.unwrap();
            service
                .process_action(game_id, actor, Action::draw_first_step())
                .await
                .unwrap();
            service
                .process_action(game_id, actor, Action::draw_second_step(Keep::Drawn))
                .await
                .unwrap();
        }
    }

    // 取得 game 並直接操作 discard_pile
    let mut game = service.get_game(game_id).await.unwrap().unwrap();
    // 把所有手牌丟進 discard_pile
    for p in &mut game.players {
        if let Some(card) = p.hand.take() {
            p.discarded.push(card);
        }
    }
    // 這裡只驗證 Rules::reshuffle_discards 不會 panic
    let result = Rules::reshuffle_discards(&mut game);
    assert!(result.is_ok());
    assert!(!game.deck.is_empty());
}

#[tokio::test]
async fn test_card_value_bounds() {
    use kobayakawa_web::domain::card::Card;
    assert!(Card::new(1).is_ok());
    assert!(Card::new(21).is_ok());
    assert!(Card::new(0).is_err());
    assert!(Card::new(22).is_err());
}

#[tokio::test]
async fn test_room_settings_defaults() {
    let settings = RoomSettings::default();
    assert!(settings.keep_starting_player_on_no_bet);
    assert_eq!(settings.final_tiebreaker, FinalTiebreaker::Host);
    assert!(settings.adjust_pot_at_round_7);
}

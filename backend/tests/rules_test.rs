use kobayakawa_web::domain::rules::Rules;
use kobayakawa_web::domain::{
    action::Action, card::Card, game::Game, phase::Phase, player::Player,
};
use uuid::Uuid;

fn create_test_game(player_count: usize) -> Game {
    let room_id = Uuid::new_v4();
    let players: Vec<Player> = (1..=player_count as u8)
        .map(|seat| Player::new(Uuid::new_v4(), seat, format!("Player{}", seat)))
        .collect();
    Game::new(room_id, players)
}

#[test]
fn test_deck_initialization() {
    let deck = Rules::create_shuffled_deck(Some(42));
    assert_eq!(deck.len(), Card::MAX_VALUE as usize);

    let values: Vec<u8> = deck.iter().map(|c| c.value()).collect();
    let mut sorted = values.clone();
    sorted.sort();
    assert_eq!(sorted, (1..=Card::MAX_VALUE).collect::<Vec<_>>());
}

#[test]
fn test_setup_game() {
    let mut game = create_test_game(3);
    let _events = Rules::setup_game(&mut game, Some(42));

    assert_eq!(game.phase, Phase::Action);
    assert_eq!(game.round, 1);
    assert_eq!(game.pot, 8);
    assert!(game.kobayakawa.is_some());
    assert_eq!(game.deck.len(), Card::MAX_VALUE as usize - 3 - 1); // 21 - 3 players - 1 kobayakawa
    assert!(game.starting_player.is_some());
    assert!(game.current_actor.is_some());

    for player in &game.players {
        assert!(player.hand.is_some());
        assert_eq!(player.coins, 4);
    }
}

#[test]
fn test_draw_and_discard_flow() {
    let mut game = create_test_game(3);
    Rules::setup_game(&mut game, Some(42));

    let player_id = game.current_actor.unwrap();

    // Step 1: Draw
    let _events = Rules::process_action(&mut game, player_id, Action::draw_first_step()).unwrap();
    let player = game.get_player(player_id).unwrap();
    assert!(player.pending_draw.is_some());
    assert!(!player.has_acted);

    // Step 2: Keep hand
    let _events = Rules::process_action(
        &mut game,
        player_id,
        Action::draw_second_step(kobayakawa_web::domain::action::Keep::Hand),
    )
    .unwrap();
    let player = game.get_player(player_id).unwrap();
    assert!(player.pending_draw.is_none());
    assert!(player.has_acted);
    assert_eq!(player.discarded.len(), 1);
}

#[test]
fn test_replace_kobayakawa() {
    let mut game = create_test_game(3);
    Rules::setup_game(&mut game, Some(42));

    let old_koba = game.kobayakawa.unwrap();
    let player_id = game.current_actor.unwrap();

    let _events = Rules::process_action(&mut game, player_id, Action::ReplaceKobayakawa).unwrap();
    let player = game.get_player(player_id).unwrap();
    assert!(player.has_acted);
    assert_ne!(game.kobayakawa.unwrap(), old_koba);
    assert_eq!(game.discard_pile.len(), 1);
}

#[test]
fn test_bet_fight() {
    let mut game = create_test_game(3);
    Rules::setup_game(&mut game, Some(42));

    // Advance to betting phase
    for _ in 0..3 {
        let player_id = game.current_actor.unwrap();
        Rules::process_action(&mut game, player_id, Action::draw_first_step()).unwrap();
        Rules::process_action(
            &mut game,
            player_id,
            Action::draw_second_step(kobayakawa_web::domain::action::Keep::Hand),
        )
        .unwrap();
    }

    assert_eq!(game.phase, Phase::Betting);

    let player_id = game.players[0].id;
    let _events = Rules::process_bet(
        &mut game,
        player_id,
        kobayakawa_web::domain::player::BetDecision::Fight,
    )
    .unwrap();
    let player = game.get_player(player_id).unwrap();
    assert_eq!(player.coins, 3); // 4 - 1
    assert_eq!(game.round_bets, 1);
    assert_eq!(
        player.bet,
        Some(kobayakawa_web::domain::player::BetDecision::Fight)
    );
}

#[test]
fn test_bet_pass() {
    let mut game = create_test_game(3);
    Rules::setup_game(&mut game, Some(42));

    // Advance to betting phase
    for _ in 0..3 {
        let player_id = game.current_actor.unwrap();
        Rules::process_action(&mut game, player_id, Action::draw_first_step()).unwrap();
        Rules::process_action(
            &mut game,
            player_id,
            Action::draw_second_step(kobayakawa_web::domain::action::Keep::Hand),
        )
        .unwrap();
    }

    let player_id = game.players[0].id;
    let _events = Rules::process_bet(
        &mut game,
        player_id,
        kobayakawa_web::domain::player::BetDecision::Pass,
    )
    .unwrap();
    let player = game.get_player(player_id).unwrap();
    assert_eq!(player.coins, 4); // unchanged
    assert_eq!(
        player.bet,
        Some(kobayakawa_web::domain::player::BetDecision::Pass)
    );
}

#[test]
fn test_resolve_round_winner() {
    let mut game = create_test_game(3);
    Rules::setup_game(&mut game, Some(42));

    // Set up specific hands
    // Player 1 (seat 1): hand=5, Player 2 (seat 2): hand=10, Player 3 (seat 3): hand=3
    // Kobayakawa = 7
    // Player 3 has min hand (3), gets +7 = 10
    // Player 2 has 10, Player 1 has 5
    // Winner: Player 2 or 3 (both 10), earlier seat wins -> Player 2

    game.players[0].hand = Some(Card::new(5).unwrap());
    game.players[1].hand = Some(Card::new(10).unwrap());
    game.players[2].hand = Some(Card::new(3).unwrap());
    game.kobayakawa = Some(Card::new(7).unwrap());
    game.phase = Phase::Betting;

    // All bet fight
    for player in &mut game.players {
        player.bet = Some(kobayakawa_web::domain::player::BetDecision::Fight);
        player.coins -= 1;
    }
    game.round_bets = 3;

    let _events = Rules::resolve_round(&mut game).unwrap();

    // Check winner is Player 2 (seat 2)
    assert_eq!(game.winner, Some(game.players[1].id));
    // Player 2: original 4 - 1 bet + 3 pot + 1 reward = 7
    assert_eq!(game.players[1].coins, 7);
}

#[test]
fn test_kobayakawa_bonus_to_lowest() {
    let mut game = create_test_game(3);
    Rules::setup_game(&mut game, Some(42));

    // Player 1: 8, Player 2: 5, Player 3: 12, Kobayakawa: 10
    // Min is 5 (Player 2), gets +10 = 15
    // Player 1: 8, Player 3: 12
    // Winner: Player 2 with 15

    game.players[0].hand = Some(Card::new(8).unwrap());
    game.players[1].hand = Some(Card::new(5).unwrap());
    game.players[2].hand = Some(Card::new(12).unwrap());
    game.kobayakawa = Some(Card::new(10).unwrap());
    game.phase = Phase::Betting;

    for player in &mut game.players {
        player.bet = Some(kobayakawa_web::domain::player::BetDecision::Fight);
        player.coins -= 1;
    }
    game.round_bets = 3;

    let _events = Rules::resolve_round(&mut game).unwrap();

    assert_eq!(game.winner, Some(game.players[1].id));
}

#[test]
fn test_round_7_double_cost_and_reward() {
    let mut game = create_test_game(3);
    Rules::setup_game(&mut game, Some(42));
    game.round = 7;

    assert_eq!(game.bet_cost(), 2);
    assert_eq!(game.round_reward(), 2);

    // Player with 1 coin can still bet in round 7
    game.players[0].coins = 1;
    assert!(game.players[0].can_bet(7));
}

#[test]
fn test_no_fight_pot_carries_over() {
    let mut game = create_test_game(3);
    Rules::setup_game(&mut game, Some(42));
    game.phase = Phase::Betting;

    for player in &mut game.players {
        player.bet = Some(kobayakawa_web::domain::player::BetDecision::Pass);
    }

    let pot_before = game.pot;
    let _events = Rules::resolve_round(&mut game).unwrap();

    assert_eq!(game.winner, None);
    assert_eq!(game.pot, pot_before); // Pot unchanged
}

#[test]
fn test_game_ends_after_round_7() {
    let mut game = create_test_game(3);
    Rules::setup_game(&mut game, Some(42));
    game.round = 7;
    game.phase = Phase::Betting;

    for player in &mut game.players {
        player.bet = Some(kobayakawa_web::domain::player::BetDecision::Fight);
        player.coins -= 2;
    }
    game.round_bets = 6;

    let _events = Rules::resolve_round(&mut game).unwrap();

    assert_eq!(game.phase, Phase::Finished);
    assert!(game.final_winner.is_some());
}

#[test]
fn test_reshuffle_discards() {
    let mut game = create_test_game(3);
    Rules::setup_game(&mut game, Some(42));

    // Empty the deck
    game.deck.clear();
    game.discard_pile.push(Card::new(1).unwrap());
    game.discard_pile.push(Card::new(2).unwrap());
    game.players[0].discarded.push(Card::new(3).unwrap());
    game.players[1].discarded.push(Card::new(4).unwrap());

    let result = Rules::reshuffle_discards(&mut game);
    assert!(result.is_ok());
    assert_eq!(game.deck.len(), 4);
    assert!(game.discard_pile.is_empty());
    assert!(game.players[0].discarded.is_empty());
    assert!(game.players[1].discarded.is_empty());
}

#[test]
fn test_action_timeout_handling() {
    let mut game = create_test_game(3);
    Rules::setup_game(&mut game, Some(42));

    let player_id = game.current_actor.unwrap();

    // Timeout without pending draw
    let _events = Rules::handle_action_timeout(&mut game, player_id).unwrap();
    let player = game.get_player(player_id).unwrap();
    assert!(player.has_acted);
}

#[test]
fn test_bet_timeout_handling() {
    let mut game = create_test_game(3);
    Rules::setup_game(&mut game, Some(42));

    // Advance to betting
    for _ in 0..3 {
        let player_id = game.current_actor.unwrap();
        Rules::process_action(&mut game, player_id, Action::draw_first_step()).unwrap();
        Rules::process_action(
            &mut game,
            player_id,
            Action::draw_second_step(kobayakawa_web::domain::action::Keep::Hand),
        )
        .unwrap();
    }

    let player_id = game.players[0].id;
    let _events = Rules::handle_bet_timeout(&mut game, player_id).unwrap();
    let player = game.get_player(player_id).unwrap();
    assert_eq!(
        player.bet,
        Some(kobayakawa_web::domain::player::BetDecision::Pass)
    );
}

#[test]
fn test_tiebreaker_earlier_seat_wins() {
    let mut game = create_test_game(3);
    Rules::setup_game(&mut game, Some(42));

    // Both Player 1 and Player 2 have effective value 10
    // Player 1 (seat 1): hand=10, Player 2 (seat 2): hand=3, Kobayakawa=7 -> Player 2 gets +7 = 10
    // Tie at 10, earlier seat (Player 1) wins

    game.players[0].hand = Some(Card::new(10).unwrap());
    game.players[1].hand = Some(Card::new(3).unwrap());
    game.players[2].hand = Some(Card::new(8).unwrap());
    game.kobayakawa = Some(Card::new(7).unwrap());
    game.phase = Phase::Betting;

    for player in &mut game.players {
        player.bet = Some(kobayakawa_web::domain::player::BetDecision::Fight);
        player.coins -= 1;
    }
    game.round_bets = 3;

    let _events = Rules::resolve_round(&mut game).unwrap();

    // Player 1 (seat 1) should win due to earlier seat
    assert_eq!(game.winner, Some(game.players[0].id));
}

#[test]
fn test_final_winner_determination() {
    let mut game = create_test_game(3);
    Rules::setup_game(&mut game, Some(42));

    // Set up final scores
    game.players[0].coins = 10;
    game.players[1].coins = 10; // Tie
    game.players[2].coins = 5;
    game.players[0].rounds_won = 2;
    game.players[1].rounds_won = 3; // Player 2 has more wins
    game.winner = Some(game.players[1].id); // Player 2 won last round

    let winner = Rules::determine_final_winner(&game);

    // Player 2 should win (more rounds won)
    assert_eq!(winner, Some(game.players[1].id));
}

#[test]
fn test_reveal_phase_transitions() {
    use kobayakawa_web::domain::player::BetDecision;

    let mut game = create_test_game(3);
    Rules::setup_game(&mut game, Some(42));

    // Set up hands
    game.players[0].hand = Some(Card::new(5).unwrap());
    game.players[1].hand = Some(Card::new(10).unwrap());
    game.players[2].hand = Some(Card::new(3).unwrap());
    game.kobayakawa = Some(Card::new(7).unwrap());

    // Move to betting phase and set bets
    game.phase = Phase::Betting;
    game.players[0].bet = Some(BetDecision::Fight);
    game.players[1].bet = Some(BetDecision::Pass);
    game.players[2].bet = Some(BetDecision::Fight);

    for player in &mut game.players {
        if player.bet == Some(BetDecision::Fight) {
            player.coins -= 1;
        }
    }
    game.round_bets = 2;

    // Resolve round should transition through Reveal phase
    let events = Rules::resolve_round(&mut game).unwrap();

    // Verify events include phase changes
    let phase_events: Vec<_> = events
        .iter()
        .filter(|e| e.event_type == "phase_changed")
        .collect();

    // Should have transitions: Betting -> Reveal -> Resolution -> RoundEnd
    assert!(phase_events.len() >= 3);

    // Verify cards_revealed event exists
    let reveal_event = events.iter().find(|e| e.event_type == "cards_revealed");
    assert!(reveal_event.is_some(), "Should have cards_revealed event");

    // resolve_round 會自動推進：非第 7 回合 → 下一回合 Action；第 7 回合 → Finished
    assert!(
        game.phase == Phase::Action || game.phase == Phase::Finished,
        "Game should be in Action (next round) or Finished phase after resolution, got {:?}",
        game.phase
    );
}

/// 揭露手牌時就必須標出贏家與可得金幣，且與結算結果一致。
#[test]
fn test_reveal_reports_winner_and_pot() {
    use kobayakawa_web::domain::player::BetDecision;

    let mut game = create_test_game(3);
    Rules::setup_game(&mut game, Some(42));

    game.players[0].hand = Some(Card::new(5).unwrap());
    game.players[1].hand = Some(Card::new(10).unwrap());
    game.players[2].hand = Some(Card::new(3).unwrap());
    game.kobayakawa = Some(Card::new(7).unwrap());

    game.phase = Phase::Betting;
    game.players[0].bet = Some(BetDecision::Fight);
    game.players[1].bet = Some(BetDecision::Pass);
    game.players[2].bet = Some(BetDecision::Fight);
    game.round_bets = 2;
    for player in &mut game.players {
        if player.bet == Some(BetDecision::Fight) {
            player.coins -= 1;
        }
    }

    let events = Rules::start_reveal(&mut game).unwrap();
    let payload = &events
        .iter()
        .find(|e| e.event_type == "cards_revealed")
        .expect("cards_revealed event")
        .payload;

    // 小早川 7 加分給最小手牌 3 → 座位 3 贏；本回合下注 2 + 回合獎勵 1 = 3
    assert_eq!(payload["winner_seat"], 3);
    assert_eq!(payload["winner"], game.players[2].id.to_string());
    assert_eq!(payload["pot_awarded"], 3);

    // 揭露階段尚未發獎，金幣不變
    assert_eq!(game.players[2].coins, 3);

    let resolved = Rules::continue_from_reveal(&mut game).unwrap();
    let resolution = resolved
        .iter()
        .find(|e| e.event_type == "round_resolved")
        .expect("round_resolved event");
    assert_eq!(resolution.payload["winner_seat"], payload["winner_seat"]);
    assert_eq!(resolution.payload["pot_awarded"], payload["pot_awarded"]);
    assert_eq!(game.players[2].coins, 6);
}

/// 驗證 21 張牌組完整跑完 7 回合不會索引越界或狀態卡死。
#[test]
fn test_full_game_21_cards_no_out_of_bounds() {
    use kobayakawa_web::domain::action::Keep;
    use kobayakawa_web::domain::player::BetDecision;

    let mut game = create_test_game(6);
    Rules::setup_game(&mut game, Some(42));

    // 初始牌組 21 張，發 6 張手牌 + 1 張小早川 = 剩 14 張
    assert_eq!(game.deck.len(), Card::MAX_VALUE as usize - 6 - 1);

    for round in 1..=7 {
        assert_eq!(game.round, round);
        assert_eq!(
            game.phase,
            Phase::Action,
            "round {round} should start in Action"
        );
        assert!(
            !game.deck.is_empty(),
            "deck should not be empty at round {round}"
        );

        // Action 階段：每個玩家抽牌並保留原手牌
        for _ in 0..game.players.len() {
            let actor = game.current_actor.expect("current_actor in Action");
            Rules::process_action(&mut game, actor, Action::draw_first_step()).unwrap();
            Rules::process_action(&mut game, actor, Action::draw_second_step(Keep::Hand)).unwrap();
        }
        assert_eq!(
            game.phase,
            Phase::Betting,
            "round {round} should reach Betting"
        );

        // Betting 階段：全部參戰（金幣不足則棄權）
        let cost = game.bet_cost();
        for player in &mut game.players {
            if player.coins >= cost {
                player.bet = Some(BetDecision::Fight);
                player.coins -= cost;
            } else {
                player.bet = Some(BetDecision::Pass);
            }
        }
        game.round_bets = game
            .players
            .iter()
            .filter(|p| p.bet == Some(BetDecision::Fight))
            .count() as u8
            * cost;

        // 結算：resolve_round 會自動推進到下一回合 Action 或 Finished
        Rules::resolve_round(&mut game).unwrap();

        if round < 7 {
            assert_eq!(
                game.phase,
                Phase::Action,
                "round {round} should auto-advance to next round Action"
            );
        }
    }

    assert_eq!(game.phase, Phase::Finished);
    assert!(game.final_winner.is_some());
}

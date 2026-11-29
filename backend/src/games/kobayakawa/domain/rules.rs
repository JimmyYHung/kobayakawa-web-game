use crate::domain::action::{Action, Keep};
use crate::domain::card::Card;
use crate::domain::event::event_types;
use crate::domain::event::GameEvent;
use crate::domain::game::Game;
use crate::domain::phase::Phase;
use crate::domain::player::BetDecision;
use rand::seq::SliceRandom;
use rand::Rng;
use rand::SeedableRng;
use rand_chacha::ChaCha20Rng;
use serde_json::json;
use std::cmp::Reverse;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum RulesError {
    #[error("Invalid phase for action: expected {expected:?}, got {actual:?}")]
    InvalidPhase { expected: Phase, actual: Phase },
    #[error("Not your turn: expected player {expected}, got {actual}")]
    NotYourTurn { expected: Uuid, actual: Uuid },
    #[error("Player has already acted this round")]
    AlreadyActed,
    #[error("No cards left in deck and no cards to reshuffle")]
    DeckEmpty,
    #[error("Invalid action for current state: {0}")]
    InvalidAction(String),
    #[error("Insufficient coins: need {needed}, have {have}")]
    InsufficientCoins { needed: u8, have: u8 },
    #[error("Player not found")]
    PlayerNotFound,
    #[error("Game not in progress")]
    GameNotInProgress,
    #[error("Invalid bet decision")]
    InvalidBetDecision,
    #[error("Pending draw not resolved")]
    PendingDrawNotResolved,
    #[error("Cannot replace kobayakawa: no cards in deck")]
    NoCardsForKobayakawa,
}

/// Result type for rules operations
pub type RulesResult<T> = Result<T, RulesError>;

/// Game rules engine - pure functions for game logic
pub struct Rules;

impl Rules {
    /// Create a new shuffled deck using the provided seed for reproducibility
    pub fn create_shuffled_deck(seed: Option<u64>) -> Vec<Card> {
        let mut deck = Card::all_cards();
        if let Some(seed) = seed {
            let mut rng = ChaCha20Rng::seed_from_u64(seed);
            deck.shuffle(&mut rng);
        } else {
            let mut rng = rand::thread_rng();
            deck.shuffle(&mut rng);
        }
        deck
    }

    /// Initialize game: deal cards, set kobayakawa, set starting player
    pub fn setup_game(game: &mut Game, seed: Option<u64>) -> Vec<GameEvent> {
        let mut events = Vec::new();

        // Shuffle deck
        game.deck = Self::create_shuffled_deck(seed);

        // Deal 1 card to each player
        for player in &mut game.players {
            if let Some(card) = game.deck.pop() {
                player.hand = Some(card);
                events.push(GameEvent::new(
                    game.id,
                    game.round,
                    Phase::Setup,
                    event_types::CARD_DRAWN.to_string(),
                    json!({"player_id": player.id, "card": card.value(), "visible_to": player.id}),
                ));
            }
        }

        // Reveal kobayakawa
        if let Some(kobayakawa) = game.deck.pop() {
            game.kobayakawa = Some(kobayakawa);
            events.push(GameEvent::new(
                game.id,
                game.round,
                Phase::Setup,
                event_types::KOBAYAKAWA_REPLACED.to_string(),
                json!({"kobayakawa": kobayakawa.value()}),
            ));
        }

        // Initialize player coins (only round 1)
        if game.round == 1 {
            for player in &mut game.players {
                player.coins = 4;
            }
            game.pot = 8;
        }

        // Set starting player (random if not set)
        if game.starting_player.is_none() && !game.players.is_empty() {
            let starting_idx = if let Some(seed) = seed {
                let mut rng = ChaCha20Rng::seed_from_u64(seed + 1000);
                rng.gen_range(0..game.players.len())
            } else {
                rand::thread_rng().gen_range(0..game.players.len())
            };
            game.starting_player = Some(game.players[starting_idx].id);
        }

        // Set current actor to starting player
        game.current_actor = game.starting_player;
        game.phase = Phase::Action;

        // Reset player round state
        for player in &mut game.players {
            player.reset_for_round();
        }

        events.push(GameEvent::new(
            game.id,
            game.round,
            Phase::Action,
            event_types::PHASE_CHANGED.to_string(),
            json!({"phase": "action", "starting_player": game.starting_player, "current_actor": game.current_actor}),
        ));

        events.push(GameEvent::new(
            game.id,
            game.round,
            Phase::Action,
            event_types::TURN_CHANGED.to_string(),
            json!({"current_actor": game.current_actor}),
        ));

        events
    }

    /// Process an action during the Action phase
    pub fn process_action(
        game: &mut Game,
        player_id: Uuid,
        action: Action,
    ) -> RulesResult<Vec<GameEvent>> {
        // Validate phase
        if game.phase != Phase::Action {
            return Err(RulesError::InvalidPhase {
                expected: Phase::Action,
                actual: game.phase,
            });
        }

        // Validate turn
        if game.current_actor != Some(player_id) {
            return Err(RulesError::NotYourTurn {
                expected: game.current_actor.unwrap_or(Uuid::nil()),
                actual: player_id,
            });
        }

        // Check if player already acted (unless resolving pending draw)
        let has_acted = game
            .players
            .iter()
            .find(|p| p.id == player_id)
            .map(|p| p.has_acted)
            .unwrap_or(false);

        if has_acted && !matches!(action, Action::DrawAndDiscard { keep: Some(_) }) {
            return Err(RulesError::AlreadyActed);
        }

        match action {
            Action::DrawAndDiscard { keep: None } => {
                // First step: draw a card
                Self::draw_card_step(game, player_id)
            }
            Action::DrawAndDiscard { keep: Some(keep) } => {
                // Second step: choose which card to keep
                Self::resolve_draw_step(game, player_id, keep)
            }
            Action::ReplaceKobayakawa => Self::replace_kobayakawa_step(game, player_id),
        }
    }

    fn draw_card_step(game: &mut Game, player_id: Uuid) -> RulesResult<Vec<GameEvent>> {
        // Ensure deck has cards (reshuffle if needed)
        if game.deck.is_empty() {
            Self::reshuffle_discards(game)?;
        }

        if game.deck.is_empty() {
            return Err(RulesError::DeckEmpty);
        }

        // Extract values before mutable borrow
        let game_id = game.id;
        let game_round = game.round;
        let current_actor = game.current_actor;

        let drawn_card = game.deck.pop().unwrap();

        let player = game
            .get_player_mut(player_id)
            .ok_or(RulesError::PlayerNotFound)?;
        player.pending_draw = Some(drawn_card);

        let player_id_clone = player.id;
        let drawn_card_value = drawn_card.value();

        let events = vec![
            GameEvent::new(
                game_id,
                game_round,
                Phase::Action,
                event_types::CARD_DRAWN.to_string(),
                json!({"player_id": player_id_clone, "card": drawn_card_value, "visible_to": player_id_clone}),
            ),
            GameEvent::new(
                game_id,
                game_round,
                Phase::Action,
                event_types::TURN_CHANGED.to_string(),
                json!({"current_actor": current_actor, "pending_draw": true, "player_id": player_id_clone}),
            ),
        ];

        Ok(events)
    }

    fn resolve_draw_step(
        game: &mut Game,
        player_id: Uuid,
        keep: Keep,
    ) -> RulesResult<Vec<GameEvent>> {
        // Extract values before mutable borrow
        let game_id = game.id;
        let game_round = game.round;

        let player = game
            .get_player_mut(player_id)
            .ok_or(RulesError::PlayerNotFound)?;
        let drawn_card = player
            .pending_draw
            .take()
            .ok_or(RulesError::PendingDrawNotResolved)?;

        let (kept_card, discarded_card) = match keep {
            Keep::Hand => {
                // Keep original hand, discard drawn card
                (player.hand.unwrap(), drawn_card)
            }
            Keep::Drawn => {
                // Keep drawn card, discard original hand
                (drawn_card, player.hand.unwrap())
            }
        };

        player.hand = Some(kept_card);
        player.discarded.push(discarded_card);
        player.has_acted = true;

        let kept_card_value = kept_card.value();
        let discarded_card_value = discarded_card.value();
        let player_id_clone = player.id;

        let mut events = vec![GameEvent::new(
            game_id,
            game_round,
            Phase::Action,
            event_types::CARD_DISCARDED.to_string(),
            json!({"player_id": player_id_clone, "discarded_card": discarded_card_value, "kept_card": kept_card_value}),
        )];

        // Move to next player
        Self::advance_to_next_actor(game, &mut events)?;

        Ok(events)
    }

    fn replace_kobayakawa_step(game: &mut Game, player_id: Uuid) -> RulesResult<Vec<GameEvent>> {
        // Extract values before mutable borrow
        let game_id = game.id;
        let game_round = game.round;

        // Ensure deck has cards (check before getting player mut)
        if game.deck.is_empty() {
            Self::reshuffle_discards(game)?;
        }

        if game.deck.is_empty() {
            return Err(RulesError::NoCardsForKobayakawa);
        }

        // Get the cards we need before getting player mut
        let old_kobayakawa = game.kobayakawa;
        let new_kobayakawa = game.deck.pop().unwrap();

        // Get player and mark as acted
        {
            let player = game
                .get_player_mut(player_id)
                .ok_or(RulesError::PlayerNotFound)?;
            player.has_acted = true;
        }

        // Now mutate game fields (player borrow dropped)
        if let Some(old) = old_kobayakawa {
            game.discard_pile.push(old);
        }
        game.kobayakawa = Some(new_kobayakawa);

        let old_kobayakawa_value = old_kobayakawa.map(|c| c.value());
        let new_kobayakawa_value = new_kobayakawa.value();

        let mut events = vec![GameEvent::new(
            game_id,
            game_round,
            Phase::Action,
            event_types::KOBAYAKAWA_REPLACED.to_string(),
            json!({"old_kobayakawa": old_kobayakawa_value, "new_kobayakawa": new_kobayakawa_value}),
        )];

        // Move to next player
        Self::advance_to_next_actor(game, &mut events)?;

        Ok(events)
    }

    fn advance_to_next_actor(game: &mut Game, events: &mut Vec<GameEvent>) -> RulesResult<()> {
        let player_count = game.players.len();
        let mut next_seat = game
            .current_actor
            .and_then(|id| game.get_player(id))
            .map(|p| p.seat)
            .unwrap_or(1);

        // Find next player who hasn't acted
        let mut checked = 0;
        while checked < player_count {
            next_seat = game.next_seat(next_seat);
            if let Some(next_player) = game.get_player_by_seat(next_seat) {
                if !next_player.has_acted {
                    game.current_actor = Some(next_player.id);
                    events.push(GameEvent::new(
                        game.id,
                        game.round,
                        Phase::Action,
                        event_types::TURN_CHANGED.to_string(),
                        json!({"current_actor": game.current_actor}),
                    ));
                    return Ok(());
                }
            }
            checked += 1;
        }

        // All players have acted, move to betting phase
        game.phase = Phase::Betting;
        game.current_actor = None;
        for player in &mut game.players {
            player.bet = None;
        }

        // Set current_bettor to starting player for betting order
        // If starting_player is None, use the first player by seat
        game.current_bettor = game
            .starting_player
            .or_else(|| game.players.iter().min_by_key(|p| p.seat).map(|p| p.id));

        events.push(GameEvent::new(
            game.id,
            game.round,
            Phase::Betting,
            event_types::PHASE_CHANGED.to_string(),
            json!({"phase": "betting", "current_bettor": game.current_bettor}),
        ));

        Ok(())
    }

    /// Reshuffle discard piles back into deck
    pub fn reshuffle_discards(game: &mut Game) -> RulesResult<()> {
        // Collect all discarded cards
        let mut all_discards = Vec::new();
        all_discards.append(&mut game.discard_pile);
        for player in &mut game.players {
            all_discards.append(&mut player.discarded);
        }

        if all_discards.is_empty() {
            return Err(RulesError::DeckEmpty);
        }

        // Shuffle and set as new deck
        let mut rng = rand::thread_rng();
        all_discards.shuffle(&mut rng);
        game.deck = all_discards;

        Ok(())
    }

    /// Process a bet decision during the Betting phase
    pub fn process_bet(
        game: &mut Game,
        player_id: Uuid,
        decision: BetDecision,
    ) -> RulesResult<Vec<GameEvent>> {
        if game.phase != Phase::Betting {
            return Err(RulesError::InvalidPhase {
                expected: Phase::Betting,
                actual: game.phase,
            });
        }

        let cost = game.bet_cost();
        let is_round_7 = game.is_round_7();

        // Handle bet with scoped borrows
        let mut actual_cost = 0;
        {
            let player = game
                .get_player_mut(player_id)
                .ok_or(RulesError::PlayerNotFound)?;

            match decision {
                BetDecision::Fight => {
                    if player.coins < cost && !(is_round_7 && player.coins == 1 && cost == 2) {
                        return Err(RulesError::InsufficientCoins {
                            needed: cost,
                            have: player.coins,
                        });
                    }
                    // Handle round 7 with only 1 coin
                    actual_cost = if is_round_7 && player.coins == 1 {
                        1
                    } else {
                        cost
                    };
                    player.coins -= actual_cost;
                    player.bet = Some(BetDecision::Fight);
                }
                BetDecision::Pass => {
                    player.bet = Some(BetDecision::Pass);
                }
            }
        }

        // Now we can mutate game fields
        if let BetDecision::Fight = decision {
            game.round_bets += actual_cost;
        }

        let events = vec![GameEvent::new(
            game.id,
            game.round,
            Phase::Betting,
            event_types::BET_SUBMITTED.to_string(),
            json!({"player_id": player_id, "decision": decision}),
        )];

        // Check if all players have bet
        if game.players.iter().all(|p| p.bet.is_some()) {
            game.current_bettor = None;
            let all_bets_event = GameEvent::new(
                game.id,
                game.round,
                Phase::Betting,
                event_types::ALL_BETS_SUBMITTED.to_string(),
                json!({}),
            );

            // All players have bet, automatically start reveal phase (not full resolution)
            let mut all_events = [events, vec![all_bets_event]].concat();
            let reveal_events = Self::start_reveal(game)?;
            all_events.extend(reveal_events);

            return Ok(all_events);
        }

        // Move to next bettor who hasn't bet yet
        let mut events_with_turn = events;
        Self::advance_to_next_bettor(game, &mut events_with_turn)?;

        Ok(events_with_turn)
    }

    fn advance_to_next_bettor(game: &mut Game, events: &mut Vec<GameEvent>) -> RulesResult<()> {
        let player_count = game.players.len();
        let mut next_seat = game
            .current_bettor
            .and_then(|id| game.get_player(id))
            .map(|p| p.seat)
            .unwrap_or(1);

        // Find next player who hasn't bet
        let mut checked = 0;
        while checked < player_count {
            next_seat = game.next_seat(next_seat);
            if let Some(next_player) = game.get_player_by_seat(next_seat) {
                if next_player.bet.is_none() {
                    game.current_bettor = Some(next_player.id);
                    events.push(GameEvent::new(
                        game.id,
                        game.round,
                        Phase::Betting,
                        event_types::TURN_CHANGED.to_string(),
                        json!({"current_bettor": game.current_bettor}),
                    ));
                    return Ok(());
                }
            }
            checked += 1;
        }

        // All players have bet (shouldn't reach here due to earlier check)
        game.current_bettor = None;
        Ok(())
    }

    /// Resolve the round: reveal cards, determine winner, distribute coins
    /// Legacy method that does everything in one go (for backward compatibility)
    pub fn resolve_round(game: &mut Game) -> RulesResult<Vec<GameEvent>> {
        let mut all_events = Vec::new();

        // If still in Betting phase, start reveal first
        if game.phase == Phase::Betting {
            let reveal_events = Self::start_reveal(game)?;
            all_events.extend(reveal_events);
        }

        // Then continue with resolution
        let resolution_events = Self::continue_from_reveal(game)?;
        all_events.extend(resolution_events);

        Ok(all_events)
    }

    /// Start reveal phase: transition from Betting to Reveal and show cards
    /// This is the first step after all players have bet - game stops here for player confirmation
    pub fn start_reveal(game: &mut Game) -> RulesResult<Vec<GameEvent>> {
        if game.phase != Phase::Betting {
            return Err(RulesError::InvalidPhase {
                expected: Phase::Betting,
                actual: game.phase,
            });
        }

        let mut events = Vec::new();

        // Phase: Reveal
        game.phase = Phase::Reveal;
        events.push(GameEvent::new(
            game.id,
            game.round,
            Phase::Reveal,
            event_types::PHASE_CHANGED.to_string(),
            json!({"phase": "reveal"}),
        ));

        // Get fighting player IDs (not references to avoid borrow issues)
        let fighting_player_ids: Vec<Uuid> = game
            .players
            .iter()
            .filter(|p| p.bet == Some(BetDecision::Fight))
            .map(|p| p.id)
            .collect();

        // Reveal cards - need to get hand values first
        let revealed_cards: Vec<_> = game
            .players
            .iter()
            .filter(|p| p.bet == Some(BetDecision::Fight))
            .map(|p| (p.id, p.seat, p.hand.unwrap().value()))
            .collect();

        // Determine the winner and payout now so the reveal screen can show them.
        let (winner, pot_awarded) = Self::preview_winner(game, &fighting_player_ids);
        events.push(GameEvent::new(
            game.id,
            game.round,
            Phase::Reveal,
            event_types::CARDS_REVEALED.to_string(),
            json!({
                "revealed": revealed_cards,
                "winner": winner.map(|w| w.0),
                "winner_seat": winner.map(|w| w.1),
                "pot_awarded": pot_awarded,
            }),
        ));

        Ok(events)
    }

    /// Continue from Reveal phase: determine winner, distribute pot, check game end
    /// This is called when players click "Continue" after seeing revealed cards
    pub fn continue_from_reveal(game: &mut Game) -> RulesResult<Vec<GameEvent>> {
        if game.phase != Phase::Reveal && game.phase != Phase::Resolution {
            return Err(RulesError::InvalidPhase {
                expected: Phase::Reveal,
                actual: game.phase,
            });
        }

        let mut events = Vec::new();

        // Get fighting player IDs
        let fighting_player_ids: Vec<Uuid> = game
            .players
            .iter()
            .filter(|p| p.bet == Some(BetDecision::Fight))
            .map(|p| p.id)
            .collect();

        // Phase: Resolution
        game.phase = Phase::Resolution;
        events.push(GameEvent::new(
            game.id,
            game.round,
            Phase::Resolution,
            event_types::PHASE_CHANGED.to_string(),
            json!({"phase": "resolution"}),
        ));

        let winner_id = if fighting_player_ids.is_empty() {
            // No one fought - pot carries over
            events.push(GameEvent::new(
                game.id,
                game.round,
                Phase::Resolution,
                event_types::ROUND_RESOLVED.to_string(),
                json!({"winner": null, "no_fight": true, "pot_carried_over": game.pot}),
            ));
            None
        } else {
            Self::determine_winner(game, &fighting_player_ids, &mut events)?
        };

        // Phase: RoundEnd
        game.phase = Phase::RoundEnd;
        events.push(GameEvent::new(
            game.id,
            game.round,
            Phase::RoundEnd,
            event_types::PHASE_CHANGED.to_string(),
            json!({"phase": "round_end"}),
        ));

        // Handle end of round
        Self::end_round(game, winner_id, &mut events)?;

        Ok(events)
    }

    /// Winner (id, seat) plus the coins they will receive, without mutating the game.
    /// Pure: safe to call while cards are still revealed.
    fn preview_winner(game: &Game, fighting_player_ids: &[Uuid]) -> (Option<(Uuid, u8)>, u8) {
        match Self::rank_fighters(game, fighting_player_ids).first() {
            Some(&(winner_id, winner_seat, _, _)) => (
                Some((winner_id, winner_seat)),
                game.round_bets.saturating_add(game.round_reward()),
            ),
            None => (None, 0),
        }
    }

    /// Fighters ordered best-first: effective value desc, then seat asc.
    fn rank_fighters(game: &Game, fighting_player_ids: &[Uuid]) -> Vec<(Uuid, u8, u8, u8)> {
        let kobayakawa_value = game.kobayakawa.map(|k| k.value()).unwrap_or(0);

        let mut min_hand = Card::MAX_VALUE + 1;
        for id in fighting_player_ids {
            if let Some(p) = game.get_player(*id) {
                if let Some(hand) = p.hand {
                    if hand.value() < min_hand {
                        min_hand = hand.value();
                    }
                }
            }
        }

        // Players with minimum hand get kobayakawa bonus; ties go to the earlier seat.
        let mut effective_values: Vec<(Uuid, u8, u8, u8)> = Vec::new();
        for id in fighting_player_ids {
            if let Some(p) = game.get_player(*id) {
                if let Some(hand) = p.hand {
                    let hand_value = hand.value();
                    let effective = if hand_value == min_hand {
                        hand_value.saturating_add(kobayakawa_value)
                    } else {
                        hand_value
                    };
                    effective_values.push((p.id, p.seat, hand_value, effective));
                }
            }
        }
        effective_values.sort_by_key(|&(_, seat, _, effective)| (Reverse(effective), seat));
        effective_values
    }

    fn determine_winner(
        game: &mut Game,
        fighting_player_ids: &[Uuid],
        events: &mut Vec<GameEvent>,
    ) -> RulesResult<Option<Uuid>> {
        let kobayakawa_value = game.kobayakawa.map(|k| k.value()).unwrap_or(0);
        let min_hand = fighting_player_ids
            .iter()
            .filter_map(|id| game.get_player(*id))
            .filter_map(|p| p.hand)
            .map(|hand| hand.value())
            .min()
            .unwrap_or(Card::MAX_VALUE + 1);

        // Same ranking the reveal screen showed, so payout always matches.
        let effective_values = Self::rank_fighters(game, fighting_player_ids);
        let Some(&(winner_id, winner_seat, winner_hand, winner_effective)) =
            effective_values.first()
        else {
            return Ok(None);
        };

        let round_reward = game.round_reward();
        let pot_awarded = game.round_bets.saturating_add(round_reward);

        if let Some(winner) = game.get_player_mut(winner_id) {
            winner.coins = winner.coins.saturating_add(pot_awarded);
            winner.rounds_won += 1;
        }
        game.pot = game.pot.saturating_sub(round_reward);
        game.round_bets = 0;
        game.winner = Some(winner_id);

        events.push(GameEvent::new(
            game.id,
            game.round,
            Phase::Resolution,
            event_types::ROUND_RESOLVED.to_string(),
            json!({
                "winner": winner_id,
                "winner_seat": winner_seat,
                "winner_hand": winner_hand,
                "winner_effective": winner_effective,
                "kobayakawa": kobayakawa_value,
                "min_hand": min_hand,
                "pot_awarded": pot_awarded,
                "all_effective": effective_values.iter().map(|(id, seat, hand, eff)| {
                    json!({"player_id": id, "seat": seat, "hand": hand, "effective": eff})
                }).collect::<Vec<_>>()
            }),
        ));

        Ok(Some(winner_id))
    }

    fn end_round(
        game: &mut Game,
        winner_id: Option<Uuid>,
        events: &mut Vec<GameEvent>,
    ) -> RulesResult<()> {
        // Collect all cards back to discard pile
        for player in &mut game.players {
            if let Some(hand) = player.hand.take() {
                game.discard_pile.push(hand);
            }
            // Keep discarded cards in player.discarded
            player.pending_draw = None;
        }

        if let Some(koba) = game.kobayakawa.take() {
            game.discard_pile.push(koba);
        }

        // Determine next starting player
        if let Some(winner_id) = winner_id {
            game.starting_player = Some(winner_id);
        } else if !game.players.is_empty() {
            // No one fought - check room settings (for now, keep current)
            // TODO: Use room settings for this
        }

        // Check if game is finished (round 7 completed)
        if game.round >= 7 {
            game.phase = Phase::Finished;
            game.final_winner = Self::determine_final_winner(game);
            events.push(GameEvent::new(
                game.id,
                game.round,
                Phase::Finished,
                event_types::GAME_FINISHED.to_string(),
                json!({"winner": game.final_winner, "final_scores": game.players.iter().map(|p| json!({"id": p.id, "name": p.name, "coins": p.coins, "rounds_won": p.rounds_won})).collect::<Vec<_>>()}),
            ));
        } else {
            // Start next round
            game.round += 1;

            // Adjust pot for round 7 if needed
            if game.round == 7 && game.pot != 2 {
                // Record the adjustment (in real implementation, use room settings)
                game.pot = 2;
            }

            // Setup next round
            let setup_events = Self::setup_game(game, None);
            events.extend(setup_events);
        }

        Ok(())
    }

    pub fn determine_final_winner(game: &Game) -> Option<Uuid> {
        if game.players.is_empty() {
            return None;
        }

        // Find max coins
        let max_coins = game.players.iter().map(|p| p.coins).max().unwrap();
        let winners: Vec<_> = game
            .players
            .iter()
            .filter(|p| p.coins == max_coins)
            .collect();

        if winners.len() == 1 {
            return Some(winners[0].id);
        }

        // Tiebreaker 1: Won last round
        let last_round_winners: Vec<_> = winners
            .iter()
            .filter(|p| Some(p.id) == game.winner)
            .collect();
        if last_round_winners.len() == 1 {
            return Some(last_round_winners[0].id);
        }

        // Tiebreaker 2: Most rounds won
        let max_rounds_won = winners.iter().map(|p| p.rounds_won).max().unwrap();
        let most_wins: Vec<_> = winners
            .iter()
            .filter(|p| p.rounds_won == max_rounds_won)
            .collect();
        if most_wins.len() == 1 {
            return Some(most_wins[0].id);
        }

        // Tiebreaker 3: Last round hand value
        // Note: hands are already discarded, so we'd need to track this
        // For now, skip to tiebreaker 4

        // Tiebreaker 4: Host wins (first player / lowest seat)
        let host = winners.iter().min_by_key(|p| p.seat);
        host.map(|p| p.id)
    }

    /// Handle action timeout - auto play DrawAndDiscard keeping original hand
    pub fn handle_action_timeout(game: &mut Game, player_id: Uuid) -> RulesResult<Vec<GameEvent>> {
        // First check if player has pending draw (using immutable borrow)
        let has_pending_draw = game
            .get_player(player_id)
            .ok_or(RulesError::PlayerNotFound)?
            .pending_draw
            .is_some();

        // If player has pending draw, auto-resolve keeping hand
        if has_pending_draw {
            return Self::resolve_draw_step(game, player_id, Keep::Hand);
        }

        // Otherwise, auto draw and keep hand
        if game.deck.is_empty() {
            Self::reshuffle_discards(game)?;
        }

        if game.deck.is_empty() {
            // No cards available, just mark as acted
            let player = game
                .get_player_mut(player_id)
                .ok_or(RulesError::PlayerNotFound)?;
            player.has_acted = true;
            let mut events = Vec::new();
            Self::advance_to_next_actor(game, &mut events)?;
            return Ok(events);
        }

        // Draw a card
        let drawn = game.deck.pop().unwrap();
        {
            let player = game
                .get_player_mut(player_id)
                .ok_or(RulesError::PlayerNotFound)?;
            player.pending_draw = Some(drawn);
        }

        // Immediately resolve keeping hand
        Self::resolve_draw_step(game, player_id, Keep::Hand)
    }
    /// Handle bet timeout - auto pass
    pub fn handle_bet_timeout(game: &mut Game, player_id: Uuid) -> RulesResult<Vec<GameEvent>> {
        Self::process_bet(game, player_id, BetDecision::Pass)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::player::Player;

    fn create_test_game(player_count: usize) -> Game {
        let room_id = Uuid::new_v4();
        let players: Vec<Player> = (1..=player_count as u8)
            .map(|seat| Player::new(Uuid::new_v4(), seat, format!("Player{}", seat)))
            .collect();
        Game::new(room_id, players)
    }

    #[test]
    fn test_create_shuffled_deck() {
        let deck = Rules::create_shuffled_deck(Some(42));
        assert_eq!(deck.len(), Card::MAX_VALUE as usize);
        let values: Vec<u8> = deck.iter().map(|c| c.value()).collect();
        assert_eq!(values.len(), Card::MAX_VALUE as usize);
        // Check all values 1-21 present
        let mut sorted = values.clone();
        sorted.sort();
        assert_eq!(sorted, (1..=Card::MAX_VALUE).collect::<Vec<_>>());
    }

    #[test]
    fn test_setup_game() {
        let mut game = create_test_game(3);
        let events = Rules::setup_game(&mut game, Some(42));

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
        let events =
            Rules::process_action(&mut game, player_id, Action::draw_first_step()).unwrap();
        let player = game.get_player(player_id).unwrap();
        assert!(player.pending_draw.is_some());
        assert!(!player.has_acted);

        // Step 2: Keep hand
        let events =
            Rules::process_action(&mut game, player_id, Action::draw_second_step(Keep::Hand))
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

        let events =
            Rules::process_action(&mut game, player_id, Action::ReplaceKobayakawa).unwrap();
        let player = game.get_player(player_id).unwrap();
        assert!(player.has_acted);
        assert_ne!(game.kobayakawa.unwrap(), old_koba);
        assert_eq!(game.discard_pile.len(), 1);
    }

    #[test]
    fn test_bet_fight() {
        let mut game = create_test_game(3);
        Rules::setup_game(&mut game, Some(42));

        // Advance to betting phase by having all players act
        for _ in 0..3 {
            let player_id = game.current_actor.unwrap();
            Rules::process_action(&mut game, player_id, Action::draw_first_step()).unwrap();
            Rules::process_action(&mut game, player_id, Action::draw_second_step(Keep::Hand))
                .unwrap();
        }

        assert_eq!(game.phase, Phase::Betting);

        let player_id = game.players[0].id;
        let events = Rules::process_bet(&mut game, player_id, BetDecision::Fight).unwrap();
        let player = game.get_player(player_id).unwrap();
        assert_eq!(player.coins, 3); // 4 - 1
        assert_eq!(game.round_bets, 1);
        assert_eq!(player.bet, Some(BetDecision::Fight));
    }

    #[test]
    fn test_bet_pass() {
        let mut game = create_test_game(3);
        Rules::setup_game(&mut game, Some(42));

        // Advance to betting phase
        for _ in 0..3 {
            let player_id = game.current_actor.unwrap();
            Rules::process_action(&mut game, player_id, Action::draw_first_step()).unwrap();
            Rules::process_action(&mut game, player_id, Action::draw_second_step(Keep::Hand))
                .unwrap();
        }

        let player_id = game.players[0].id;
        let events = Rules::process_bet(&mut game, player_id, BetDecision::Pass).unwrap();
        let player = game.get_player(player_id).unwrap();
        assert_eq!(player.coins, 4); // unchanged
        assert_eq!(player.bet, Some(BetDecision::Pass));
    }

    #[test]
    fn test_resolve_round_winner() {
        let mut game = create_test_game(3);
        Rules::setup_game(&mut game, Some(42));

        // Set up specific hands for testing
        // Player 1: hand=5, Player 2: hand=10, Player 3: hand=3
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
            player.bet = Some(BetDecision::Fight);
            player.coins -= 1;
        }
        game.round_bets = 3;

        let events = Rules::resolve_round(&mut game).unwrap();

        // Check winner is Player 2 (seat 2)
        assert_eq!(game.winner, Some(game.players[1].id));
        assert_eq!(game.players[1].coins, 4 + 3 + 1 - 1); // 4 - 1 bet + 3 pot + 1 reward = 7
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
            player.bet = Some(BetDecision::Fight);
            player.coins -= 1;
        }
        game.round_bets = 3;

        let events = Rules::resolve_round(&mut game).unwrap();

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
            player.bet = Some(BetDecision::Pass);
        }

        let pot_before = game.pot;
        let events = Rules::resolve_round(&mut game).unwrap();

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
            player.bet = Some(BetDecision::Fight);
            player.coins -= 2;
        }
        game.round_bets = 6;

        let events = Rules::resolve_round(&mut game).unwrap();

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
        let events = Rules::handle_action_timeout(&mut game, player_id).unwrap();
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
            Rules::process_action(&mut game, player_id, Action::draw_second_step(Keep::Hand))
                .unwrap();
        }

        let player_id = game.players[0].id;
        let events = Rules::handle_bet_timeout(&mut game, player_id).unwrap();
        let player = game.get_player(player_id).unwrap();
        assert_eq!(player.bet, Some(BetDecision::Pass));
    }
}

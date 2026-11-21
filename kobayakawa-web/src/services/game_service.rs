use crate::domain::action::Action;
use crate::domain::event::GameEvent;
use crate::domain::game::Game;
use crate::domain::phase::Phase;
use crate::domain::player::{BetDecision, Player};
use crate::domain::rules::Rules;
use crate::repositories::game_repository::GameRepository;
use crate::repositories::room_repository::RoomRepository;
use crate::services::persistence::PersistenceService;
use thiserror::Error;
use chrono::Utc;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum GameServiceError {
    #[error("Game not found")]
    NotFound,
    #[error("Room not found")]
    RoomNotFound,
    #[error("Player not in game")]
    PlayerNotInGame,
    #[error("Not your turn")]
    NotYourTurn,
    #[error("Invalid phase: expected {expected:?}, got {actual:?}")]
    InvalidPhase { expected: Phase, actual: Phase },
    #[error("Player has already acted")]
    AlreadyActed,
    #[error("Insufficient coins")]
    InsufficientCoins,
    #[error("Pending draw not resolved")]
    PendingDrawNotResolved,
    #[error("Rules error: {0}")]
    Rules(#[from] crate::domain::rules::RulesError),
    #[error("Repository error: {0}")]
    Repository(#[from] crate::repositories::game_repository::GameRepositoryError),
    #[error("Room repository error: {0}")]
    RoomRepository(#[from] crate::repositories::room_repository::RoomRepositoryError),
    #[error("Persistence error: {0}")]
    Persistence(#[from] crate::services::persistence::PersistenceError),
    #[error("Internal error: {0}")]
    Internal(String),
}

#[derive(Clone)]
pub struct GameService {
    game_repo: GameRepository,
    room_repo: RoomRepository,
    persistence: PersistenceService,
    ai_generations: Arc<Mutex<HashMap<Uuid, u64>>>,
}

impl GameService {
    pub fn new(
        game_repo: GameRepository,
        room_repo: RoomRepository,
        persistence: PersistenceService,
    ) -> Self {
        Self {
            game_repo,
            room_repo,
            persistence,
            ai_generations: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn create_game(&self, room_id: Uuid) -> Result<Game, GameServiceError> {
        let room = self.room_repo.get(room_id).await?
            .ok_or(GameServiceError::RoomNotFound)?;

        let players = self.persistence.get_players(room_id).await?;
        let domain_players: Vec<Player> = players.into_iter().map(|p| {
            let mut player = Player::new(p.id, p.seat, p.name);
            player.is_ready = p.is_ready;
            player
        }).collect();

        let mut game = Game::new(room_id, domain_players);
        
        // Setup game (deal cards, etc.)
        let events = Rules::setup_game(&mut game, None);
        
        // Save initial game state
        self.persistence.save_game(&game).await?;
        for event in &events {
            self.persistence.save_event(event).await?;
        }

        // Update room status
        let mut updated_room = room;
        updated_room.status = crate::domain::room::RoomStatus::InProgress;
        updated_room.updated_at = Utc::now();
        self.room_repo.update(&updated_room).await?;

        Ok(game)
    }

    pub async fn get_game(&self, game_id: Uuid) -> Result<Option<Game>, GameServiceError> {
        Ok(self.game_repo.get(game_id).await?)
    }

    pub async fn get_game_by_room(&self, room_id: Uuid) -> Result<Option<Game>, GameServiceError> {
        Ok(self.game_repo.get_by_room(room_id).await?)
    }

    /// Cancel any pending AI scheduling for a game (restart/mode change/unmount).
    pub async fn cancel_ai(&self, game_id: Uuid) {
        let mut g = self.ai_generations.lock().await;
        if let Some(v) = g.get_mut(&game_id) {
            *v = v.wrapping_add(1);
        }
    }

    /// Schedule an AI turn with a generation token; returns immediately.
    /// The spawned task checks the generation before acting.
    pub fn schedule_ai_turn(&self, game_id: Uuid) {
        let gens = self.ai_generations.clone();
        let svc = self.clone();
        tokio::spawn(async move {
            // register generation
            let gen = {
                let mut g = gens.lock().await;
                let v = g.entry(game_id).or_insert(0);
                *v
            };
            tokio::time::sleep(std::time::Duration::from_millis(600)).await;
            // check generation still valid
            {
                let g = gens.lock().await;
                if g.get(&game_id).copied().unwrap_or(0) != gen {
                    return; // cancelled
                }
            }
            let _ = svc.auto_act_if_ai(game_id, &crate::domain::ai::HeuristicStrategy).await;
        });
    }

    /// Run one AI turn synchronously if the current actor is an AI.
    pub async fn auto_act_if_ai(
        &self,
        game_id: Uuid,
        strategy: &dyn crate::domain::ai::AiStrategy,
    ) -> Result<Vec<GameEvent>, GameServiceError> {
        let mut game = match self.game_repo.get(game_id).await? {
            Some(g) => g,
            None => return Ok(vec![]),
        };

        let actor_id = match game.current_actor {
            Some(id) => id,
            None => return Ok(vec![]),
        };

        let is_ai = game.get_player(actor_id).map(|p| p.controller.is_ai()).unwrap_or(false);
        if !is_ai {
            return Ok(vec![]);
        }

        let self_player = game.get_player(actor_id).unwrap();
        let snapshot = crate::domain::ai::GameStateSnapshot {
            game_id,
            phase: game.phase,
            round: game.round,
            kobayakawa: game.kobayakawa.map(|c| c.value() as i32),
            pot: game.pot,
            self_player_id: actor_id,
            self_hand: self_player.hand.map(|c| c.value() as i32),
            self_pending_draw: self_player.pending_draw.map(|c| c.value() as i32),
            self_coins: self_player.coins,
            players: game.players.iter().map(|p| crate::domain::ai::AiPlayerView {
                id: p.id,
                seat: p.seat,
                coins: p.coins,
                has_acted: p.has_acted,
                bet: p.bet,
                is_ai: p.controller.is_ai(),
                hand_visible: if p.id == actor_id { p.hand.map(|c| c.value() as i32) } else { None },
            }).collect(),
        };

        let legal = vec![crate::domain::ai::LegalAction::DrawAndDiscardFirst];
        if std::env::var("AI_DEBUG").is_ok() {
            eprintln!("[AI_DEBUG] strategy={} legal={:?} hand={:?} pending={:?}",
                strategy.name(), legal, snapshot.self_hand, snapshot.self_pending_draw);
        }
        let chosen = strategy.choose_action(&snapshot, &legal);
        if std::env::var("AI_DEBUG").is_ok() {
            eprintln!("[AI_DEBUG] chosen={:?}", chosen);
        }

        let action = match chosen {
            crate::domain::ai::LegalAction::DrawAndDiscardFirst => Action::draw_first_step(),
            crate::domain::ai::LegalAction::DrawAndDiscardKeepHand => Action::draw_second_step(crate::domain::action::Keep::Hand),
            crate::domain::ai::LegalAction::DrawAndDiscardKeepDrawn => Action::draw_second_step(crate::domain::action::Keep::Drawn),
            crate::domain::ai::LegalAction::ReplaceKobayakawa => Action::ReplaceKobayakawa,
        };

        let events = Rules::process_action(&mut game, actor_id, action)?;
        self.persistence.save_game(&game).await?;
        for event in &events {
            self.persistence.save_event(event).await?;
        }
        Ok(events)
    }

    pub async fn process_action(
        &self,
        game_id: Uuid,
        player_id: Uuid,
        action: Action,
    ) -> Result<Vec<GameEvent>, GameServiceError> {
        let mut game = self.game_repo.get(game_id).await?
            .ok_or(GameServiceError::NotFound)?;

        // Verify player is in game
        if game.get_player(player_id).is_none() {
            return Err(GameServiceError::PlayerNotInGame);
        }

        // Process action through rules
        let events = Rules::process_action(&mut game, player_id, action)?;

        // Save game state and events
        self.persistence.save_game(&game).await?;
        for event in &events {
            self.persistence.save_event(event).await?;
        }

        Ok(events)
    }

    pub async fn process_bet(
        &self,
        game_id: Uuid,
        player_id: Uuid,
        decision: BetDecision,
    ) -> Result<Vec<GameEvent>, GameServiceError> {
        let mut game = self.game_repo.get(game_id).await?
            .ok_or(GameServiceError::NotFound)?;

        if game.get_player(player_id).is_none() {
            return Err(GameServiceError::PlayerNotInGame);
        }

        let events = Rules::process_bet(&mut game, player_id, decision)?;

        self.persistence.save_game(&game).await?;
        for event in &events {
            self.persistence.save_event(event).await?;
        }

        Ok(events)
    }

    pub async fn resolve_round(&self, game_id: Uuid) -> Result<Vec<GameEvent>, GameServiceError> {
        let mut game = self.game_repo.get(game_id).await?
            .ok_or(GameServiceError::NotFound)?;

        let events = Rules::resolve_round(&mut game)?;

        self.persistence.save_game(&game).await?;
        for event in &events {
            self.persistence.save_event(event).await?;
        }

        // If game finished, update room
        if game.phase == Phase::Finished {
            if let Some(room) = self.room_repo.get(game.room_id).await? {
                let mut updated_room = room;
                updated_room.status = crate::domain::room::RoomStatus::Finished;
                updated_room.updated_at = Utc::now();
                self.room_repo.update(&updated_room).await?;
            }
        }

        Ok(events)
    }

    pub async fn handle_action_timeout(
        &self,
        game_id: Uuid,
        player_id: Uuid,
    ) -> Result<Vec<GameEvent>, GameServiceError> {
        let mut game = self.game_repo.get(game_id).await?
            .ok_or(GameServiceError::NotFound)?;

        if game.get_player(player_id).is_none() {
            return Err(GameServiceError::PlayerNotInGame);
        }

        let events = Rules::handle_action_timeout(&mut game, player_id)?;

        self.persistence.save_game(&game).await?;
        for event in &events {
            self.persistence.save_event(event).await?;
        }

        Ok(events)
    }

    pub async fn handle_bet_timeout(
        &self,
        game_id: Uuid,
        player_id: Uuid,
    ) -> Result<Vec<GameEvent>, GameServiceError> {
        let mut game = self.game_repo.get(game_id).await?
            .ok_or(GameServiceError::NotFound)?;

        if game.get_player(player_id).is_none() {
            return Err(GameServiceError::PlayerNotInGame);
        }

        let events = Rules::handle_bet_timeout(&mut game, player_id)?;

        self.persistence.save_game(&game).await?;
        for event in &events {
            self.persistence.save_event(event).await?;
        }

        Ok(events)
    }

    pub async fn get_visible_state(&self, game_id: Uuid, player_id: Uuid) -> Result<Option<serde_json::Value>, GameServiceError> {
        let game = self.game_repo.get(game_id).await?
            .ok_or(GameServiceError::NotFound)?;

        if game.get_player(player_id).is_none() {
            return Err(GameServiceError::PlayerNotInGame);
        }

        let visible = self.build_visible_state(&game, player_id);
        Ok(Some(visible))
    }

    fn build_visible_state(&self, game: &Game, player_id: Uuid) -> serde_json::Value {
        
        let players: Vec<serde_json::Value> = game.players.iter().map(|p| {
            let mut obj = serde_json::json!({
                "id": p.id,
                "seat": p.seat,
                "name": p.name,
                "connected": p.connected,
                "coins": p.coins,
                "has_acted": p.has_acted,
                "discarded": p.discarded.iter().map(|c| c.value()).collect::<Vec<_>>(),
                "rounds_won": p.rounds_won,
                "is_ready": p.is_ready,
            });

            // Only show hand to owner
            if p.id == player_id {
                obj["hand"] = serde_json::json!(p.hand.map(|c| c.value()));
                obj["pending_draw"] = serde_json::json!(p.pending_draw.map(|c| c.value()));
            } else {
                obj["hand"] = serde_json::json!(null);
                obj["pending_draw"] = serde_json::json!(null);
            }

            // Show bet only after betting phase or if it's the player's own bet
            if game.phase == Phase::Reveal || game.phase == Phase::Resolution || game.phase == Phase::RoundEnd || game.phase == Phase::Finished {
                obj["bet"] = serde_json::json!(p.bet);
            } else if p.id == player_id {
                obj["bet"] = serde_json::json!(p.bet);
            } else {
                obj["bet"] = serde_json::json!(null);
            }

            obj
        }).collect();

        serde_json::json!({
            "game_id": game.id,
            "room_id": game.room_id,
            "phase": game.phase,
            "round": game.round,
            "deck_count": game.deck.len(),
            "discard_pile": game.discard_pile.iter().map(|c| c.value()).collect::<Vec<_>>(),
            "kobayakawa": game.kobayakawa.map(|c| c.value()),
            "pot": game.pot,
            "round_bets": game.round_bets,
            "current_actor": game.current_actor,
            "starting_player": game.starting_player,
            "winner": game.winner,
            "final_winner": game.final_winner,
            "players": players,
            "is_my_turn": game.current_actor == Some(player_id) && game.phase == Phase::Action,
            "can_bet": game.phase == Phase::Betting,
            "bet_cost": game.bet_cost(),
        })
    }

    pub async fn get_events(&self, game_id: Uuid, player_id: Uuid) -> Result<Vec<GameEvent>, GameServiceError> {
        let game = self.game_repo.get(game_id).await?
            .ok_or(GameServiceError::NotFound)?;

        if game.get_player(player_id).is_none() {
            return Err(GameServiceError::PlayerNotInGame);
        }

        Ok(self.persistence.get_events(game_id).await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::game_repository::GameRepository;
    use crate::repositories::room_repository::RoomRepository;
    use crate::services::persistence::PersistenceService;
    use sqlx::SqlitePool;

    async fn setup_test_db() -> SqlitePool {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        pool
    }

    #[tokio::test]
    async fn test_create_game() {
        let pool = setup_test_db().await;
        let persistence = PersistenceService::new(pool);
        let game_repo = GameRepository::new(persistence.clone());
        let room_repo = RoomRepository::new(persistence.clone());
        let service = GameService::new(game_repo, room_repo, persistence);

        // Create room and players through room_service
        // For this test, we'll directly use persistence
        let room_id = Uuid::new_v4();
        
        // We'd need to set up room and players first
        // This is more of an integration test
    }
}
use crate::domain::action::{Action, Keep};
use crate::domain::ai::{self, AiStrategy, GameStateSnapshot, LegalAction, LegalBet};
use crate::domain::event::{event_types, GameEvent};
use crate::domain::game::Game;
use crate::domain::phase::{FlowState, Phase};
use crate::domain::player::{BetDecision, Player, PlayerController};
use crate::domain::rules::Rules;
use crate::repositories::game_repository::GameRepository;
use crate::repositories::room_repository::RoomRepository;
use crate::services::persistence::PersistenceService;
use crate::ws::hub::WsHub;
use crate::ws::message::ServerMessage;
use chrono::Utc;
use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use thiserror::Error;
use tokio::task::JoinHandle;
use uuid::Uuid;

// Macro for conditional debug printing
macro_rules! debug_println {
    ($self:expr, $($arg:tt)*) => {
        if $self.debug_enabled {
            eprintln!($($arg)*);
        }
    };
}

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

/// Binds AI scheduling to a single game instance / lifetime.
///
/// Every scheduled AI turn is a `JoinHandle` keyed by `game_id`. Calling
/// `cancel` (restart / mode change / unmount) aborts the in-flight handle so
/// no stale AI task can mutate game state after the game has moved on.
#[derive(Clone, Default)]
pub struct AiScheduler {
    handles: Arc<Mutex<HashMap<Uuid, JoinHandle<()>>>>,
}

impl AiScheduler {
    pub fn new() -> Self {
        Self::default()
    }

    /// Cancel any pending AI scheduling for a game (restart / mode change /
    /// unmount). Safe to call when nothing is scheduled.
    pub fn cancel(&self, game_id: Uuid) {
        if let Some(handle) = self.handles.lock().unwrap().remove(&game_id) {
            handle.abort();
        }
    }

    /// Cancel all scheduled AI turns (e.g. server shutdown).
    pub fn cancel_all(&self) {
        for (_, handle) in self.handles.lock().unwrap().drain() {
            handle.abort();
        }
    }

    /// Schedule `future` to run after `delay`, bound to `game_id`. Any
    /// previously scheduled work for the same game is cancelled first.
    pub fn spawn<F>(&self, game_id: Uuid, delay: Duration, future: F)
    where
        F: Future<Output = ()> + Send + 'static,
    {
        self.cancel(game_id);
        let handles = self.handles.clone();
        let handle = tokio::spawn(async move {
            tokio::time::sleep(delay).await;
            future.await;
            let _ = handles.lock().map(|mut m| m.remove(&game_id));
        });
        self.handles.lock().unwrap().insert(game_id, handle);
    }

    pub fn scheduled_count(&self) -> usize {
        self.handles.lock().map(|m| m.len()).unwrap_or(0)
    }
}

#[derive(Clone)]
pub struct GameService {
    game_repo: GameRepository,
    room_repo: RoomRepository,
    persistence: PersistenceService,
    /// Bound to game instance; aborted on restart/modeChange/unmount.
    ai_scheduler: AiScheduler,
    ai_strategy: Arc<dyn AiStrategy>,
    ai_delay: Duration,
    ws_hub: Option<WsHub>,
    debug_enabled: bool,
}

impl GameService {
    pub fn new(
        game_repo: GameRepository,
        room_repo: RoomRepository,
        persistence: PersistenceService,
    ) -> Self {
        Self::with_strategy(
            game_repo,
            room_repo,
            persistence,
            Arc::new(ai::HeuristicStrategy),
            Duration::from_millis(600),
        )
    }

    /// Inject strategy / delay for testing and future per-game configuration.
    pub fn with_strategy(
        game_repo: GameRepository,
        room_repo: RoomRepository,
        persistence: PersistenceService,
        strategy: Arc<dyn AiStrategy>,
        delay: Duration,
    ) -> Self {
        Self {
            game_repo,
            room_repo,
            persistence,
            ai_scheduler: AiScheduler::new(),
            ai_strategy: strategy,
            ai_delay: delay,
            ws_hub: None,
            debug_enabled: false,
        }
    }

    pub fn with_debug(mut self, enabled: bool) -> Self {
        self.debug_enabled = enabled;
        self
    }

    pub fn with_ws_hub(mut self, hub: WsHub) -> Self {
        self.ws_hub = Some(hub);
        self
    }

    pub fn ai_scheduler(&self) -> &AiScheduler {
        &self.ai_scheduler
    }

    pub async fn create_game(&self, room_id: Uuid) -> Result<Game, GameServiceError> {
        let room = self
            .room_repo
            .get(room_id)
            .await?
            .ok_or(GameServiceError::RoomNotFound)?;

        let players = self.persistence.get_players(room_id).await?;
        let domain_players: Vec<Player> = players
            .into_iter()
            .map(|p| {
                let mut player = Player::new(p.id, p.seat, p.name);
                player.is_ready = p.is_ready;
                player.controller = p.controller;
                player
            })
            .collect();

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

        // If the starting player is an AI, schedule its turn.
        if let Some(actor) = game.current_actor {
            if self.is_ai(&game, actor) {
                self.schedule_ai_turn(game.id);
            }
        }

        Ok(game)
    }

    pub async fn get_game(&self, game_id: Uuid) -> Result<Option<Game>, GameServiceError> {
        Ok(self.game_repo.get(game_id).await?)
    }

    pub async fn get_game_by_room(&self, room_id: Uuid) -> Result<Option<Game>, GameServiceError> {
        Ok(self.game_repo.get_by_room(room_id).await?)
    }

    /// Cancel any pending AI scheduling for a game (restart / mode change /
    /// unmount).
    pub fn cancel_ai(&self, game_id: Uuid) {
        self.ai_scheduler.cancel(game_id);
    }

    /// Cancel all AI scheduling (server shutdown).
    pub fn cancel_all_ai(&self) {
        self.ai_scheduler.cancel_all();
    }

    /// Schedule an AI turn after the configured delay.
    pub fn schedule_ai_turn(&self, game_id: Uuid) {
        let svc = self.clone();
        self.ai_scheduler.spawn(game_id, self.ai_delay, async move {
            let _ = svc.auto_act_if_ai(game_id).await;
        });
    }

    fn is_ai(&self, game: &Game, player_id: Uuid) -> bool {
        game.get_player(player_id)
            .map(|p| p.controller.is_ai())
            .unwrap_or(false)
    }

    /// Run one AI turn synchronously if the current actor/bettor is an AI.
    /// Handles both Action-phase moves and Betting-phase decisions.
    pub async fn auto_act_if_ai(&self, game_id: Uuid) -> Result<Vec<GameEvent>, GameServiceError> {
        debug_println!(self, "[DEBUG] auto_act_if_ai called for game {}", game_id);

        let mut game = match self.game_repo.get(game_id).await? {
            Some(g) => g,
            None => {
                debug_println!(self, "[DEBUG] auto_act_if_ai: game not found");
                return Ok(vec![]);
            }
        };

        debug_println!(
            self,
            "[DEBUG] auto_act_if_ai: phase={:?}, current_actor={:?}, current_bettor={:?}",
            game.phase,
            game.current_actor,
            game.current_bettor
        );

        let is_action_phase = game.phase == Phase::Action;
        let is_betting_phase = game.phase == Phase::Betting;
        if !is_action_phase && !is_betting_phase {
            debug_println!(
                self,
                "[DEBUG] auto_act_if_ai: not in action or betting phase, returning"
            );
            return Ok(vec![]);
        }

        // Determine the current AI actor.
        let actor_id = if is_action_phase {
            game.current_actor
        } else {
            game.current_bettor
        };
        let actor_id = match actor_id {
            Some(id) => id,
            None => {
                debug_println!(
                    self,
                    "[DEBUG] auto_act_if_ai: no current actor/bettor, returning"
                );
                return Ok(vec![]);
            }
        };

        debug_println!(self, "[DEBUG] auto_act_if_ai: actor_id={}", actor_id);

        if !self.is_ai(&game, actor_id) {
            debug_println!(self, "[DEBUG] auto_act_if_ai: actor is not AI, returning");
            return Ok(vec![]);
        }

        debug_println!(
            self,
            "[DEBUG] auto_act_if_ai: actor is AI, proceeding with action/bet"
        );

        // FlowState: AI_THINKING -> AI_ACTING.
        self.set_flow_state(&mut game, FlowState::AiThinking)
            .await?;

        let self_player = game.get_player(actor_id).unwrap();
        let snapshot = self.build_snapshot(&game, actor_id);

        let events = if is_action_phase {
            let legal = self.legal_actions(&game, actor_id);
            let chosen = self.ai_strategy.choose_action(&snapshot, &legal);
            crate::ai_debug!(
                "strategy={} actor={} legal={:?} chosen={:?}",
                self.ai_strategy.name(),
                actor_id,
                legal,
                chosen
            );
            let action = match chosen {
                LegalAction::DrawAndDiscardFirst => Action::draw_first_step(),
                LegalAction::DrawAndDiscardKeepHand => Action::draw_second_step(Keep::Hand),
                LegalAction::DrawAndDiscardKeepDrawn => Action::draw_second_step(Keep::Drawn),
                LegalAction::ReplaceKobayakawa => Action::ReplaceKobayakawa,
            };
            self.set_flow_state(&mut game, FlowState::AiActing).await?;
            Rules::process_action(&mut game, actor_id, action)?
        } else {
            let legal = self.legal_bets(&game, actor_id);
            let chosen = self.ai_strategy.choose_bet(&snapshot, &legal);
            crate::ai_debug!(
                "strategy={} actor={} legal={:?} chosen={:?}",
                self.ai_strategy.name(),
                actor_id,
                legal,
                chosen
            );
            self.set_flow_state(&mut game, FlowState::AiActing).await?;
            Rules::process_bet(&mut game, actor_id, chosen)?
        };

        self.persistence.save_game(&game).await?;
        for event in &events {
            self.persistence.save_event(event).await?;
        }

        // Re-check phase after rules engine (it may have transitioned to Betting)
        let current_phase = game.phase;
        let is_now_action = current_phase == Phase::Action;
        let is_now_betting = current_phase == Phase::Betting;

        debug_println!(self, "[DEBUG] auto_act_if_ai: after processing, phase={:?}, is_now_action={}, is_now_betting={}", 
            current_phase, is_now_action, is_now_betting);

        // If the next actor/bettor is still an AI, schedule it so multiple AIs
        // act in sequence with a visible delay between each.
        let next_actor = if is_now_action {
            game.current_actor
        } else if is_now_betting {
            game.current_bettor
        } else {
            None
        };

        debug_println!(self, "[DEBUG] auto_act_if_ai: next_actor={:?}", next_actor);

        if let Some(next) = next_actor {
            if self.is_ai(&game, next) {
                debug_println!(self, "[DEBUG] auto_act_if_ai: next is AI, scheduling");
                self.schedule_ai_turn(game.id);
            } else {
                debug_println!(
                    self,
                    "[DEBUG] auto_act_if_ai: next is human, setting PlayerTurn"
                );
                self.set_flow_state(&mut game, FlowState::PlayerTurn)
                    .await?;
            }
        } else {
            debug_println!(
                self,
                "[DEBUG] auto_act_if_ai: no next actor, setting PlayerTurn"
            );
            self.set_flow_state(&mut game, FlowState::PlayerTurn)
                .await?;
        }

        // Broadcast final state after AI action completes
        if let Some(hub) = &self.ws_hub {
            debug_println!(
                self,
                "[DEBUG] auto_act_if_ai: broadcasting state to {} players",
                game.players.len()
            );
            for player in &game.players {
                let visible_state = self.build_visible_state(&game, player.id);
                debug_println!(
                    self,
                    "[DEBUG] auto_act_if_ai: sending state_updated to player {}",
                    player.id
                );
                hub.send_to_player(
                    game.room_id,
                    player.id,
                    ServerMessage::StateUpdated { visible_state },
                )
                .await;
            }
        } else {
            debug_println!(self, "[DEBUG] auto_act_if_ai: no ws_hub available");
        }

        Ok(events)
    }

    /// Process a human (or AI-triggered) action. After the rules engine runs,
    /// if the next actor is an AI, schedule its turn automatically.
    pub async fn process_action(
        &self,
        game_id: Uuid,
        player_id: Uuid,
        action: Action,
    ) -> Result<Vec<GameEvent>, GameServiceError> {
        debug_println!(
            self,
            "[DEBUG] process_action called: game_id={}, player_id={}, action={:?}",
            game_id,
            player_id,
            action
        );

        let mut game = self
            .game_repo
            .get(game_id)
            .await?
            .ok_or(GameServiceError::NotFound)?;

        if game.get_player(player_id).is_none() {
            return Err(GameServiceError::PlayerNotInGame);
        }

        let events = Rules::process_action(&mut game, player_id, action)?;

        debug_println!(
            self,
            "[DEBUG] process_action: after Rules::process_action, phase={:?}, events count={}",
            game.phase,
            events.len()
        );

        self.persistence.save_game(&game).await?;
        for event in &events {
            self.persistence.save_event(event).await?;
        }

        debug_println!(self, "[DEBUG] process_action: calling post_action_handoff");
        // Hand off to AI if needed.
        self.post_action_handoff(&game).await?;
        debug_println!(self, "[DEBUG] process_action: post_action_handoff complete");
        Ok(events)
    }

    pub async fn process_bet(
        &self,
        game_id: Uuid,
        player_id: Uuid,
        decision: BetDecision,
    ) -> Result<Vec<GameEvent>, GameServiceError> {
        debug_println!(
            self,
            "[DEBUG] process_bet called: game_id={}, player_id={}, decision={:?}",
            game_id,
            player_id,
            decision
        );

        let mut game = self
            .game_repo
            .get(game_id)
            .await?
            .ok_or(GameServiceError::NotFound)?;

        debug_println!(
            self,
            "[DEBUG] process_bet: current_bettor before={:?}",
            game.current_bettor
        );

        if game.get_player(player_id).is_none() {
            return Err(GameServiceError::PlayerNotInGame);
        }

        // Rules::process_bet will automatically call start_reveal if all bets are in
        let events = Rules::process_bet(&mut game, player_id, decision)?;

        debug_println!(self, "[DEBUG] process_bet: phase after Rules::process_bet={:?}, current_bettor={:?}, events count={}", 
            game.phase, game.current_bettor, events.len());

        // Save the updated game state (may have transitioned to Reveal)
        self.persistence.save_game(&game).await?;
        for event in &events {
            self.persistence.save_event(event).await?;
        }

        // Handle AI scheduling based on current phase
        self.post_action_handoff(&game).await?;

        // Broadcast state update (use the already-updated game state)
        debug_println!(
            self,
            "[DEBUG] process_bet: broadcasting state update, phase={:?}",
            game.phase
        );
        if let Some(hub) = &self.ws_hub {
            for player in &game.players {
                let visible_state = self.build_visible_state(&game, player.id);
                hub.send_to_player(
                    game.room_id,
                    player.id,
                    ServerMessage::StateUpdated { visible_state },
                )
                .await;
                // If this bet triggered reveal, broadcast cards_revealed so clients
                // can show who won and how many coins right at reveal time.
                if game.phase == Phase::Reveal {
                    if let Some(reveal_event) = events
                        .iter()
                        .find(|e| e.event_type == event_types::CARDS_REVEALED)
                    {
                        hub.send_to_player(
                            game.room_id,
                            player.id,
                            ServerMessage::from_game_event(reveal_event)
                                .expect("cards_revealed should map to ServerMessage"),
                        )
                        .await;
                    }
                }
            }
        }

        Ok(events)
    }

    /// After a human or AI action, if the next actor/bettor is an AI, schedule
    /// its turn; otherwise reset flow state to PlayerTurn.
    async fn post_action_handoff(&self, game: &Game) -> Result<(), GameServiceError> {
        debug_println!(
            self,
            "[DEBUG] post_action_handoff: phase={:?}, current_actor={:?}, current_bettor={:?}",
            game.phase,
            game.current_actor,
            game.current_bettor
        );

        let next_is_ai = match game.phase {
            Phase::Action => game
                .current_actor
                .map(|id| self.is_ai(game, id))
                .unwrap_or(false),
            Phase::Betting => game
                .current_bettor
                .map(|id| {
                    let is_ai = self.is_ai(game, id);
                    debug_println!(
                        self,
                        "[DEBUG] Checking if current_bettor {:?} is AI: {}",
                        id,
                        is_ai
                    );
                    is_ai
                })
                .unwrap_or_else(|| {
                    debug_println!(self, "[DEBUG] current_bettor is None, next_is_ai=false");
                    false
                }),
            _ => false,
        };

        debug_println!(self, "[DEBUG] next_is_ai={}", next_is_ai);

        if next_is_ai {
            debug_println!(self, "[DEBUG] Scheduling AI turn for game {}", game.id);
            self.schedule_ai_turn(game.id);
        } else {
            // Reload to mutate (we only have &game here).
            let mut g = self
                .game_repo
                .get(game.id)
                .await?
                .ok_or(GameServiceError::NotFound)?;
            debug_println!(
                self,
                "[DEBUG] Setting flow_state to PlayerTurn, reloaded current_bettor={:?}",
                g.current_bettor
            );
            self.set_flow_state(&mut g, FlowState::PlayerTurn).await?;
        }
        Ok(())
    }

    /// Start the reveal phase after all bets are placed
    pub async fn start_reveal(&self, game_id: Uuid) -> Result<Vec<GameEvent>, GameServiceError> {
        let mut game = self
            .game_repo
            .get(game_id)
            .await?
            .ok_or(GameServiceError::NotFound)?;

        // Cancel any pending AI before revealing
        self.ai_scheduler.cancel(game_id);

        let events = Rules::start_reveal(&mut game)?;

        self.persistence.save_game(&game).await?;
        for event in &events {
            self.persistence.save_event(event).await?;
        }

        // Broadcast state update after revealing cards
        if let Some(hub) = &self.ws_hub {
            for player in &game.players {
                let visible_state = self.build_visible_state(&game, player.id);
                hub.send_to_player(
                    game.room_id,
                    player.id,
                    ServerMessage::StateUpdated { visible_state },
                )
                .await;
                // Broadcast cards_revealed (including winner and payout) so clients
                // can show who won and how many coins right at reveal time.
                if let Some(reveal_event) = events
                    .iter()
                    .find(|e| e.event_type == event_types::CARDS_REVEALED)
                {
                    hub.send_to_player(
                        game.room_id,
                        player.id,
                        ServerMessage::from_game_event(reveal_event)
                            .expect("cards_revealed should map to ServerMessage"),
                    )
                    .await;
                }
            }
        }

        Ok(events)
    }

    /// Continue from reveal phase to resolution and round end
    pub async fn continue_round(&self, game_id: Uuid) -> Result<Vec<GameEvent>, GameServiceError> {
        let mut game = self
            .game_repo
            .get(game_id)
            .await?
            .ok_or(GameServiceError::NotFound)?;

        let events = Rules::continue_from_reveal(&mut game)?;

        self.persistence.save_game(&game).await?;
        for event in &events {
            self.persistence.save_event(event).await?;
        }

        // Broadcast state update after resolution
        if let Some(hub) = &self.ws_hub {
            for player in &game.players {
                let visible_state = self.build_visible_state(&game, player.id);
                hub.send_to_player(
                    game.room_id,
                    player.id,
                    ServerMessage::StateUpdated { visible_state },
                )
                .await;
            }
        }

        // If a new round started and the current actor is AI, schedule it
        if game.phase == Phase::Action {
            if let Some(actor) = game.current_actor {
                if self.is_ai(&game, actor) {
                    debug_println!(
                        self,
                        "[DEBUG] continue_round: new round started, scheduling AI actor {}",
                        actor
                    );
                    self.schedule_ai_turn(game.id);
                }
            }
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

    pub async fn resolve_round(&self, game_id: Uuid) -> Result<Vec<GameEvent>, GameServiceError> {
        let mut game = self
            .game_repo
            .get(game_id)
            .await?
            .ok_or(GameServiceError::NotFound)?;

        // Cancel any pending AI before round resolution.
        self.ai_scheduler.cancel(game_id);

        let events = Rules::resolve_round(&mut game)?;

        self.persistence.save_game(&game).await?;
        for event in &events {
            self.persistence.save_event(event).await?;
        }

        // Broadcast state update after round resolution (includes Reveal phase)
        if let Some(hub) = &self.ws_hub {
            for player in &game.players {
                let visible_state = self.build_visible_state(&game, player.id);
                hub.send_to_player(
                    game.room_id,
                    player.id,
                    ServerMessage::StateUpdated { visible_state },
                )
                .await;
            }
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
        let mut game = self
            .game_repo
            .get(game_id)
            .await?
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
        let mut game = self
            .game_repo
            .get(game_id)
            .await?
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

    /// Set a player's controller (Human or AI). Aborts any pending AI for the
    /// game so a mode change cannot leave a stale task.
    pub async fn set_player_controller(
        &self,
        game_id: Uuid,
        player_id: Uuid,
        controller: PlayerController,
    ) -> Result<(), GameServiceError> {
        let mut game = self
            .game_repo
            .get(game_id)
            .await?
            .ok_or(GameServiceError::NotFound)?;

        let player = game
            .get_player_mut(player_id)
            .ok_or(GameServiceError::PlayerNotInGame)?;
        player.controller = controller;

        self.persistence.save_game(&game).await?;

        // A mode change invalidates any scheduled AI work.
        self.ai_scheduler.cancel(game_id);

        // If it's now an AI's turn, schedule it.
        let is_turn = match game.phase {
            Phase::Action => game.current_actor == Some(player_id),
            Phase::Betting => game.current_bettor == Some(player_id),
            _ => false,
        };
        if is_turn && controller.is_ai() {
            self.schedule_ai_turn(game.id);
        }

        Ok(())
    }

    pub async fn get_visible_state(
        &self,
        game_id: Uuid,
        player_id: Uuid,
    ) -> Result<Option<serde_json::Value>, GameServiceError> {
        let game = self
            .game_repo
            .get(game_id)
            .await?
            .ok_or(GameServiceError::NotFound)?;

        if game.get_player(player_id).is_none() {
            return Err(GameServiceError::PlayerNotInGame);
        }

        // Fetch room_code from room repository
        let room_code = self
            .room_repo
            .get(game.room_id)
            .await?
            .map(|r| r.code)
            .unwrap_or_else(|| "UNKNOWN".to_string());

        let mut visible = self.build_visible_state(&game, player_id);
        // Add room_code to the response
        if let Some(obj) = visible.as_object_mut() {
            obj.insert("room_code".to_string(), serde_json::json!(room_code));
        }

        Ok(Some(visible))
    }

    fn build_visible_state(&self, game: &Game, player_id: Uuid) -> serde_json::Value {
        let players: Vec<serde_json::Value> = game
            .players
            .iter()
            .map(|p| {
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
                    "controller": match p.controller {
                        PlayerController::Human => "human",
                        PlayerController::Ai { .. } => "ai",
                    },
                });

                // Show hand visibility rules:
                // 1. Always show to owner
                // 2. During Reveal/Resolution/RoundEnd/Finished: show hands of players who chose Fight
                let is_reveal_phase = game.phase == Phase::Reveal
                    || game.phase == Phase::Resolution
                    || game.phase == Phase::RoundEnd
                    || game.phase == Phase::Finished;
                let player_fought = p.bet == Some(BetDecision::Fight);
                let should_reveal_hand = p.id == player_id || (is_reveal_phase && player_fought);

                if should_reveal_hand {
                    obj["hand"] = serde_json::json!(p.hand.map(|c| c.value()));
                } else {
                    obj["hand"] = serde_json::json!(null);
                }

                // Pending draw is only visible to owner (temporary state during action phase)
                if p.id == player_id {
                    obj["pending_draw"] = serde_json::json!(p.pending_draw.map(|c| c.value()));
                } else {
                    obj["pending_draw"] = serde_json::json!(null);
                }

                // Show bet during and after betting phase
                // In Kobayakawa, betting decisions are public information
                let show_bet = game.phase == Phase::Betting
                    || game.phase == Phase::Reveal
                    || game.phase == Phase::Resolution
                    || game.phase == Phase::RoundEnd
                    || game.phase == Phase::Finished;
                obj["bet"] = if show_bet {
                    serde_json::json!(p.bet)
                } else {
                    serde_json::json!(null)
                };

                obj
            })
            .collect();

        serde_json::json!({
            "game_id": game.id,
            "room_id": game.room_id,
            "phase": game.phase,
            "flow_state": game.flow_state,
            "round": game.round,
            "deck_count": game.deck.len(),
            "discard_pile": game.discard_pile.iter().map(|c| c.value()).collect::<Vec<_>>(),
            "kobayakawa": game.kobayakawa.map(|c| c.value()),
            "pot": game.pot,
            "round_bets": game.round_bets,
            "current_actor": game.current_actor,
            "current_bettor": game.current_bettor,
            "starting_player": game.starting_player,
            "winner": game.winner,
            "final_winner": game.final_winner,
            "players": players,
            "is_my_turn": game.current_actor == Some(player_id) && game.phase == Phase::Action,
            "can_bet": game.phase == Phase::Betting
                && game.current_bettor == Some(player_id)
                && game.get_player(player_id).map(|p| p.coins > 0 && p.bet.is_none()).unwrap_or(false),
            "bet_cost": game.bet_cost(),
        })
    }

    pub async fn get_events(
        &self,
        game_id: Uuid,
        player_id: Uuid,
    ) -> Result<Vec<GameEvent>, GameServiceError> {
        let game = self
            .game_repo
            .get(game_id)
            .await?
            .ok_or(GameServiceError::NotFound)?;

        if game.get_player(player_id).is_none() {
            return Err(GameServiceError::PlayerNotInGame);
        }

        Ok(self.persistence.get_events(game_id).await?)
    }

    // ---- private helpers -------------------------------------------------

    async fn set_flow_state(
        &self,
        game: &mut Game,
        state: FlowState,
    ) -> Result<(), GameServiceError> {
        game.flow_state = state;
        game.updated_at = Utc::now();
        self.persistence.save_game(game).await?;

        // Broadcast state update to all players in the room via WebSocket
        if let Some(hub) = &self.ws_hub {
            // Send each player their own filtered view of the game state
            for player in &game.players {
                let visible_state = self.build_visible_state(game, player.id);
                hub.send_to_player(
                    game.room_id,
                    player.id,
                    ServerMessage::StateUpdated { visible_state },
                )
                .await;
            }
        }

        Ok(())
    }

    fn build_snapshot(&self, game: &Game, actor_id: Uuid) -> GameStateSnapshot {
        let self_player = game.get_player(actor_id).unwrap();
        let bets: Vec<(Uuid, BetDecision)> = game
            .players
            .iter()
            .filter_map(|p| p.bet.map(|b| (p.id, b)))
            .collect();
        ai::GameStateSnapshot {
            game_id: game.id,
            phase: game.phase,
            round: game.round,
            kobayakawa: game.kobayakawa.map(|c| c.value() as i32),
            pot: game.pot,
            is_betting: game.phase == Phase::Betting,
            current_bettor: game.current_bettor,
            bets,
            self_player_id: actor_id,
            self_hand: self_player.hand.map(|c| c.value() as i32),
            self_pending_draw: self_player.pending_draw.map(|c| c.value() as i32),
            self_bet: self_player.bet,
            self_coins: self_player.coins,
            players: game
                .players
                .iter()
                .map(|p| ai::AiPlayerView {
                    id: p.id,
                    seat: p.seat,
                    coins: p.coins,
                    has_acted: p.has_acted,
                    bet: p.bet,
                    is_ai: p.controller.is_ai(),
                    hand_visible: if p.id == actor_id {
                        p.hand.map(|c| c.value() as i32)
                    } else {
                        None
                    },
                })
                .collect(),
        }
    }

    fn legal_actions(&self, game: &Game, actor_id: Uuid) -> Vec<LegalAction> {
        // Mirror Rules::process_action validity for the Action phase.
        let player = match game.get_player(actor_id) {
            Some(p) => p,
            None => return vec![],
        };
        let mut legal = Vec::new();

        // If player has a pending draw, they must resolve it first
        if player.pending_draw.is_some() {
            legal.push(LegalAction::DrawAndDiscardKeepHand);
            legal.push(LegalAction::DrawAndDiscardKeepDrawn);
            return legal; // ← 只能選擇保留哪張牌
        }

        // If player hasn't acted yet, they can draw or replace kobayakawa
        if !player.has_acted {
            legal.push(LegalAction::DrawAndDiscardFirst);
            legal.push(LegalAction::ReplaceKobayakawa);
        }

        legal
    }

    fn legal_bets(&self, game: &Game, actor_id: Uuid) -> Vec<LegalBet> {
        let mut legal = vec![LegalBet::Pass];
        if let Some(p) = game.get_player(actor_id) {
            let cost = game.bet_cost();
            if p.coins >= cost || (game.is_round_7() && p.coins == 1 && cost == 2) {
                legal.push(LegalBet::Fight);
            }
        }
        legal
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::SqlitePool;

    async fn setup_test_db() -> SqlitePool {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        pool
    }

    #[tokio::test]
    async fn test_ai_strategy_choose_action() {
        let s = ai::HeuristicStrategy;
        let snap = ai::GameStateSnapshot {
            game_id: Uuid::new_v4(),
            phase: Phase::Action,
            round: 1,
            kobayakawa: Some(5),
            pot: 0,
            is_betting: false,
            current_bettor: None,
            bets: vec![],
            self_player_id: Uuid::new_v4(),
            self_hand: Some(3),
            self_pending_draw: Some(9),
            self_bet: None,
            self_coins: 4,
            players: vec![],
        };
        let d = s.choose_action(
            &snap,
            &[
                ai::LegalAction::DrawAndDiscardKeepHand,
                ai::LegalAction::DrawAndDiscardKeepDrawn,
            ],
        );
        assert!(matches!(d, ai::LegalAction::DrawAndDiscardKeepDrawn));
    }

    #[tokio::test]
    async fn test_ai_scheduler_cancel() {
        let scheduler = AiScheduler::new();
        let game_id = Uuid::new_v4();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<()>();
        scheduler.spawn(game_id, Duration::from_millis(50), async move {
            let _ = tx.send(());
        });
        // Cancel before it fires.
        scheduler.cancel(game_id);
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert!(rx.try_recv().is_err(), "cancelled AI task should not run");
    }

    #[tokio::test]
    async fn test_ai_debug_toggle() {
        ai::AiDebug::set_enabled(true);
        assert!(ai::AiDebug::enabled());
        ai::AiDebug::set_enabled(false);
    }
}

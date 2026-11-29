use crate::domain::phase::Phase;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameEvent {
    pub id: Uuid,
    pub game_id: Uuid,
    pub round: u8,
    pub phase: Phase,
    pub event_type: String,
    pub payload: Value,
    pub created_at: DateTime<Utc>,
}

impl GameEvent {
    pub fn new(game_id: Uuid, round: u8, phase: Phase, event_type: String, payload: Value) -> Self {
        Self {
            id: Uuid::new_v4(),
            game_id,
            round,
            phase,
            event_type,
            payload,
            created_at: Utc::now(),
        }
    }
}

// Event type constants
pub mod event_types {
    pub const STATE_UPDATED: &str = "state_updated";
    pub const ROOM_UPDATED: &str = "room_updated";
    pub const PLAYER_JOINED: &str = "player_joined";
    pub const PLAYER_LEFT: &str = "player_left";
    pub const GAME_STARTED: &str = "game_started";
    pub const PHASE_CHANGED: &str = "phase_changed";
    pub const TURN_CHANGED: &str = "turn_changed";
    pub const CARD_DRAWN: &str = "card_drawn";
    pub const CARD_DISCARDED: &str = "card_discarded";
    pub const KOBAYAKAWA_REPLACED: &str = "kobayakawa_replaced";
    pub const BET_SUBMITTED: &str = "bet_submitted";
    pub const ALL_BETS_SUBMITTED: &str = "all_bets_submitted";
    pub const CARDS_REVEALED: &str = "cards_revealed";
    pub const ROUND_RESOLVED: &str = "round_resolved";
    pub const GAME_FINISHED: &str = "game_finished";
    pub const ERROR: &str = "error";
    pub const PLAYER_DISCONNECTED: &str = "player_disconnected";
    pub const PLAYER_RECONNECTED: &str = "player_reconnected";
    pub const HOST_CHANGED: &str = "host_changed";
    pub const PLAYER_READY: &str = "player_ready";
    pub const ACTION_TIMEOUT: &str = "action_timeout";
    pub const BET_TIMEOUT: &str = "bet_timeout";
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::phase::Phase;

    #[test]
    fn test_game_event_creation() {
        let game_id = Uuid::new_v4();
        let event = GameEvent::new(
            game_id,
            1,
            Phase::Action,
            event_types::CARD_DRAWN.to_string(),
            serde_json::json!({"player_id": Uuid::new_v4(), "card": 5}),
        );
        assert_eq!(event.game_id, game_id);
        assert_eq!(event.round, 1);
        assert_eq!(event.phase, Phase::Action);
        assert_eq!(event.event_type, event_types::CARD_DRAWN);
    }
}

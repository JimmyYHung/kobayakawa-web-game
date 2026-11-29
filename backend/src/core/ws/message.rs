use crate::domain::action::{Action, BetDecision};
use crate::domain::event::GameEvent;
use crate::domain::phase::Phase;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

// Client -> Server messages
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    // Room messages
    JoinRoom {
        room_code: String,
        player_name: String,
    },
    LeaveRoom,
    SetReady {
        ready: bool,
    },
    StartGame,
    UpdateSettings {
        settings: Value,
    },

    // Game messages
    Action {
        request_id: Uuid,
        action: Action,
    },
    Bet {
        request_id: Uuid,
        decision: BetDecision,
    },
    RequestState,
    RequestEvents,

    // Ping/Pong
    Ping,
}

// Server -> Client messages
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    // Room events
    RoomUpdated {
        room: Value,
    },
    PlayerJoined {
        player: Value,
    },
    PlayerLeft {
        player_id: Uuid,
        new_host: Option<Uuid>,
    },
    HostChanged {
        new_host_id: Uuid,
    },
    PlayerReady {
        player_id: Uuid,
        ready: bool,
    },

    // Game events
    GameStarted {
        game_id: Uuid,
    },
    PhaseChanged {
        phase: Phase,
        round: u8,
    },
    TurnChanged {
        current_actor: Option<Uuid>,
        player_id: Option<Uuid>,
    },
    CardDrawn {
        player_id: Uuid,
        card: Option<u8>,
        visible_to: Uuid,
    },
    CardDiscarded {
        player_id: Uuid,
        discarded_card: u8,
        kept_card: u8,
    },
    KobayakawaReplaced {
        old_kobayakawa: Option<u8>,
        new_kobayakawa: u8,
    },
    BetSubmitted {
        player_id: Uuid,
        decision: BetDecision,
    },
    AllBetsSubmitted,
    CardsRevealed {
        revealed: Vec<Value>,
        winner: Option<Uuid>,
        winner_seat: Option<u8>,
        pot_awarded: u8,
    },
    RoundResolved {
        winner: Option<Uuid>,
        details: Value,
    },
    GameFinished {
        winner: Option<Uuid>,
        final_scores: Vec<Value>,
    },

    // State updates
    StateUpdated {
        visible_state: Value,
    },

    // Errors
    Error {
        code: String,
        message: String,
        request_id: Option<Uuid>,
    },

    // Pong
    Pong,
}

impl ServerMessage {
    pub fn from_game_event(event: &GameEvent) -> Option<Self> {
        match event.event_type.as_str() {
            "room_updated" => Some(ServerMessage::RoomUpdated {
                room: event.payload.clone(),
            }),
            "player_joined" => Some(ServerMessage::PlayerJoined {
                player: event.payload.clone(),
            }),
            "player_left" => Some(ServerMessage::PlayerLeft {
                player_id: event.payload["player_id"]
                    .as_str()
                    .and_then(|s| Uuid::parse_str(s).ok())
                    .unwrap(),
                new_host: event.payload["new_host"]
                    .as_str()
                    .and_then(|s| Uuid::parse_str(s).ok()),
            }),
            "game_started" => Some(ServerMessage::GameStarted {
                game_id: event.game_id,
            }),
            "phase_changed" => Some(ServerMessage::PhaseChanged {
                phase: event.phase,
                round: event.round,
            }),
            "turn_changed" => Some(ServerMessage::TurnChanged {
                current_actor: event.payload["current_actor"]
                    .as_str()
                    .and_then(|s| Uuid::parse_str(s).ok()),
                player_id: event.payload["player_id"]
                    .as_str()
                    .and_then(|s| Uuid::parse_str(s).ok()),
            }),
            "card_drawn" => Some(ServerMessage::CardDrawn {
                player_id: event.payload["player_id"]
                    .as_str()
                    .and_then(|s| Uuid::parse_str(s).ok())
                    .unwrap(),
                card: event.payload["card"].as_u64().map(|v| v as u8),
                visible_to: event.payload["visible_to"]
                    .as_str()
                    .and_then(|s| Uuid::parse_str(s).ok())
                    .unwrap(),
            }),
            "card_discarded" => Some(ServerMessage::CardDiscarded {
                player_id: event.payload["player_id"]
                    .as_str()
                    .and_then(|s| Uuid::parse_str(s).ok())
                    .unwrap(),
                discarded_card: event.payload["discarded_card"].as_u64().unwrap() as u8,
                kept_card: event.payload["kept_card"].as_u64().unwrap() as u8,
            }),
            "kobayakawa_replaced" => Some(ServerMessage::KobayakawaReplaced {
                old_kobayakawa: event.payload["old_kobayakawa"].as_u64().map(|v| v as u8),
                new_kobayakawa: event.payload["new_kobayakawa"].as_u64().unwrap() as u8,
            }),
            "bet_submitted" => Some(ServerMessage::BetSubmitted {
                player_id: event.payload["player_id"]
                    .as_str()
                    .and_then(|s| Uuid::parse_str(s).ok())
                    .unwrap(),
                decision: match event.payload["decision"].as_str().unwrap_or("pass") {
                    "fight" => BetDecision::Fight,
                    _ => BetDecision::Pass,
                },
            }),
            "all_bets_submitted" => Some(ServerMessage::AllBetsSubmitted),
            "cards_revealed" => Some(ServerMessage::CardsRevealed {
                revealed: event.payload["revealed"]
                    .as_array()
                    .unwrap_or(&vec![])
                    .clone(),
                winner: event.payload["winner"]
                    .as_str()
                    .and_then(|s| Uuid::parse_str(s).ok()),
                winner_seat: event.payload["winner_seat"].as_u64().map(|v| v as u8),
                pot_awarded: event.payload["pot_awarded"].as_u64().unwrap_or(0) as u8,
            }),
            "round_resolved" => Some(ServerMessage::RoundResolved {
                winner: event.payload["winner"]
                    .as_str()
                    .and_then(|s| Uuid::parse_str(s).ok()),
                details: event.payload.clone(),
            }),
            "game_finished" => Some(ServerMessage::GameFinished {
                winner: event.payload["winner"]
                    .as_str()
                    .and_then(|s| Uuid::parse_str(s).ok()),
                final_scores: event.payload["final_scores"]
                    .as_array()
                    .unwrap_or(&vec![])
                    .clone(),
            }),
            _ => None,
        }
    }
}

// Connection info
#[derive(Debug, Clone)]
pub struct ConnectionInfo {
    pub player_id: Uuid,
    pub room_id: Uuid,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::action::Action;

    #[test]
    fn test_client_message_serialization() {
        let msg = ClientMessage::Action {
            request_id: Uuid::new_v4(),
            action: Action::draw_first_step(),
        };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("draw_and_discard"));
    }

    #[test]
    fn test_server_message_from_event() {
        // Test that we can construct server messages
        let msg = ServerMessage::StateUpdated {
            visible_state: serde_json::json!({"test": true}),
        };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("state_updated"));
    }
}

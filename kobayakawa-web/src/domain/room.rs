use crate::domain::game::Game;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Room {
    pub id: Uuid,
    pub code: String,
    pub host_player_id: Option<Uuid>,
    pub status: RoomStatus,
    pub max_players: u8,
    pub settings: RoomSettings,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoomStatus {
    Waiting,
    InProgress,
    Finished,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomSettings {
    /// When no one bets in a round, who becomes the next starting player?
    /// true = keep current starting player, false = next player clockwise
    #[serde(default = "default_keep_starting_player")]
    pub keep_starting_player_on_no_bet: bool,

    /// Tiebreaker for final winner when coins are equal
    /// "host" = host wins, "shared" = shared victory
    #[serde(default = "default_tiebreaker")]
    pub final_tiebreaker: FinalTiebreaker,

    /// Whether to adjust pot to 2 coins at round 7 if different
    #[serde(default = "default_true")]
    pub adjust_pot_at_round_7: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FinalTiebreaker {
    Host,
    Shared,
}

fn default_keep_starting_player() -> bool {
    true
}

fn default_tiebreaker() -> FinalTiebreaker {
    FinalTiebreaker::Host
}

fn default_true() -> bool {
    true
}

impl Default for RoomSettings {
    fn default() -> Self {
        Self {
            keep_starting_player_on_no_bet: default_keep_starting_player(),
            final_tiebreaker: default_tiebreaker(),
            adjust_pot_at_round_7: default_true(),
        }
    }
}

impl Room {
    pub fn new(code: String, host_id: Uuid, max_players: u8) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            code,
            host_player_id: Some(host_id),
            status: RoomStatus::Waiting,
            max_players,
            settings: RoomSettings::default(),
            created_at: now,
            updated_at: now,
        }
    }

    pub fn is_full(&self, player_count: usize) -> bool {
        player_count >= self.max_players as usize
    }

    pub fn can_start(&self, player_count: usize) -> bool {
        player_count >= 3 && player_count <= self.max_players as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_room_creation() {
        let host_id = Uuid::new_v4();
        let room = Room::new("ABC123".to_string(), host_id, 4);
        assert_eq!(room.code, "ABC123");
        assert_eq!(room.host_player_id, Some(host_id));
        assert_eq!(room.max_players, 4);
        assert_eq!(room.status, RoomStatus::Waiting);
    }

    #[test]
    fn test_room_can_start() {
        let room = Room::new("ABC123".to_string(), Uuid::new_v4(), 4);
        assert!(!room.can_start(2));
        assert!(room.can_start(3));
        assert!(room.can_start(4));
        assert!(!room.can_start(5));
    }
}
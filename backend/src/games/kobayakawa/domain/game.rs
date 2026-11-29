use crate::domain::card::Card;
use crate::domain::phase::{FlowState, Phase};
use crate::domain::player::Player;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    pub id: Uuid,
    pub room_id: Uuid,
    pub phase: Phase,
    pub flow_state: FlowState,
    pub round: u8,
    pub deck: Vec<Card>,
    pub discard_pile: Vec<Card>,
    pub kobayakawa: Option<Card>,
    pub players: Vec<Player>,
    pub pot: u8,
    pub round_bets: u8,
    pub current_actor: Option<Uuid>,
    pub current_bettor: Option<Uuid>,
    pub starting_player: Option<Uuid>,
    pub winner: Option<Uuid>,
    pub final_winner: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Game {
    pub fn new(room_id: Uuid, players: Vec<Player>) -> Self {
        let now = Utc::now();
        let deck = Card::all_cards();
        // Shuffle will be done by rules module
        Self {
            id: Uuid::new_v4(),
            room_id,
            phase: Phase::Setup,
            flow_state: FlowState::PlayerTurn,
            round: 1,
            deck,
            discard_pile: Vec::new(),
            kobayakawa: None,
            players,
            pot: 8,
            round_bets: 0,
            current_actor: None,
            current_bettor: None,
            starting_player: None,
            winner: None,
            final_winner: None,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn get_player(&self, player_id: Uuid) -> Option<&Player> {
        self.players.iter().find(|p| p.id == player_id)
    }

    pub fn get_player_mut(&mut self, player_id: Uuid) -> Option<&mut Player> {
        self.players.iter_mut().find(|p| p.id == player_id)
    }

    pub fn get_player_by_seat(&self, seat: u8) -> Option<&Player> {
        self.players.iter().find(|p| p.seat == seat)
    }

    pub fn get_player_mut_by_seat(&mut self, seat: u8) -> Option<&mut Player> {
        self.players.iter_mut().find(|p| p.seat == seat)
    }

    pub fn next_seat(&self, seat: u8) -> u8 {
        let max_seat = self.players.len() as u8;
        if seat >= max_seat {
            1
        } else {
            seat + 1
        }
    }

    pub fn player_count(&self) -> usize {
        self.players.len()
    }

    pub fn is_round_7(&self) -> bool {
        self.round == 7
    }

    pub fn bet_cost(&self) -> u8 {
        if self.is_round_7() {
            2
        } else {
            1
        }
    }

    pub fn round_reward(&self) -> u8 {
        if self.is_round_7() {
            2
        } else {
            1
        }
    }

    pub fn acting_players(&self) -> Vec<&Player> {
        let mut players: Vec<_> = self.players.iter().collect();
        players.sort_by_key(|p| p.seat);
        players
    }

    pub fn betting_players(&self) -> Vec<&Player> {
        self.players.iter().filter(|p| p.coins > 0).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::player::Player;

    #[test]
    fn test_game_creation() {
        let room_id = Uuid::new_v4();
        let players = vec![
            Player::new(Uuid::new_v4(), 1, "A".to_string()),
            Player::new(Uuid::new_v4(), 2, "B".to_string()),
            Player::new(Uuid::new_v4(), 3, "C".to_string()),
        ];
        let game = Game::new(room_id, players);
        assert_eq!(game.room_id, room_id);
        assert_eq!(game.round, 1);
        assert_eq!(game.phase, Phase::Setup);
        assert_eq!(game.flow_state, FlowState::PlayerTurn);
        assert_eq!(game.pot, 8);
        assert_eq!(game.deck.len(), Card::MAX_VALUE as usize);
        assert_eq!(game.players.len(), 3);
    }

    #[test]
    fn test_next_seat() {
        let room_id = Uuid::new_v4();
        let players = vec![
            Player::new(Uuid::new_v4(), 1, "A".to_string()),
            Player::new(Uuid::new_v4(), 2, "B".to_string()),
            Player::new(Uuid::new_v4(), 3, "C".to_string()),
        ];
        let game = Game::new(room_id, players);
        assert_eq!(game.next_seat(1), 2);
        assert_eq!(game.next_seat(2), 3);
        assert_eq!(game.next_seat(3), 1);
    }

    #[test]
    fn test_bet_cost_and_reward() {
        let room_id = Uuid::new_v4();
        let players = vec![Player::new(Uuid::new_v4(), 1, "A".to_string())];
        let mut game = Game::new(room_id, players);

        game.round = 1;
        assert_eq!(game.bet_cost(), 1);
        assert_eq!(game.round_reward(), 1);

        game.round = 6;
        assert_eq!(game.bet_cost(), 1);
        assert_eq!(game.round_reward(), 1);

        game.round = 7;
        assert_eq!(game.bet_cost(), 2);
        assert_eq!(game.round_reward(), 2);
    }
}

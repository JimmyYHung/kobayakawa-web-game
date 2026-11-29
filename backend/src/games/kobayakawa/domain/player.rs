use crate::domain::card::Card;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PlayerController {
    #[default]
    Human,
    Ai {
        strategy: u8,
    },
}

impl PlayerController {
    pub fn is_ai(&self) -> bool {
        matches!(self, PlayerController::Ai { .. })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BetDecision {
    Fight,
    Pass,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    pub id: Uuid,
    pub seat: u8,
    pub name: String,
    pub connected: bool,
    pub coins: u8,
    pub hand: Option<Card>,
    pub pending_draw: Option<Card>,
    pub discarded: Vec<Card>,
    pub has_acted: bool,
    pub bet: Option<BetDecision>,
    pub rounds_won: u8,
    pub is_ready: bool,
    pub controller: PlayerController,
}

impl Player {
    pub fn new(id: Uuid, seat: u8, name: String) -> Self {
        Self {
            id,
            seat,
            name,
            connected: true,
            coins: 4,
            hand: None,
            pending_draw: None,
            discarded: Vec::new(),
            has_acted: false,
            bet: None,
            rounds_won: 0,
            is_ready: false,
            controller: PlayerController::default(),
        }
    }

    pub fn can_bet(&self, round: u8) -> bool {
        let cost = if round == 7 { 2 } else { 1 };
        self.coins >= cost || (round == 7 && self.coins == 1)
    }

    pub fn bet_cost(&self, round: u8) -> u8 {
        if round == 7 {
            2
        } else {
            1
        }
    }

    pub fn reset_for_round(&mut self) {
        self.has_acted = false;
        self.bet = None;
        self.pending_draw = None;
    }

    pub fn reset_for_game(&mut self) {
        self.coins = 4;
        self.hand = None;
        self.pending_draw = None;
        self.discarded.clear();
        self.has_acted = false;
        self.bet = None;
        self.rounds_won = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_player_creation() {
        let id = Uuid::new_v4();
        let player = Player::new(id, 1, "Test".to_string());
        assert_eq!(player.id, id);
        assert_eq!(player.seat, 1);
        assert_eq!(player.name, "Test");
        assert_eq!(player.coins, 4);
        assert!(player.hand.is_none());
    }

    #[test]
    fn test_can_bet() {
        let mut player = Player::new(Uuid::new_v4(), 1, "Test".to_string());

        // Round 1-6: need at least 1 coin
        player.coins = 0;
        assert!(!player.can_bet(1));
        player.coins = 1;
        assert!(player.can_bet(1));
        player.coins = 4;
        assert!(player.can_bet(1));

        // Round 7: need at least 2 coins, or 1 coin if that's all they have
        player.coins = 0;
        assert!(!player.can_bet(7));
        player.coins = 1;
        assert!(player.can_bet(7));
        player.coins = 2;
        assert!(player.can_bet(7));
    }

    #[test]
    fn test_bet_cost() {
        let player = Player::new(Uuid::new_v4(), 1, "Test".to_string());
        assert_eq!(player.bet_cost(1), 1);
        assert_eq!(player.bet_cost(6), 1);
        assert_eq!(player.bet_cost(7), 2);
    }

    #[test]
    fn test_bet_decision_serialization() {
        // Test that BetDecision serializes to lowercase
        let fight = BetDecision::Fight;
        let pass = BetDecision::Pass;
        
        let fight_json = serde_json::to_string(&fight).unwrap();
        let pass_json = serde_json::to_string(&pass).unwrap();
        
        assert_eq!(fight_json, r#""fight""#);
        assert_eq!(pass_json, r#""pass""#);
        
        // Test deserialization from lowercase
        let fight_from_json: BetDecision = serde_json::from_str(r#""fight""#).unwrap();
        let pass_from_json: BetDecision = serde_json::from_str(r#""pass""#).unwrap();
        
        assert_eq!(fight, fight_from_json);
        assert_eq!(pass, pass_from_json);
    }
}

use crate::domain::action::Action;
use rand::seq::SliceRandom;
use rand::Rng;
use uuid::Uuid;

/// Read-only snapshot handed to an AI strategy. Hand of other players is None.
#[derive(Debug, Clone, PartialEq)]
pub struct GameStateSnapshot {
    pub game_id: Uuid,
    pub phase: crate::domain::phase::Phase,
    pub round: u8,
    pub kobayakawa: Option<i32>,
    pub pot: u8,
    pub self_player_id: Uuid,
    pub self_hand: Option<i32>,
    pub self_pending_draw: Option<i32>,
    pub self_coins: u8,
    pub players: Vec<AiPlayerView>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AiPlayerView {
    pub id: Uuid,
    pub seat: u8,
    pub coins: u8,
    pub has_acted: bool,
    pub bet: Option<crate::domain::player::BetDecision>,
    pub is_ai: bool,
    pub hand_visible: Option<i32>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LegalAction {
    DrawAndDiscardFirst,
    DrawAndDiscardKeepHand,
    DrawAndDiscardKeepDrawn,
    ReplaceKobayakawa,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AiDecision {
    Action(Action),
    Bet(crate::domain::player::BetDecision),
}

pub trait AiStrategy: Send + Sync {
    fn name(&self) -> &'static str;
    fn choose_action(&self, snapshot: &GameStateSnapshot, legal: &[LegalAction]) -> LegalAction;
    fn choose_bet(&self, snapshot: &GameStateSnapshot) -> crate::domain::player::BetDecision;
}

pub struct RandomStrategy<R: Rng + Send> {
    rng: std::sync::Mutex<R>,
}

impl<R: Rng + Send> RandomStrategy<R> {
    pub fn new(rng: R) -> Self {
        Self { rng: std::sync::Mutex::new(rng) }
    }
}

impl<R: Rng + Send + 'static> AiStrategy for RandomStrategy<R> {
    fn name(&self) -> &'static str { "random" }
    fn choose_action(&self, _snapshot: &GameStateSnapshot, legal: &[LegalAction]) -> LegalAction {
        let mut rng = self.rng.lock().unwrap();
        legal.choose(&mut *rng).cloned().unwrap_or(LegalAction::DrawAndDiscardFirst)
    }
    fn choose_bet(&self, _snapshot: &GameStateSnapshot) -> crate::domain::player::BetDecision {
        let mut rng = self.rng.lock().unwrap();
        if rng.gen_bool(0.5) {
            crate::domain::player::BetDecision::Fight
        } else {
            crate::domain::player::BetDecision::Pass
        }
    }
}

/// Heuristic: prefer keeping higher card; bet fight if hand >= 8.
pub struct HeuristicStrategy;

impl AiStrategy for HeuristicStrategy {
    fn name(&self) -> &'static str { "heuristic" }
    fn choose_action(&self, snapshot: &GameStateSnapshot, legal: &[LegalAction]) -> LegalAction {
        // If a pending draw exists, decide keep based on value.
        if snapshot.self_pending_draw.is_some() {
            let hand = snapshot.self_hand.unwrap_or(0);
            let drawn = snapshot.self_pending_draw.unwrap();
            if drawn >= hand {
                return LegalAction::DrawAndDiscardKeepDrawn;
            } else {
                return LegalAction::DrawAndDiscardKeepHand;
            }
        }
        // Prefer replace kobayakawa if kobayakawa low? default draw.
        if legal.contains(&LegalAction::ReplaceKobayakawa) && snapshot.kobayakawa.unwrap_or(0) <= 3 {
            return LegalAction::ReplaceKobayakawa;
        }
        LegalAction::DrawAndDiscardFirst
    }
    fn choose_bet(&self, snapshot: &GameStateSnapshot) -> crate::domain::player::BetDecision {
        if snapshot.self_hand.unwrap_or(0) >= 8 {
            crate::domain::player::BetDecision::Fight
        } else {
            crate::domain::player::BetDecision::Pass
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn snap(hand: Option<i32>, pending: Option<i32>) -> GameStateSnapshot {
        GameStateSnapshot {
            game_id: Uuid::new_v4(),
            phase: crate::domain::phase::Phase::Action,
            round: 1,
            kobayakawa: Some(5),
            pot: 0,
            self_player_id: Uuid::new_v4(),
            self_hand: hand,
            self_pending_draw: pending,
            self_coins: 4,
            players: vec![],
        }
    }

    #[test]
    fn heuristic_keeps_higher() {
        let s = HeuristicStrategy;
        let snap = snap(Some(3), Some(9));
        let d = s.choose_action(&snap, &[LegalAction::DrawAndDiscardKeepHand, LegalAction::DrawAndDiscardKeepDrawn]);
        assert!(matches!(d, LegalAction::DrawAndDiscardKeepDrawn));
    }

    #[test]
    fn heuristic_bets_on_high_hand() {
        let s = HeuristicStrategy;
        let snap = snap(Some(9), None);
        assert_eq!(s.choose_bet(&snap), crate::domain::player::BetDecision::Fight);
    }

    #[test]
    fn random_picks_legal() {
        let rng = StdRng::seed_from_u64(1);
        let s = RandomStrategy::new(rng);
        let snap = snap(Some(3), None);
        let legal = vec![LegalAction::DrawAndDiscardFirst, LegalAction::ReplaceKobayakawa];
        let d = s.choose_action(&snap, &legal);
        assert!(legal.contains(&d));
    }
}
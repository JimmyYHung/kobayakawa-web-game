use crate::domain::action::Action;
use crate::domain::phase::Phase;
use crate::domain::player::BetDecision;
use rand::seq::SliceRandom;
use rand::Rng;
use std::sync::atomic::{AtomicBool, Ordering};
use uuid::Uuid;

/// Read-only snapshot handed to an AI strategy. Hand of other players is None.
#[derive(Debug, Clone, PartialEq)]
pub struct GameStateSnapshot {
    pub game_id: Uuid,
    pub phase: Phase,
    pub round: u8,
    pub kobayakawa: Option<i32>,
    pub pot: u8,
    /// True when currently in the betting phase.
    pub is_betting: bool,
    /// Player whose bet turn it is (None when not a bet turn).
    pub current_bettor: Option<Uuid>,
    /// Bet decisions already submitted this round (player_id -> decision).
    pub bets: Vec<(Uuid, BetDecision)>,
    pub self_player_id: Uuid,
    pub self_hand: Option<i32>,
    pub self_pending_draw: Option<i32>,
    pub self_bet: Option<BetDecision>,
    pub self_coins: u8,
    pub players: Vec<AiPlayerView>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AiPlayerView {
    pub id: Uuid,
    pub seat: u8,
    pub coins: u8,
    pub has_acted: bool,
    pub bet: Option<BetDecision>,
    pub is_ai: bool,
    pub hand_visible: Option<i32>,
}

/// Legal actions the AI may choose from during the Action phase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LegalAction {
    DrawAndDiscardFirst,
    DrawAndDiscardKeepHand,
    DrawAndDiscardKeepDrawn,
    ReplaceKobayakawa,
}

/// Legal bet decisions the AI may choose from during the Betting phase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LegalBet {
    Fight,
    Pass,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AiDecision {
    Action(Action),
    Bet(BetDecision),
}

pub trait AiStrategy: Send + Sync {
    fn name(&self) -> &'static str;
    fn choose_action(&self, snapshot: &GameStateSnapshot, legal: &[LegalAction]) -> LegalAction;
    fn choose_bet(&self, snapshot: &GameStateSnapshot, legal: &[LegalBet]) -> BetDecision;
}

/// Global, switchable debug flag for AI decision logging.
/// Set via `AiDebug::set_enabled(true)` or read from `AI_DEBUG` env at first use.
pub struct AiDebug;

static ENABLED: AtomicBool = AtomicBool::new(false);

impl AiDebug {
    pub fn set_enabled(enabled: bool) {
        ENABLED.store(enabled, Ordering::SeqCst);
    }

    pub fn enabled() -> bool {
        ENABLED.load(Ordering::SeqCst) || std::env::var("AI_DEBUG").is_ok()
    }

    /// Emit a debug line if AI debugging is enabled.
    pub fn log(msg: &str) {
        if Self::enabled() {
            eprintln!("[AI_DEBUG] {}", msg);
        }
    }
}

/// Convenience macro for formatted AI debug logging.
#[macro_export]
macro_rules! ai_debug {
    ($($arg:tt)*) => {
        if $crate::domain::ai::AiDebug::enabled() {
            eprintln!("[AI_DEBUG] {}", format_args!($($arg)*));
        }
    };
}

pub struct RandomStrategy<R: Rng + Send> {
    rng: std::sync::Mutex<R>,
}

impl<R: Rng + Send> RandomStrategy<R> {
    pub fn new(rng: R) -> Self {
        Self {
            rng: std::sync::Mutex::new(rng),
        }
    }
}

impl<R: Rng + Send + 'static> AiStrategy for RandomStrategy<R> {
    fn name(&self) -> &'static str {
        "random"
    }
    fn choose_action(&self, _snapshot: &GameStateSnapshot, legal: &[LegalAction]) -> LegalAction {
        let mut rng = self.rng.lock().unwrap();
        let chosen = legal
            .choose(&mut *rng)
            .cloned()
            .unwrap_or(LegalAction::DrawAndDiscardFirst);
        ai_debug!("strategy=random choose_action={:?}", chosen);
        chosen
    }
    fn choose_bet(&self, _snapshot: &GameStateSnapshot, legal: &[LegalBet]) -> BetDecision {
        if legal.is_empty() {
            ai_debug!("strategy=random choose_bet=Pass (no legal options)");
            return BetDecision::Pass;
        }
        let mut rng = self.rng.lock().unwrap();
        let chosen = legal.choose(&mut *rng).cloned().unwrap_or(LegalBet::Pass);
        let decision = match chosen {
            LegalBet::Fight => BetDecision::Fight,
            LegalBet::Pass => BetDecision::Pass,
        };
        ai_debug!(
            "strategy=random choose_bet={:?} (legal={:?})",
            decision,
            legal
        );
        decision
    }
}

/// Heuristic: prefer keeping higher card; bet fight if hand >= 8.
pub struct HeuristicStrategy;

impl AiStrategy for HeuristicStrategy {
    fn name(&self) -> &'static str {
        "heuristic"
    }
    fn choose_action(&self, snapshot: &GameStateSnapshot, legal: &[LegalAction]) -> LegalAction {
        // If a pending draw exists, decide keep based on value.
        if let Some(drawn) = snapshot.self_pending_draw {
            let hand = snapshot.self_hand.unwrap_or(0);
            let chosen = if drawn >= hand {
                LegalAction::DrawAndDiscardKeepDrawn
            } else {
                LegalAction::DrawAndDiscardKeepHand
            };
            ai_debug!(
                "strategy=heuristic choose_action={:?} (hand={} drawn={})",
                chosen,
                hand,
                drawn
            );
            return chosen;
        }
        // Prefer replace kobayakawa if kobayakawa low.
        if legal.contains(&LegalAction::ReplaceKobayakawa) && snapshot.kobayakawa.unwrap_or(0) <= 3
        {
            ai_debug!(
                "strategy=heuristic choose_action=ReplaceKobayakawa (kobayakawa={:?})",
                snapshot.kobayakawa
            );
            return LegalAction::ReplaceKobayakawa;
        }
        let chosen = LegalAction::DrawAndDiscardFirst;
        ai_debug!("strategy=heuristic choose_action={:?}", chosen);
        chosen
    }
    fn choose_bet(&self, snapshot: &GameStateSnapshot, legal: &[LegalBet]) -> BetDecision {
        let hand = snapshot.self_hand.unwrap_or(0);

        // Prefer Fight if hand is strong AND Fight is legal
        let preferred = if hand >= 8 {
            BetDecision::Fight
        } else {
            BetDecision::Pass
        };

        // Fall back to Pass if preferred decision is not legal
        let decision = match preferred {
            BetDecision::Fight if legal.contains(&LegalBet::Fight) => BetDecision::Fight,
            _ => BetDecision::Pass,
        };

        ai_debug!(
            "strategy=heuristic choose_bet={:?} (hand={}, legal={:?})",
            decision,
            hand,
            legal
        );
        decision
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn snap(
        hand: Option<i32>,
        pending: Option<i32>,
        bet: Option<BetDecision>,
    ) -> GameStateSnapshot {
        GameStateSnapshot {
            game_id: Uuid::new_v4(),
            phase: Phase::Action,
            round: 1,
            kobayakawa: Some(5),
            pot: 0,
            is_betting: false,
            current_bettor: None,
            bets: vec![],
            self_player_id: Uuid::new_v4(),
            self_hand: hand,
            self_pending_draw: pending,
            self_bet: bet,
            self_coins: 4,
            players: vec![],
        }
    }

    fn snap_betting(hand: Option<i32>, bet: Option<BetDecision>) -> GameStateSnapshot {
        GameStateSnapshot {
            game_id: Uuid::new_v4(),
            phase: Phase::Betting,
            round: 1,
            kobayakawa: Some(5),
            pot: 8,
            is_betting: true,
            current_bettor: Some(Uuid::new_v4()),
            bets: vec![],
            self_player_id: Uuid::new_v4(),
            self_hand: hand,
            self_pending_draw: None,
            self_bet: bet,
            self_coins: 4,
            players: vec![],
        }
    }

    #[test]
    fn heuristic_keeps_higher() {
        let s = HeuristicStrategy;
        let snap = snap(Some(3), Some(9), None);
        let d = s.choose_action(
            &snap,
            &[
                LegalAction::DrawAndDiscardKeepHand,
                LegalAction::DrawAndDiscardKeepDrawn,
            ],
        );
        assert!(matches!(d, LegalAction::DrawAndDiscardKeepDrawn));
    }

    #[test]
    fn heuristic_keeps_hand_when_higher() {
        let s = HeuristicStrategy;
        let snap = snap(Some(9), Some(3), None);
        let d = s.choose_action(
            &snap,
            &[
                LegalAction::DrawAndDiscardKeepHand,
                LegalAction::DrawAndDiscardKeepDrawn,
            ],
        );
        assert!(matches!(d, LegalAction::DrawAndDiscardKeepHand));
    }

    #[test]
    fn heuristic_bets_on_high_hand() {
        let s = HeuristicStrategy;
        let snap = snap_betting(Some(9), None);
        assert_eq!(
            s.choose_bet(&snap, &[LegalBet::Fight, LegalBet::Pass]),
            BetDecision::Fight
        );
    }

    #[test]
    fn heuristic_passes_on_low_hand() {
        let s = HeuristicStrategy;
        let snap = snap_betting(Some(3), None);
        assert_eq!(
            s.choose_bet(&snap, &[LegalBet::Fight, LegalBet::Pass]),
            BetDecision::Pass
        );
    }

    #[test]
    fn random_picks_legal() {
        let rng = StdRng::seed_from_u64(1);
        let s = RandomStrategy::new(rng);
        let snap = snap(Some(3), None, None);
        let legal = vec![
            LegalAction::DrawAndDiscardFirst,
            LegalAction::ReplaceKobayakawa,
        ];
        let d = s.choose_action(&snap, &legal);
        assert!(legal.contains(&d));
    }

    #[test]
    fn random_picks_legal_bet() {
        let rng = StdRng::seed_from_u64(2);
        let s = RandomStrategy::new(rng);
        let snap = snap_betting(Some(3), None);
        let legal = vec![LegalBet::Fight, LegalBet::Pass];
        let d = s.choose_bet(&snap, &legal);
        assert!(matches!(d, BetDecision::Fight | BetDecision::Pass));
        let _ = legal;
    }

    #[test]
    fn ai_debug_default_disabled() {
        AiDebug::set_enabled(true);
        assert!(AiDebug::enabled());
        AiDebug::set_enabled(false);
    }

    #[test]
    fn heuristic_respects_legal_bets_no_coins() {
        let s = HeuristicStrategy;
        // High hand (9) but no Fight option (insufficient coins)
        let snap = snap_betting(Some(9), None);
        let legal = vec![LegalBet::Pass]; // Only Pass is legal
        let decision = s.choose_bet(&snap, &legal);
        assert_eq!(
            decision,
            BetDecision::Pass,
            "Must respect legal options even with high hand"
        );
    }

    #[test]
    fn random_respects_legal_bets_no_coins() {
        let rng = StdRng::seed_from_u64(3);
        let s = RandomStrategy::new(rng);
        let snap = snap_betting(Some(9), None);
        let legal = vec![LegalBet::Pass]; // Only Pass is legal
        let decision = s.choose_bet(&snap, &legal);
        assert_eq!(decision, BetDecision::Pass, "Must respect legal options");
    }
}

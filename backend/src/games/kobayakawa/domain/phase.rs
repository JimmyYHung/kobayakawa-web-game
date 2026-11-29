use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    #[default]
    Lobby,
    Setup,
    Action,
    Betting,
    Reveal,
    Resolution,
    RoundEnd,
    Finished,
}

impl Phase {
    pub fn is_playing(&self) -> bool {
        matches!(
            self,
            Phase::Setup
                | Phase::Action
                | Phase::Betting
                | Phase::Reveal
                | Phase::Resolution
                | Phase::RoundEnd
        )
    }

    pub fn can_act(&self) -> bool {
        matches!(self, Phase::Action)
    }

    pub fn can_bet(&self) -> bool {
        matches!(self, Phase::Betting)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_phase_properties() {
        assert!(Phase::Action.can_act());
        assert!(!Phase::Betting.can_act());
        assert!(Phase::Betting.can_bet());
        assert!(!Phase::Action.can_bet());
        assert!(Phase::Setup.is_playing());
        assert!(Phase::Finished.is_playing() == false);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FlowState {
    #[default]
    PlayerTurn,
    AiThinking,
    AiActing,
    GameOver,
}

impl FlowState {
    pub fn is_ai_active(&self) -> bool {
        matches!(self, FlowState::AiThinking | FlowState::AiActing)
    }
}

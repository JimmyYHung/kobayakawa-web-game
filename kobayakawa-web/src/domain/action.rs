use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Keep {
    Hand,
    Drawn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Action {
    // keep is None: first step, draw a card; keep is Some: second step, submit keep decision
    DrawAndDiscard { keep: Option<Keep> },
    ReplaceKobayakawa,
}

impl Action {
    pub fn is_draw_and_discard(&self) -> bool {
        matches!(self, Action::DrawAndDiscard { .. })
    }

    pub fn is_replace_kobayakawa(&self) -> bool {
        matches!(self, Action::ReplaceKobayakawa)
    }

    pub fn draw_first_step() -> Self {
        Action::DrawAndDiscard { keep: None }
    }

    pub fn draw_second_step(keep: Keep) -> Self {
        Action::DrawAndDiscard { keep: Some(keep) }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BetDecision {
    Fight,
    Pass,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_action_draw_steps() {
        let first = Action::draw_first_step();
        assert!(first.is_draw_and_discard());
        match first {
            Action::DrawAndDiscard { keep: None } => {}
            _ => panic!("Expected first step"),
        }

        let second = Action::draw_second_step(Keep::Hand);
        assert!(second.is_draw_and_discard());
        match second {
            Action::DrawAndDiscard {
                keep: Some(Keep::Hand),
            } => {}
            _ => panic!("Expected second step with Hand"),
        }

        let replace = Action::ReplaceKobayakawa;
        assert!(replace.is_replace_kobayakawa());
    }

    #[test]
    fn test_action_serialization() {
        let first = Action::draw_first_step();
        let json = serde_json::to_string(&first).unwrap();
        assert!(json.contains("draw_and_discard"));
        assert!(json.contains("null"));

        let second = Action::draw_second_step(Keep::Drawn);
        let json = serde_json::to_string(&second).unwrap();
        assert!(json.contains("drawn"));
    }
}

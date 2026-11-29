use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Card {
    value: u8,
}

#[derive(Debug, Error)]
pub enum CardError {
    #[error("Card value must be between 1 and 21, got {0}")]
    InvalidValue(u8),
}

impl Card {
    pub const MIN_VALUE: u8 = 1;
    pub const MAX_VALUE: u8 = 21;

    pub fn new(value: u8) -> Result<Self, CardError> {
        if !(Self::MIN_VALUE..=Self::MAX_VALUE).contains(&value) {
            return Err(CardError::InvalidValue(value));
        }
        Ok(Self { value })
    }

    pub fn value(&self) -> u8 {
        self.value
    }

    pub fn all_cards() -> Vec<Self> {
        (Self::MIN_VALUE..=Self::MAX_VALUE)
            .map(|v| Self { value: v })
            .collect()
    }
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl From<Card> for u8 {
    fn from(card: Card) -> Self {
        card.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_card_creation_valid() {
        for i in 1..=Card::MAX_VALUE {
            let card = Card::new(i).unwrap();
            assert_eq!(card.value(), i);
        }
    }

    #[test]
    fn test_card_creation_invalid() {
        assert!(Card::new(0).is_err());
        assert!(Card::new(22).is_err());
    }

    #[test]
    fn test_all_cards() {
        let cards = Card::all_cards();
        assert_eq!(cards.len(), Card::MAX_VALUE as usize);
        let values: Vec<u8> = cards.iter().map(|c| c.value()).collect();
        assert_eq!(values, (1..=Card::MAX_VALUE).collect::<Vec<_>>());
    }
}

//! Continuous-effect duration (CR 611.2).

use serde::{Deserialize, Serialize};

use crate::ir::Condition;

/// How long a continuous effect lasts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Duration {
    UntilEndOfTurn,
    UntilYourNextTurn,
    AsLongAs { condition: Condition },
}

impl Duration {
    /// Parse common UEOT / until-your-next-turn / aura-leaves phrases.
    pub fn parse_english(s: &str) -> Option<Self> {
        let t = s.trim().to_ascii_lowercase();
        match t.as_str() {
            "until end of turn" => Some(Self::UntilEndOfTurn),
            "until your next turn" | "until the end of your next turn" => {
                Some(Self::UntilYourNextTurn)
            }
            "until this aura leaves the battlefield" => Some(Self::AsLongAs {
                condition: Condition::RawCondition {
                    text: "this Aura leaves the battlefield".into(),
                },
            }),
            "until this enchantment leaves the battlefield" => Some(Self::AsLongAs {
                condition: Condition::RawCondition {
                    text: "this enchantment leaves the battlefield".into(),
                },
            }),
            _ => None,
        }
    }

    /// English duration fragment (no leading space).
    pub fn emit_english(&self) -> Option<String> {
        match self {
            Self::UntilEndOfTurn => Some("until end of turn".into()),
            Self::UntilYourNextTurn => Some("until your next turn".into()),
            Self::AsLongAs {
                condition: Condition::RawCondition { text },
            } if text.eq_ignore_ascii_case("this Aura leaves the battlefield")
                || text.eq_ignore_ascii_case("this aura leaves the battlefield") =>
            {
                Some("until this Aura leaves the battlefield".into())
            }
            Self::AsLongAs {
                condition: Condition::RawCondition { text },
            } if text.eq_ignore_ascii_case("this enchantment leaves the battlefield") =>
            {
                Some("until this enchantment leaves the battlefield".into())
            }
            Self::AsLongAs { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_emit_until_your_next_turn() {
        let d = Duration::parse_english("until your next turn").unwrap();
        assert_eq!(d, Duration::UntilYourNextTurn);
        assert_eq!(d.emit_english().as_deref(), Some("until your next turn"));
        assert!(Duration::parse_english("until the end of your next turn").is_some());
    }

    #[test]
    fn parse_emit_aura_leaves() {
        let d = Duration::parse_english("until this Aura leaves the battlefield").unwrap();
        assert!(matches!(d, Duration::AsLongAs { .. }));
        assert_eq!(
            d.emit_english().as_deref(),
            Some("until this Aura leaves the battlefield")
        );
    }
}

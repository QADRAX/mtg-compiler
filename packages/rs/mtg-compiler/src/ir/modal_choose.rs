//! Typed modal choice quantifiers and gates.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModalChoose {
    pub count: ChooseCount,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gate: Option<ChooseGate>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ChooseCount {
    One,
    Two,
    OneOrBoth,
    UpToThatMany,
    UpToX,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ChooseGate {
    IfTeamwork,
    NotChosenThisTurn,
    Unknown,
}

impl ModalChoose {
    pub fn one() -> Self {
        Self {
            count: ChooseCount::One,
            gate: None,
        }
    }

    pub fn one_or_both_if_teamwork() -> Self {
        Self {
            count: ChooseCount::OneOrBoth,
            gate: Some(ChooseGate::IfTeamwork),
        }
    }
}

#[cfg(test)]
#[path = "../../tests_unit/ir/modal_choose.rs"]
mod tests;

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

#[cfg(test)]
#[path = "../../tests_unit/ir/duration_x_def.rs"]
mod tests;

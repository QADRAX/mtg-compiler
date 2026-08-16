//! Emit intrinsic alternate-use lines.

use crate::ir::{UseLine, UseMechanism, Zone};

use super::costs::emit_cost_combo;
use super::EmitCtx;

pub(crate) fn emit_use_line(use_line: &UseLine, ctx: &EmitCtx<'_>) -> Option<String> {
    match use_line {
        UseLine::CastAlt {
            mechanism: UseMechanism::Flashback,
            cost,
            from: Zone::Graveyard,
            ..
        } => Some(format!("Flashback {}", emit_cost_combo(cost, ctx)?)),
        UseLine::ActivateInHand {
            mechanism: UseMechanism::BasicLandcycling,
            cost,
            from: Zone::Hand,
            ..
        } => Some(format!("Basic landcycling {}", emit_cost_combo(cost, ctx)?)),
        _ => None,
    }
}

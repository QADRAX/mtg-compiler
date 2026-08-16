//! Resolution classification for compiled abilities.

use crate::ir::{CostAtom, CostCombo, Effect, ResolutionKind};

/// Classifies an activated ability using the CR 605 mana-ability heuristic.
pub fn activated_resolution(
    costs: Option<&CostCombo>,
    effects: Option<&[Effect]>,
) -> ResolutionKind {
    match (costs, effects) {
        (Some(costs), Some(effects)) if is_mana_ability(costs, effects) => {
            ResolutionKind::ManaAbility
        }
        _ => ResolutionKind::UsesStack,
    }
}

/// True when costs are only mana/tap and every effect produces mana.
pub fn is_mana_ability(costs: &CostCombo, effects: &[Effect]) -> bool {
    !effects.is_empty()
        && effects
            .iter()
            .all(|effect| matches!(effect, Effect::AddMana { .. }))
        && cost_combo_is_mana_and_or_tap(costs)
}

pub(crate) fn cost_combo_is_mana_and_or_tap(costs: &CostCombo) -> bool {
    match costs {
        CostCombo::Atom {
            atom: CostAtom::Mana { .. } | CostAtom::Tap,
        } => true,
        CostCombo::All { parts } => parts.iter().all(cost_combo_is_mana_and_or_tap),
        CostCombo::Or { .. } | CostCombo::Atom { .. } => false,
    }
}

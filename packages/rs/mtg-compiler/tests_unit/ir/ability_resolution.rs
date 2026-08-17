use super::*;
use crate::ir::{CostAtom, CostCombo, Effect, ResolutionKind};

#[test]
fn activated_mana_ability_serializes_resolution() {
    let ability = Ability::ActivatedAbility {
        name: None,
        costs: Some(CostCombo::Atom {
            atom: CostAtom::Tap,
        }),
        effects: Some(vec![Effect::AddMana {
            mana: "{W}".into(),
            x: None,
            spend_only: None,
            cant_spend_to: None,
        }]),
        tags: None,
        limits: None,
        activation: None,
        activate_reduction: None,
        resolution: ResolutionKind::ManaAbility,
    };

    let value = serde_json::to_value(&ability).unwrap();
    assert_eq!(value["resolution"], "mana_ability");
}

#[test]
fn static_default_resolution_is_omitted() {
    let ability = Ability::StaticAbility {
        name: None,
        layer: None,
        condition: None,
        restrictions: vec![],
        effects: vec![],
        resolution: ResolutionKind::StaticContinuous,
    };

    let value = serde_json::to_value(&ability).unwrap();
    assert!(value.get("resolution").is_none());
}

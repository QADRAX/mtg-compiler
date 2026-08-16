use super::*;
use crate::ir::{Effect, TriggerPred};

#[test]
fn triggered_ability_name_round_trips_json() {
    let a = Ability::TriggeredAbility {
        name: Some("Avian Telepathy".into()),
        when: Some(TriggerPred::etb_this()),
        condition: None,
        restrictions: vec![],
        effects: vec![Effect::draw_cards(1)],
        modal: None,
        limits: None,
        resolution: crate::ir::ResolutionKind::UsesStack,
    };
    let v = serde_json::to_value(&a).unwrap();
    assert_eq!(v["name"], "Avian Telepathy");
    assert_eq!(v["kind"], "triggered_ability");
    let back: Ability = serde_json::from_value(v).unwrap();
    match back {
        Ability::TriggeredAbility { name, .. } => {
            assert_eq!(name.as_deref(), Some("Avian Telepathy"));
        }
        _ => panic!("expected triggered_ability"),
    }
}

#[test]
fn mode_named_serializes_name() {
    let m = Mode::named("Technopathy", vec![Effect::draw_cards(1)]);
    let v = serde_json::to_value(&m).unwrap();
    assert_eq!(v["name"], "Technopathy");
}

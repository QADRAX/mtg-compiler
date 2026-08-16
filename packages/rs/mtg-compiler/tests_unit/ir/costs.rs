use super::*;
use crate::ir::{Characteristics, ObjectFilter, ObjectKind, ObjectMatch};

#[test]
fn cost_combo_mana_and_tap_roundtrips() {
    let c = CostCombo::mana_and_tap("{2}");
    let v = serde_json::to_value(&c).unwrap();
    assert_eq!(v["kind"], "all");
    assert_eq!(v["parts"][0]["kind"], "atom");
    assert_eq!(v["parts"][0]["atom"]["kind"], "mana");
    assert_eq!(v["parts"][0]["atom"]["cost"], "{2}");
    assert_eq!(v["parts"][1]["atom"]["kind"], "tap");
    let back: CostCombo = serde_json::from_value(v).unwrap();
    assert_eq!(back, c);
}

#[test]
fn cost_combo_or_sacrifice_discard_roundtrips() {
    let art: ObjectFilter = ObjectMatch {
        characteristics: Characteristics {
            types: vec!["artifact".into()],
            ..Default::default()
        },
        ..Default::default()
    };
    let card: ObjectFilter = ObjectMatch {
        kind: ObjectKind::Card,
        ..Default::default()
    };
    let c = CostCombo::or(vec![
        CostCombo::atom(CostAtom::Sacrifice { filter: art }),
        CostCombo::atom(CostAtom::Discard { filter: card }),
    ]);
    let v = serde_json::to_value(&c).unwrap();
    assert_eq!(v["kind"], "or");
    let back: CostCombo = serde_json::from_value(v).unwrap();
    assert_eq!(back, c);
}

#[test]
fn cost_atom_unknown_has_no_text_field() {
    let v = serde_json::to_value(&CostAtom::Unknown).unwrap();
    assert_eq!(v["kind"], "unknown");
    assert!(v.get("text").is_none());
}

#[test]
fn action_combo_wraps_cost_combo() {
    let inner = CostCombo::tap();
    let a = ActionCombo(inner.clone());
    assert_eq!(a.0, inner);
}

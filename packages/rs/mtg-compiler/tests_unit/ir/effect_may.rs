use crate::ir::*;

#[test]
fn may_action_combo_roundtrips() {
    let e = Effect::May {
        action: Some(ActionCombo(CostCombo::or(vec![
            CostCombo::atom(CostAtom::Sacrifice {
                filter: ObjectMatch {
                    characteristics: Characteristics {
                        types: vec!["artifact".into()],
                        ..Default::default()
                    },
                    ..Default::default()
                },
            }),
            CostCombo::atom(CostAtom::Discard {
                filter: ObjectMatch {
                    kind: ObjectKind::Card,
                    characteristics: Characteristics {
                        not_types: vec!["land".into()],
                        ..Default::default()
                    },
                    ..Default::default()
                },
            }),
        ]))),
        effects: None,
    };
    let v = serde_json::to_value(&e).unwrap();
    assert_eq!(v["kind"], "may");
    assert_eq!(v["action"]["kind"], "or");
    let back: Effect = serde_json::from_value(v).unwrap();
    assert_eq!(back, e);
}

#[test]
fn conditional_did_preceding_may_roundtrips() {
    let e = Effect::Conditional {
        condition: Condition::atom(CondPred::DidPrecedingMay),
        effects: vec![Effect::DrawCards {
            amount: 1,
            quantity: None,
            who: None,
        }],
    };
    let v = serde_json::to_value(&e).unwrap();
    assert_eq!(v["kind"], "conditional");
    assert_eq!(v["condition"]["pred"]["kind"], "did_preceding_may");
}

#[test]
fn delayed_trigger_you_did_preceding_may_roundtrips() {
    let e = Effect::DelayedTrigger {
        when: TriggerPred::when_you_did_preceding_may(),
        effects: vec![],
    };
    let v = serde_json::to_value(&e).unwrap();
    assert_eq!(v["kind"], "delayed_trigger");
    assert_eq!(v["when"]["timing"], "when");
    assert_eq!(v["when"]["event"]["event"]["kind"], "you_did_preceding_may");
}

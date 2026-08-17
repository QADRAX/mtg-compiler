use crate::ir::*;

#[test]
fn spend_restriction_or_roundtrips() {
    let r = SpendRestriction::Or(vec![
        SpendRestriction::CastSpell {
            filter: ObjectFilter {
                kind: ObjectKind::Spell,
                characteristics: Characteristics {
                    subtypes: vec!["Hero".into()],
                    ..Default::default()
                },
                ..Default::default()
            },
        },
        SpendRestriction::ActivateAbility {
            source_filter: ObjectFilter {
                kind: ObjectKind::Source,
                characteristics: Characteristics {
                    subtypes: vec!["Hero".into()],
                    ..Default::default()
                },
                ..Default::default()
            },
            keyword: None,
        },
    ]);
    let effect = Effect::AddMana {
        mana: "any".into(),
        x: None,
        spend_only: Some(r.clone()),
        cant_spend_to: None,
    };
    let v = serde_json::to_value(&effect).unwrap();
    assert_eq!(v["kind"], "add_mana");
    assert_eq!(v["spendOnly"]["kind"], "or");
    let back: Effect = serde_json::from_value(v).unwrap();
    assert_eq!(back, effect);
}

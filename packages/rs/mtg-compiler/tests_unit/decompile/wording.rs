use super::*;
use crate::ir::{AsPermanent, ObjectState, Quantity};

fn alien_effects() -> Vec<Effect> {
    let bp = AsPermanent::token(
        ObjectState {
            name: "Alien".into(),
            supertypes: vec![],
            types: vec!["creature".into()],
            subtypes: vec!["Alien".into()],
            power: Some("1".into()),
            toughness: Some("1".into()),
            loyalty: None,
            defense: None,
            colors: Some(vec!["R".into()]),
            keywords: vec!["haste".into()],
        },
        vec![
            Ability::keyword("haste"),
            Ability::StaticAbility {
                layer: None,
                condition: None,
                restrictions: vec![Restriction::MustAttack],
                effects: vec![],
                oracle_paragraph: None,
            },
        ],
    );
    vec![
        Effect::CreateToken {
            text: None,
            quantity: Some(Quantity::Fixed { amount: 1 }),
            token_blueprint: Some(Box::new(bp)),
        },
        Effect::PutCounters {
            counter: "+1/+1".into(),
            on: ObjectRef::It,
            quantity: Quantity::ForEach {
                count: Count::Counters {
                    counter: "invasion".into(),
                    on: ObjectRef::This,
                },
            },
        },
        Effect::PutCounters {
            counter: "invasion".into(),
            on: ObjectRef::This,
            quantity: Quantity::Fixed { amount: 1 },
        },
    ]
}

#[test]
fn emits_alien_invasion_paragraph() {
    let types = vec!["enchantment".into()];
    let ctx = EmitCtx {
        source_types: &types,
    };
    let when = TriggerEvent::begin_combat_you();
    let text = emit_triggered(&when, &alien_effects(), &ctx).unwrap();
    assert_eq!(
        text,
        "At the beginning of combat on your turn, create a 1/1 red Alien creature token with haste and \"This token attacks each combat if able.\" Put a +1/+1 counter on it for each invasion counter on this enchantment, then put an invasion counter on this enchantment."
    );
}

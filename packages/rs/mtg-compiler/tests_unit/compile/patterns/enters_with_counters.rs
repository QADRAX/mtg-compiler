use super::*;
use crate::ir::{Effect, EventSubject, ObjectRef, Quantity, ReplacementEvent};
use crate::oracle::CardOracle;

fn captain_america() -> CardOracle {
    CardOracle {
        oracle_key: "Captain America, Super-Soldier".into(),
        name: "Captain America, Super-Soldier".into(),
        mana_cost: None,
        cmc: Some(3.0),
        type_line: Some("Legendary Creature — Human Soldier Hero".into()),
        oracle_text: None,
        colors: None,
        color_identity: vec![],
        keywords: vec![],
        power: None,
        toughness: None,
        loyalty: None,
        defense: None,
        layout: "normal".into(),
        faces: None,
    }
}

#[test]
fn enters_with_counters_uses_typed_replacement_event() {
    let card = captain_america();
    let ctx = PatternCtx { card: &card };
    let parsed = try_parse(
        "",
        "Captain America enters with a shield counter on him.",
        &ctx,
    )
    .expect("enters-with-counters peel should match");

    match &parsed.abilities[0] {
        Ability::ReplacementEffect {
            when,
            choices,
            effects,
            ..
        } => {
            assert!(matches!(
                when,
                ReplacementEvent::EntersBattlefield {
                    who: EventSubject::Ref {
                        object: ObjectRef::Source
                    }
                }
            ));
            assert!(choices.is_empty());
            assert_eq!(
                effects.as_slice(),
                &[Effect::PutCounters {
                    counter: "shield".into(),
                    on: ObjectRef::Source,
                    quantity: Quantity::Fixed { amount: 1 },
                }]
            );
        }
        other => panic!("expected replacement effect, got {other:?}"),
    }
}

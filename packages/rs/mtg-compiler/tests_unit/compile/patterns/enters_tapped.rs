use super::*;
use crate::ir::{Effect, EventSubject, ObjectRef, ReplacementEvent};
use crate::oracle::CardOracle;

fn land() -> CardOracle {
    CardOracle {
        oracle_key: "X".into(),
        name: "X".into(),
        mana_cost: None,
        cmc: Some(0.0),
        type_line: Some("Land".into()),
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
fn parses_this_land_enters_tapped() {
    let c = land();
    let ctx = PatternCtx { card: &c };
    assert!(try_parse("", "This land enters tapped.", &ctx).is_some());
}

#[test]
fn enters_tapped_uses_typed_replacement_event() {
    let c = land();
    let ctx = PatternCtx { card: &c };
    let parsed =
        try_parse("", "This land enters tapped.", &ctx).expect("enters-tapped peel should match");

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
            assert_eq!(effects.as_slice(), &[Effect::EntersTapped]);
        }
        other => panic!("expected replacement effect, got {other:?}"),
    }
}

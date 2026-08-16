use super::*;
use crate::ir::{ControllerRef, CounterMatch};
use crate::oracle::CardOracle;

fn ctx() -> CardOracle {
    CardOracle {
        oracle_key: "Test".into(),
        name: "Test".into(),
        mana_cost: None,
        cmc: Some(1.0),
        type_line: Some("Creature".into()),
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
fn parses_creatures_your_opponents_control_pt() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let text = "Designed Only for Killing — Creatures your opponents control get -1/-1.";
    let m = try_parse(text, text, &pctx).unwrap();
    match &m.abilities[0] {
        Ability::StaticAbility { name, effects, .. } => {
            assert_eq!(name.as_deref(), Some("Designed Only for Killing"));
            match &effects[0] {
                Effect::ModifyPt {
                    power: -1,
                    toughness: -1,
                    to: EffectTo::Filter { filter },
                } => {
                    assert_eq!(filter.context.controller, Some(ControllerRef::Opponents));
                    assert!(!filter.is_empty_match());
                }
                other => panic!("{other:?}"),
            }
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn parses_heroes_pump() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let text = "Heroes you control get +2/+2.";
    assert!(try_parse(text, text, &pctx).is_some());
}

#[test]
fn training_regimen_static_uses_has_counter_not_pseudo_keyword() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let text = "Creatures you control with +1/+1 counters on them have trample.";
    let m = try_parse(text, text, &pctx).expect("static");
    match &m.abilities[0] {
        Ability::StaticAbility { effects, .. } => match &effects[0] {
            Effect::GrantKeyword {
                keyword,
                to: EffectTo::Filter { filter },
            } => {
                assert_eq!(keyword, "trample");
                assert!(filter.characteristics.keywords.is_empty());
                assert_eq!(
                    filter.context.has_counter,
                    Some(CounterMatch {
                        counter: "+1/+1".into(),
                        at_least: 1,
                    })
                );
            }
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

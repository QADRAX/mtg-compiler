use super::*;
use crate::oracle::CardOracle;

fn ctx() -> CardOracle {
    CardOracle {
        oracle_key: "Plains".into(),
        name: "Plains".into(),
        mana_cost: None,
        cmc: Some(0.0),
        type_line: Some("Basic Land — Plains".into()),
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
fn parses_basic_mana() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let m = try_parse("{T}: Add {W}.", "{T}: Add {W}.", &pctx).unwrap();
    match &m.abilities[0] {
        Ability::ActivatedAbility {
            effects: Some(fx),
            timing,
            ..
        } => {
            assert!(timing.is_none());
            match &fx[0] {
                Effect::AddMana {
                    mana,
                    spend_only,
                    cant_spend_to,
                } => {
                    assert_eq!(mana, "{W}");
                    assert!(spend_only.is_none());
                    assert!(cant_spend_to.is_none());
                }
                _ => panic!("expected AddMana"),
            }
        }
        _ => panic!("expected ActivatedAbility"),
    }
}

#[test]
fn parses_paid_any_color() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let text = "{1}, {T}: Add one mana of any color.";
    assert!(try_parse(text, text, &pctx).is_some());
}

#[test]
fn parses_any_color_restricted() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let text = "{T}: Add one mana of any color. Spend this mana only to cast a Hero spell.";
    let m = try_parse(text, text, &pctx).unwrap();
    assert_eq!(m.abilities.len(), 1);
    match &m.abilities[0] {
        Ability::ActivatedAbility {
            effects: Some(fx), ..
        } => match &fx[0] {
            Effect::AddMana {
                mana,
                spend_only,
                cant_spend_to,
            } => {
                assert_eq!(mana, "any");
                assert_eq!(spend_only.as_deref(), Some("cast a Hero spell"));
                assert!(cant_spend_to.is_none());
            }
            _ => panic!("expected AddMana"),
        },
        _ => panic!("expected ActivatedAbility"),
    }
}

#[test]
fn parses_or_mana_with_activate_only() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let text = "{T}: Add {B} or {R}. Activate only if this land entered this turn or if you control a basic land.";
    let m = try_parse(text, text, &pctx).unwrap();
    match &m.abilities[0] {
        Ability::ActivatedAbility {
            effects: Some(fx),
            timing,
            ..
        } => {
            assert_eq!(
                timing.as_deref(),
                Some(
                    "Activate only if this land entered this turn or if you control a basic land"
                )
            );
            match &fx[0] {
                Effect::AddMana { mana, .. } => assert_eq!(mana, "{B} or {R}"),
                _ => panic!("expected AddMana"),
            }
        }
        _ => panic!("expected ActivatedAbility"),
    }
}

#[test]
fn parses_cant_spend_to() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let text = "{T}: Add {U}. This mana can't be spent to cast a nonartifact spell.";
    let m = try_parse(text, text, &pctx).unwrap();
    match &m.abilities[0] {
        Ability::ActivatedAbility {
            effects: Some(fx), ..
        } => match &fx[0] {
            Effect::AddMana {
                mana,
                spend_only,
                cant_spend_to,
            } => {
                assert_eq!(mana, "{U}");
                assert!(spend_only.is_none());
                assert_eq!(
                    cant_spend_to.as_deref(),
                    Some("cast a nonartifact spell")
                );
            }
            _ => panic!("expected AddMana"),
        },
        _ => panic!("expected ActivatedAbility"),
    }
}

#[test]
fn rejects_non_mana() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    assert!(try_parse("Flying", "Flying", &pctx).is_none());
}

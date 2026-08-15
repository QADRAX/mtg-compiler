use super::*;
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
fn parses_enrage() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let text =
        "Enrage — Whenever Red Hulk is dealt damage, put two +1/+1 counters on him.";
    let m = try_parse(text, text, &pctx).unwrap();
    match &m.abilities[0] {
        Ability::TriggeredAbility {
            name,
            when: Some(w),
            ..
        } => {
            assert_eq!(name.as_deref(), Some("Enrage"));
            assert!(w
                .text
                .as_deref()
                .is_some_and(|t| t.to_ascii_lowercase().contains("dealt")));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn triggered_generic_sets_name() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let text = "Avian Telepathy — When Falcon enters, draw a card.";
    let m = try_parse(text, text, &pctx).unwrap();
    match &m.abilities[0] {
        Ability::TriggeredAbility { name, .. } => {
            assert_eq!(name.as_deref(), Some("Avian Telepathy"));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn once_per_turn_limit() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let text = "Whenever you put a +1/+1 counter on a creature, create a 1/1 green Insect creature token. This ability triggers only once each turn.";
    let m = try_parse(text, text, &pctx).unwrap();
    match &m.abilities[0] {
        Ability::TriggeredAbility {
            restrictions, effects, ..
        } => {
            assert!(restrictions.contains(&crate::ir::Restriction::OncePerTurn));
            assert_eq!(effects.len(), 1);
            assert!(matches!(
                &effects[0],
                Effect::CreateToken {
                    token_blueprint: Some(_),
                    ..
                }
            ));
        }
        other => panic!("{other:?}"),
    }
}

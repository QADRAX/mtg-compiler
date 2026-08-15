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
    let card = CardOracle {
        oracle_key: "Red Hulk".into(),
        name: "Red Hulk".into(),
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
    };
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
            assert_eq!(w.event, "dealt_damage_named");
            assert_eq!(w.text.as_deref(), Some("Red Hulk"));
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
            when: Some(w),
            restrictions,
            effects,
            ..
        } => {
            assert_eq!(w.event, "put_counter");
            assert_eq!(w.counter.as_deref(), Some("+1/+1"));
            assert!(w.filter.as_ref().is_some_and(|f| f.characteristics.types == ["creature"]));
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

#[test]
fn parametric_other_villain_etb() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let m = try_parse(
        "Whenever another Villain you control enters, draw a card.",
        "Whenever another Villain you control enters, draw a card.",
        &pctx,
    )
    .unwrap();
    match &m.abilities[0] {
        Ability::TriggeredAbility {
            when: Some(w), ..
        } => {
            assert_eq!(w.event, "etb");
            let f = w.filter.as_ref().unwrap();
            assert!(f.context.another);
            assert_eq!(f.characteristics.subtypes, ["Villain"]);
            assert_eq!(f.context.controller, Some(crate::ir::ControllerRef::You));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn parametric_merfolk_attack_player() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let m = try_parse(
        "Whenever one or more Merfolk you control attack a player, draw a card.",
        "Whenever one or more Merfolk you control attack a player, draw a card.",
        &pctx,
    )
    .unwrap();
    match &m.abilities[0] {
        Ability::TriggeredAbility {
            when: Some(w), ..
        } => {
            assert_eq!(w.event, "attacks");
            assert_eq!(w.player.as_deref(), Some("any"));
            let f = w.filter.as_ref().unwrap();
            assert_eq!(
                f.selection.quantity,
                Some(crate::ir::QuantitySpec::OneOrMore)
            );
            assert_eq!(f.characteristics.subtypes, ["Merfolk"]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn classifies_this_creature_enters_as_etb() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let text = "When this creature enters, draw a card.";
    let m = try_parse(text, text, &pctx).unwrap();
    match &m.abilities[0] {
        Ability::TriggeredAbility {
            when: Some(w), ..
        } => {
            assert_eq!(w.event, "etb");
            assert!(w.text.is_none());
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn classifies_dies_and_attacks_alone() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let dies = try_parse(
        "When this creature dies, create a 2/1 black Villain creature token with menace.",
        "When this creature dies, create a 2/1 black Villain creature token with menace.",
        &pctx,
    )
    .unwrap();
    match &dies.abilities[0] {
        Ability::TriggeredAbility {
            when: Some(w), ..
        } => assert_eq!(w.event, "dies"),
        other => panic!("{other:?}"),
    }
    let alone = try_parse(
        "Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.",
        "Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.",
        &pctx,
    )
    .unwrap();
    match &alone.abilities[0] {
        Ability::TriggeredAbility {
            when: Some(w), ..
        } => assert_eq!(w.event, "attacks_alone"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn classifies_short_name_etb() {
    let card = CardOracle {
        oracle_key: "Bullseye, Death Dealer".into(),
        name: "Bullseye, Death Dealer".into(),
        mana_cost: None,
        cmc: Some(3.0),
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
    };
    let pctx = PatternCtx { card: &card };
    let m = try_parse(
        "When Bullseye enters, draw a card.",
        "When Bullseye enters, draw a card.",
        &pctx,
    )
    .unwrap();
    match &m.abilities[0] {
        Ability::TriggeredAbility {
            when: Some(w), ..
        } => {
            assert_eq!(w.event, "etb_named");
            assert_eq!(w.text.as_deref(), Some("Bullseye"));
        }
        other => panic!("{other:?}"),
    }
}


use super::*;
use crate::ir::{CostAtom, CostCombo, ObjectRef, ResolutionKind};
use crate::oracle::CardOracle;

fn ctx() -> CardOracle {
    CardOracle {
        oracle_key: "Test".into(),
        name: "Test".into(),
        mana_cost: None,
        cmc: Some(0.0),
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
fn parses_draw_with_extra_cost() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let text = "{2}{B}, Sacrifice an artifact or creature: Draw a card.";
    let m = try_parse(text, text, &pctx).unwrap();
    match &m.abilities[0] {
        Ability::ActivatedAbility {
            costs: Some(c),
            effects: Some(fx),
            ..
        } => {
            match c {
                CostCombo::All { parts } => {
                    assert!(matches!(
                        &parts[0],
                        CostCombo::Atom {
                            atom: CostAtom::Mana { cost }
                        } if cost == "{2}{B}"
                    ));
                    match &parts[1] {
                        CostCombo::Atom {
                            atom: CostAtom::Sacrifice { filter },
                        } => {
                            assert_eq!(
                                filter.characteristics.types,
                                ["artifact".to_string(), "creature".into()]
                            );
                        }
                        other => panic!("expected sacrifice NP, got {other:?}"),
                    }
                }
                other => panic!("expected All combo, got {other:?}"),
            }
            assert!(matches!(fx[0], Effect::DrawCards { amount: 1, .. }));
        }
        _ => panic!("expected activated"),
    }
}

#[test]
fn activated_draw_uses_the_stack() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let text = "{2}: Draw a card.";
    let parsed = try_parse(text, text, &pctx).unwrap();

    match &parsed.abilities[0] {
        Ability::ActivatedAbility { resolution, .. } => {
            assert_eq!(*resolution, ResolutionKind::UsesStack);
            let value = serde_json::to_value(&parsed.abilities[0]).unwrap();
            assert!(value.get("resolution").is_none());
        }
        other => panic!("expected activated ability, got {other:?}"),
    }
}

#[test]
fn rejects_trigger() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    assert!(try_parse(
        "When this creature enters, draw a card.",
        "When this creature enters, draw a card.",
        &pctx
    )
    .is_none());
}

#[test]
fn modok_mental_organism_activated() {
    let card = CardOracle {
        oracle_key: "M.O.D.O.K.".into(),
        name: "M.O.D.O.K.".into(),
        mana_cost: Some("{3}{B}{B}".into()),
        cmc: Some(5.0),
        type_line: Some("Legendary Artifact Creature".into()),
        oracle_text: None,
        colors: Some(vec!["B".into()]),
        color_identity: vec!["B".into()],
        keywords: vec![
            "Mental Organism".into(),
            "Flying".into(),
            "Lifelink".into(),
            "Connive".into(),
        ],
        power: Some("2".into()),
        toughness: Some("2".into()),
        loyalty: None,
        defense: None,
        layout: "normal".into(),
        faces: None,
    };
    let pctx = PatternCtx { card: &card };
    let text = format!(
        "Mental Organism {} Pay 3 life: M.O.D.O.K. connives. Activate only during your turn.",
        '\u{2014}'
    );
    let m = try_parse(&text, &text, &pctx);
    assert!(m.is_some(), "try_parse returned None");
    match &m.unwrap().abilities[0] {
        Ability::ActivatedAbility {
            costs: Some(c),
            effects: Some(fx),
            activation: Some(_),
            name: Some(n),
            ..
        } => {
            assert_eq!(n, "Mental Organism");
            assert!(matches!(
                c,
                CostCombo::Atom {
                    atom: CostAtom::PayLife { amount: 3 }
                }
            ));
            assert!(matches!(
                &fx[0],
                Effect::KeywordAction {
                    id,
                    subject: Some(crate::ir::ObjectRef::Source),
                    optional: false,
                    ..
                } if id == "connive"
            ));
        }
        other => panic!("got {other:?}"),
    }
}

#[test]
fn activated_named_damage_dealer_becomes_source() {
    let mut card = ctx();
    card.name = "Bullseye, Death-Dealer".into();
    let pctx = PatternCtx { card: &card };
    let text = "{3}{B}: Bullseye deals 2 damage to any target.";
    let parsed = try_parse(text, text, &pctx).expect("activated ability should parse");

    let Ability::ActivatedAbility {
        effects: Some(effects),
        ..
    } = &parsed.abilities[0]
    else {
        panic!("expected activated ability");
    };
    let Effect::Damage {
        dealer: Some(dealer),
        ..
    } = &effects[0]
    else {
        panic!("expected damage effect");
    };
    assert_eq!(dealer, &ObjectRef::Source);
}

#[test]
fn activated_named_counter_recipient_stays_filter() {
    let mut card = ctx();
    card.name = "Tigra, Feline Fury".into();
    let pctx = PatternCtx { card: &card };
    let text = "{T}: Put a +1/+1 counter on Tigra.";
    let parsed = try_parse(text, text, &pctx).expect("activated ability should parse");

    let Ability::ActivatedAbility {
        effects: Some(effects),
        ..
    } = &parsed.abilities[0]
    else {
        panic!("expected activated ability");
    };
    let Effect::PutCounters { on, .. } = &effects[0] else {
        panic!("expected put counters effect");
    };
    assert!(
        matches!(on, ObjectRef::Filter { filter } if filter.is_empty_match()),
        "activated counter recipient should remain an empty filter, got {on:?}"
    );
}

#[test]
fn modal_mode_damage_empty_dealer_becomes_source() {
    let mut card = ctx();
    card.name = "Hawkeye, Master Marksman".into();
    let pctx = PatternCtx { card: &card };
    let text = "Choose one —\n• Explosive — Hawkeye deals 2 damage to target player.";
    let parsed = crate::compile::patterns::modal_teamwork::try_parse_modal(text, text, &pctx)
        .expect("modal ability should parse");

    let Ability::SpellAbility {
        modal: Some(modal),
        ..
    } = &parsed.abilities[0]
    else {
        panic!("expected modal spell ability");
    };
    let Effect::Damage {
        dealer: Some(dealer),
        ..
    } = &modal.modes[0].effects[0]
    else {
        panic!("expected damage effect");
    };
    assert_eq!(dealer, &ObjectRef::Source);
}

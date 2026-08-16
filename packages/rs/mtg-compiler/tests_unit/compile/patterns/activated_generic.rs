use super::*;
use crate::ir::{ControllerRef, CostAtom, CostCombo, Effect, ObjectRef, Quantity, ResolutionKind};
use crate::oracle::CardOracle;
use std::fs;
use std::path::PathBuf;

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
        modal: Some(modal), ..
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

#[test]
fn activated_put_plus_one_on_each_other_hero() {
    let mut card = ctx();
    card.name = "Agent Phil Coulson".into();
    let pctx = PatternCtx { card: &card };
    let text = "{T}: Put a +1/+1 counter on each other Hero you control.";
    let parsed = try_parse(text, text, &pctx).expect("activated ability should parse");
    match &parsed.abilities[0] {
        Ability::ActivatedAbility {
            costs: Some(c),
            effects: Some(fx),
            ..
        } => {
            assert!(matches!(
                c,
                CostCombo::Atom {
                    atom: CostAtom::Tap
                }
            ));
            assert_eq!(fx.len(), 1, "{fx:?}");
            match &fx[0] {
                Effect::PutCounters {
                    counter,
                    on: ObjectRef::Filter { filter },
                    quantity: Quantity::Fixed { amount: 1 },
                } => {
                    assert_eq!(counter, "+1/+1");
                    assert_eq!(filter.characteristics.subtypes, ["Hero"]);
                    assert!(filter.context.another);
                    assert_eq!(filter.context.controller, Some(ControllerRef::You));
                    assert!(!filter.is_empty_match());
                }
                other => panic!("expected put counters on each other Hero, got {other:?}"),
            }
        }
        other => panic!("expected activated ability, got {other:?}"),
    }
}

#[test]
fn activated_target_villain_connives() {
    let mut card = ctx();
    card.name = "Villainous Hideout".into();
    card.type_line = Some("Land".into());
    let pctx = PatternCtx { card: &card };
    let text = "{3}, {T}: Target Villain you control connives. Activate only as a sorcery.";
    let parsed = try_parse(text, text, &pctx).expect("activated ability should parse");
    match &parsed.abilities[0] {
        Ability::ActivatedAbility {
            effects: Some(fx),
            activation: Some(_),
            ..
        } => {
            assert!(!fx.iter().any(|e| matches!(e, Effect::Unknown)));
            match &fx[0] {
                Effect::KeywordAction {
                    id,
                    subject: Some(ObjectRef::Target { filter }),
                    optional: false,
                    ..
                } if id == "connive" => {
                    assert_eq!(filter.characteristics.subtypes, ["Villain"]);
                    assert_eq!(filter.context.controller, Some(ControllerRef::You));
                    assert!(filter.selection.targeted);
                    assert!(!filter.is_empty_match());
                }
                other => panic!("expected target Villain connives, got {other:?}"),
            }
        }
        other => panic!("expected activated ability, got {other:?}"),
    }
}

#[test]
fn activated_attacking_alone_pump_and_gain_life() {
    let mut card = ctx();
    card.name = "Crowd of True Believers".into();
    let pctx = PatternCtx { card: &card };
    let text = "{T}: Target creature you control that's attacking alone gets +1/+0 until end of turn. You gain 1 life.";
    let parsed = try_parse(text, text, &pctx).expect("activated ability should parse");
    match &parsed.abilities[0] {
        Ability::ActivatedAbility {
            effects: Some(fx), ..
        } => {
            assert!(!fx.iter().any(|e| matches!(e, Effect::Unknown)), "{fx:?}");
            assert_eq!(fx.len(), 2, "{fx:?}");
            match &fx[0] {
                Effect::Pump {
                    power: crate::ir::PumpAxis::Fixed { n: 1 },
                    toughness: crate::ir::PumpAxis::Fixed { n: 0 },
                    on: ObjectRef::Target { filter },
                    duration: Some(_),
                    ..
                } => {
                    assert_eq!(filter.characteristics.types, ["creature"]);
                    assert_eq!(filter.context.controller, Some(ControllerRef::You));
                    assert_eq!(filter.context.status, ["attacking alone"]);
                    assert!(filter.selection.targeted);
                }
                other => panic!("expected attacking-alone pump, got {other:?}"),
            }
            assert!(matches!(fx[1], Effect::GainLife { amount: 1 }));
        }
        other => panic!("expected activated ability, got {other:?}"),
    }
}

#[test]
fn activated_mill_put_hero_or_enchantment_into_hand() {
    let mut card = ctx();
    card.name = "Rick Jones, Destined Sidekick".into();
    let pctx = PatternCtx { card: &card };
    let text = "{3}, {T}: Mill four cards. You may put a Hero or enchantment card from among those cards into your hand.";
    let parsed = try_parse(text, text, &pctx).expect("activated ability should parse");
    match &parsed.abilities[0] {
        Ability::ActivatedAbility {
            effects: Some(fx), ..
        } => {
            assert!(!fx.iter().any(|e| matches!(e, Effect::Unknown)), "{fx:?}");
            assert_eq!(fx.len(), 2, "{fx:?}");
            assert!(matches!(fx[0], Effect::Mill { amount: 4 }));
            match &fx[1] {
                Effect::PutFromAmong {
                    filter,
                    zone: crate::ir::Zone::Hand,
                    optional: true,
                    ..
                } => {
                    assert_eq!(filter.kind, crate::ir::ObjectKind::Card);
                    let types = &filter.characteristics.types;
                    let subs = &filter.characteristics.subtypes;
                    let any = filter.any_of.as_ref();
                    let has_hero = subs.iter().any(|s| s == "Hero")
                        || any.is_some_and(|arms| {
                            arms.iter()
                                .any(|a| a.characteristics.subtypes.iter().any(|s| s == "Hero"))
                        });
                    let has_enchantment = types.iter().any(|t| t == "enchantment")
                        || any.is_some_and(|arms| {
                            arms.iter()
                                .any(|a| a.characteristics.types.iter().any(|t| t == "enchantment"))
                        });
                    assert!(has_hero, "expected Hero in {filter:?}");
                    assert!(has_enchantment, "expected enchantment in {filter:?}");
                }
                other => panic!("expected put-from-among to hand, got {other:?}"),
            }
        }
        other => panic!("expected activated ability, got {other:?}"),
    }
}

fn load_msh(slug: &str) -> CardOracle {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/cards/sets/msh")
        .join(slug)
        .join("oracle.json");
    serde_json::from_str(
        &fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display())),
    )
    .unwrap()
}

fn assert_closes(slug: &str) {
    let card = load_msh(slug);
    let report = crate::honest::closed_ok(&card).unwrap();
    assert!(
        report.ok,
        "{slug} reasons={:?} diags={:?}",
        report.reasons, report.diagnostics
    );
}

#[test]
fn agent_phil_coulson_activated_closes() {
    assert_closes("agent-phil-coulson");
}

#[test]
fn villainous_hideout_connive_closes() {
    assert_closes("villainous-hideout");
}

#[test]
fn crowd_of_true_believers_activated_closes() {
    assert_closes("crowd-of-true-believers");
}

#[test]
fn rick_jones_mill_activated_closes() {
    let mut card = ctx();
    card.oracle_key = "Rick Jones, Destined Sidekick".into();
    card.name = "Rick Jones, Destined Sidekick".into();
    card.mana_cost = Some("{G}".into());
    card.cmc = Some(1.0);
    card.type_line = Some("Legendary Creature — Human Advisor".into());
    card.oracle_text = Some(
        "{3}, {T}: Mill four cards. You may put a Hero or enchantment card from among those cards into your hand. (To mill four cards, put the top four cards of your library into your graveyard.)".into(),
    );
    card.colors = Some(vec!["G".into()]);
    card.color_identity = vec!["G".into()];
    card.keywords = vec!["Mill".into()];
    card.power = Some("0".into());
    card.toughness = Some("3".into());
    let report = crate::honest::closed_ok(&card).unwrap();
    assert!(
        report.ok,
        "reasons={:?} diags={:?}",
        report.reasons, report.diagnostics
    );
}

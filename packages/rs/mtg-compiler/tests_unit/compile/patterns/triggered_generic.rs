use super::*;
use crate::ir::{
    Event, EventExpr, EventSubject, GrammaticalGender, PlayerSubject, QuantitySpec, TriggerPred,
};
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

fn atom_event(w: &TriggerPred) -> &Event {
    match &w.event {
        EventExpr::Atom { event } => event,
        other => panic!("expected atom, got {other:?}"),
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
    let text = "Enrage — Whenever Red Hulk is dealt damage, put two +1/+1 counters on him.";
    let m = try_parse(text, text, &pctx).unwrap();
    match &m.abilities[0] {
        Ability::TriggeredAbility {
            name,
            when: Some(w),
            ..
        } => {
            assert_eq!(name.as_deref(), Some("Enrage"));
            assert!(matches!(
                atom_event(w),
                Event::IsDealtDamage {
                    who: EventSubject::Ref {
                        object: ObjectRef::Source
                    }
                }
            ));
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
            match atom_event(w) {
                Event::PutCounter {
                    counter,
                    on: EventSubject::Filter { filter },
                    who: Some(PlayerSubject::You),
                    ordinal: None,
                } => {
                    assert_eq!(counter, "+1/+1");
                    assert_eq!(filter.characteristics.types, ["creature"]);
                }
                other => panic!("{other:?}"),
            }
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
        Ability::TriggeredAbility { when: Some(w), .. } => match atom_event(w) {
            Event::Enters {
                who: EventSubject::Filter { filter },
            } => {
                assert!(filter.context.another);
                assert_eq!(filter.characteristics.subtypes, ["Villain"]);
                assert_eq!(
                    filter.context.controller,
                    Some(crate::ir::ControllerRef::You)
                );
            }
            other => panic!("{other:?}"),
        },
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
        Ability::TriggeredAbility { when: Some(w), .. } => match atom_event(w) {
            Event::Attacks {
                who: EventSubject::Filter { filter },
                alone: false,
                defending:
                    Some(EventSubject::Player {
                        player: PlayerSubject::AnyPlayer,
                    }),
            } => {
                assert_eq!(filter.selection.quantity, Some(QuantitySpec::OneOrMore));
                assert_eq!(filter.characteristics.subtypes, ["Merfolk"]);
            }
            other => panic!("{other:?}"),
        },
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
        Ability::TriggeredAbility { when: Some(w), .. } => {
            assert!(
                matches!(
                    atom_event(w),
                    Event::Enters {
                        who: EventSubject::Ref {
                            object: ObjectRef::Source
                        }
                    }
                ),
                "this-creature ETB subject should be Source, got {w:?}"
            );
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
        Ability::TriggeredAbility { when: Some(w), .. } => assert!(matches!(
            atom_event(w),
            Event::Dies {
                who: EventSubject::Ref {
                    object: ObjectRef::Source
                }
            }
        )),
        other => panic!("{other:?}"),
    }
    let alone = try_parse(
        "Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.",
        "Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.",
        &pctx,
    )
    .unwrap();
    match &alone.abilities[0] {
        Ability::TriggeredAbility { when: Some(w), .. } => match atom_event(w) {
            Event::Attacks {
                who: EventSubject::Filter { filter },
                alone: true,
                defending: None,
            } => {
                assert_eq!(filter.characteristics.types, ["creature"]);
                assert_eq!(
                    filter.context.controller,
                    Some(crate::ir::ControllerRef::You)
                );
            }
            other => panic!("{other:?}"),
        },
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
        Ability::TriggeredAbility { when: Some(w), .. } => {
            assert!(
                matches!(
                    atom_event(w),
                    Event::Enters {
                        who: EventSubject::Ref {
                            object: ObjectRef::Source
                        }
                    }
                ),
                "Bullseye named ETB should be Source, got {w:?}"
            );
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn classifies_player_draws_their_second_card() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let text = "Whenever a player draws their second card each turn, you draw a card.";
    let m = try_parse(text, text, &pctx).unwrap();
    match &m.abilities[0] {
        Ability::TriggeredAbility { when: Some(w), .. } => {
            assert!(!w.event.has_unknown(), "{w:?}");
            assert!(matches!(
                atom_event(w),
                Event::Draws {
                    who: PlayerSubject::AnyPlayer,
                    ordinal: Some(2)
                }
            ));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn classifies_creature_you_control_is_dealt_damage() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let text = "Whenever a creature you control is dealt damage, you may have The Sensational She-Hulk deal that much damage to any target. Do this only once each turn.";
    let m = try_parse(text, text, &pctx).unwrap();
    match &m.abilities[0] {
        Ability::TriggeredAbility { when: Some(w), .. } => {
            assert!(!w.event.has_unknown(), "{w:?}");
            match atom_event(w) {
                Event::IsDealtDamage {
                    who: EventSubject::Filter { filter },
                } => {
                    assert_eq!(filter.characteristics.types, ["creature"]);
                    assert_eq!(
                        filter.context.controller,
                        Some(crate::ir::ControllerRef::You)
                    );
                }
                other => panic!("{other:?}"),
            }
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn always_frames_unrecognized_whenever() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let text = "Whenever the galactic council convenes, draw a card.";
    let m = try_parse(text, text, &pctx).expect("should frame");
    match &m.abilities[0] {
        Ability::TriggeredAbility {
            when: Some(w),
            effects,
            ..
        } => {
            assert_eq!(w.timing, crate::ir::TriggerTiming::Whenever);
            assert!(matches!(w.event, EventExpr::Unknown));
            assert!(!effects.is_empty());
        }
        other => panic!("expected TriggeredAbility, got {other:?}"),
    }
}

#[test]
fn always_frames_unrecognized_when() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let text = "When the galactic council convenes, exile it.";
    let m = try_parse(text, text, &pctx).expect("should frame");
    match &m.abilities[0] {
        Ability::TriggeredAbility { when: Some(w), .. } => {
            assert_eq!(w.timing, crate::ir::TriggerTiming::When);
            assert!(matches!(w.event, EventExpr::Unknown));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn always_frames_unrecognized_at_beginning() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let text = "At the beginning of the galactic phase, draw a card.";
    let m = try_parse(text, text, &pctx).expect("should frame");
    match &m.abilities[0] {
        Ability::TriggeredAbility { when: Some(w), .. } => {
            assert_eq!(w.timing, crate::ir::TriggerTiming::At);
            assert!(matches!(w.event, EventExpr::Unknown));
        }
        other => panic!("{other:?}"),
    }
}

fn assert_round_trip(card: &CardOracle, text: &str) {
    let pctx = PatternCtx { card };
    let m = try_parse(text, text, &pctx).expect("trigger should parse");
    let parts =
        crate::compile::spine::parse_type_line(card.type_line.as_deref().unwrap_or("Creature"));
    let emit_ctx = crate::decompile::EmitCtx {
        source_types: &parts.types,
        source_supertypes: &parts.supertypes,
        source_subtypes: &parts.subtypes,
        source_name: Some(&card.name),
        grammatical_gender: None,
    };
    let ability = &m.abilities[0];
    assert!(
        crate::decompile::can_emit_ability(ability, &emit_ctx),
        "{ability:?}"
    );
    assert_eq!(
        crate::decompile::emit_ability(ability, &emit_ctx).as_deref(),
        Some(text)
    );
}

fn assert_full_round_trip(card: &CardOracle, text: &str) {
    let mut card = card.clone();
    card.oracle_text = Some(text.into());
    assert!(
        crate::round_trip_ok(&card).expect("full card should compile and decompile"),
        "full-card round trip failed for {text}"
    );
}

#[test]
fn trigger_draw_a_card_round_trips() {
    let card = ctx();
    assert_round_trip(
        &card,
        "Whenever one or more Merfolk you control attack a player, draw a card.",
    );
}

#[test]
fn trigger_put_counter_on_source_name_round_trips() {
    let mut card = ctx();
    card.name = "Tigra, Feline Fury".into();
    card.type_line = Some("Legendary Creature — Cat Human Hero".into());
    let text = "Whenever you gain life, put a +1/+1 counter on Tigra.";
    assert_round_trip(&card, text);

    let pctx = PatternCtx { card: &card };
    let parsed = try_parse(text, text, &pctx).expect("trigger should parse");
    let Ability::TriggeredAbility { effects, .. } = &parsed.abilities[0] else {
        panic!("expected triggered ability");
    };
    let Effect::PutCounters { on, .. } = &effects[0] else {
        panic!("expected put counters effect");
    };
    assert!(
        matches!(on, ObjectRef::Source),
        "on Tigra should remap to ObjectRef::Source, got {on:?}"
    );

    let json = serde_json::to_value(on).expect("source reference should serialize");
    assert_eq!(json["kind"], "source");
    let decoded: ObjectRef =
        serde_json::from_value(json).expect("source reference should deserialize");
    assert_eq!(&decoded, on);
}

#[test]
fn trigger_yellowjacket_pump_and_gains_round_trips() {
    let mut card = ctx();
    card.name = "Yellowjacket, Heartless Marauder".into();
    card.type_line = Some("Legendary Creature — Human Rogue Villain".into());
    let text = "Whenever another Villain you control enters, Yellowjacket gets +1/+0 and gains lifelink until end of turn.";
    assert_round_trip(&card, text);

    let pctx = PatternCtx { card: &card };
    let parsed = try_parse(text, text, &pctx).expect("trigger should parse");
    let Ability::TriggeredAbility { effects, .. } = &parsed.abilities[0] else {
        panic!("expected triggered ability");
    };
    let Effect::Pump { on, .. } = &effects[0] else {
        panic!("expected pump, got {:?}", effects[0]);
    };
    assert!(
        matches!(on, ObjectRef::Source),
        "named pump subject should be ObjectRef::Source, got {on:?}"
    );
    let Effect::GrantKeyword { to, .. } = &effects[1] else {
        panic!("expected grant keyword, got {:?}", effects[1]);
    };
    assert!(
        matches!(
            to,
            EffectTo::Ref {
                what: ObjectRef::Source
            }
        ),
        "named grant subject should be ObjectRef::Source, got {to:?}"
    );
}

#[test]
fn trigger_mjolnir_enters_damage_up_to_one_creature_round_trips() {
    let mut card = ctx();
    card.name = "Mjölnir, Hammer of Thor".into();
    card.type_line = Some("Legendary Artifact — Equipment".into());
    assert_round_trip(
        &card,
        "When Mjölnir enters, it deals 4 damage to up to one target creature.",
    );
}

#[test]
fn trigger_human_torch_damage_to_target_opponent_round_trips() {
    let mut card = ctx();
    card.name = "Human Torch, Johnny Storm".into();
    card.type_line = Some("Legendary Creature".into());
    let text = "Whenever you draw a card, Human Torch deals 1 damage to target opponent.";
    assert_round_trip(&card, text);

    let pctx = PatternCtx { card: &card };
    let parsed = try_parse(text, text, &pctx).expect("trigger should parse");
    let Ability::TriggeredAbility { effects, .. } = &parsed.abilities[0] else {
        panic!("expected triggered ability");
    };
    let Effect::Damage {
        dealer: Some(dealer),
        ..
    } = &effects[0]
    else {
        panic!("expected damage, got {:?}", effects[0]);
    };
    assert!(
        matches!(dealer, ObjectRef::Source),
        "named damage dealer should be ObjectRef::Source, got {dealer:?}"
    );
}

#[test]
fn trigger_bullseye_named_damage_dealer_round_trips() {
    let mut card = ctx();
    card.name = "Bullseye, Death Dealer".into();
    card.type_line = Some("Legendary Creature — Human Assassin Villain".into());
    let text = "When Bullseye enters, you may sacrifice an artifact or discard a nonland card. When you do, Bullseye deals 2 damage to any target.";
    assert_round_trip(&card, text);
    // Activated sibling must keep named dealer (not emit "It deals…").
    assert_full_round_trip(
        &card,
        "When Bullseye enters, you may sacrifice an artifact or discard a nonland card. When you do, Bullseye deals 2 damage to any target.\n{3}, {T}, Sacrifice an artifact or discard a nonland card: Bullseye deals 2 damage to any target.",
    );

    let pctx = PatternCtx { card: &card };
    let parsed = try_parse(text, text, &pctx).expect("trigger should parse");
    let Ability::TriggeredAbility { effects, .. } = &parsed.abilities[0] else {
        panic!("expected triggered ability");
    };
    let Effect::DelayedTrigger {
        effects: nested, ..
    } = &effects[1]
    else {
        panic!("expected when-you-do effect");
    };
    let Effect::Damage {
        dealer: Some(dealer),
        ..
    } = &nested[0]
    else {
        panic!("expected damage with a dealer");
    };
    assert!(
        matches!(dealer, ObjectRef::Source),
        "named damage dealer should be ObjectRef::Source, got {dealer:?}"
    );
}

#[test]
fn trigger_attacks_alone_pump_round_trips() {
    let card = ctx();
    assert_round_trip(
        &card,
        "Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.",
    );
}

#[test]
fn trigger_create_named_colorless_token_round_trips() {
    let mut card = ctx();
    card.name = "Doctor Doom".into();
    card.type_line = Some("Legendary Creature — Human Villain".into());
    assert_round_trip(
        &card,
        "When Doctor Doom enters, create two 3/3 colorless Robot Villain artifact creature tokens named Doombot.",
    );
}

#[test]
fn trigger_colleen_wing_counter_and_scry_round_trips() {
    let mut card = ctx();
    card.name = "Colleen Wing, Street Samurai".into();
    card.type_line = Some("Legendary Creature — Human Samurai Hero".into());
    let text = "Whenever you cast a spell that targets a creature you control, put a +1/+1 counter on Colleen Wing. Scry 1.";
    assert_round_trip(&card, text);
    assert_full_round_trip(&card, text);
}

#[test]
fn trigger_war_machine_characteristic_pump_round_trips() {
    let mut card = ctx();
    card.name = "War Machine, Legacy of Iron".into();
    card.type_line = Some("Legendary Artifact Creature — Human Hero".into());
    let text = "At the beginning of combat on your turn, another target creature you control gets +X/+0 until end of turn, where X is War Machine's power.";
    assert_round_trip(&card, text);
    assert_full_round_trip(&card, text);

    let pctx = PatternCtx { card: &card };
    let parsed = try_parse(text, text, &pctx).expect("trigger should parse");
    let Ability::TriggeredAbility { effects, .. } = &parsed.abilities[0] else {
        panic!("expected triggered ability");
    };
    let Effect::Pump {
        x: Some(crate::ir::XDef::Characteristic { of, .. }),
        ..
    } = &effects[0]
    else {
        panic!("expected characteristic pump, got {:?}", effects[0]);
    };
    assert!(
        matches!(of, ObjectRef::Source),
        "X-of source characteristic should be ObjectRef::Source, got {of:?}"
    );
}

#[test]
fn trigger_captain_america_characteristic_pump_round_trips() {
    let mut card = ctx();
    card.name = "Captain America, Wings of Freedom".into();
    card.type_line = Some("Legendary Creature — Human Soldier Hero".into());
    let text = "Whenever Captain America attacks, each other Hero you control gets +X/+X until end of turn, where X is Captain America's toughness.";
    assert_round_trip(&card, text);
    assert_full_round_trip(&card, text);
}

fn maria_hill_oracle() -> CardOracle {
    CardOracle {
        oracle_key: "Agent Maria Hill".into(),
        name: "Agent Maria Hill".into(),
        mana_cost: Some("{W}".into()),
        cmc: Some(1.0),
        type_line: Some("Legendary Creature — Human Spy Hero".into()),
        oracle_text: Some(
            "Whenever Agent Maria Hill becomes tapped to pay a teamwork cost, put a +1/+1 counter on her and draw a card."
                .into(),
        ),
        colors: Some(vec!["W".into()]),
        color_identity: vec!["W".into()],
        keywords: vec![],
        power: Some("2".into()),
        toughness: Some("1".into()),
        loyalty: None,
        defense: None,
        layout: "normal".into(),
        faces: None,
    }
}

#[test]
fn maria_hill_on_her_round_trips() {
    let card = maria_hill_oracle();
    let report = crate::honest::closed_ok(&card).unwrap();
    assert!(
        report.ok,
        "reasons={:?} diags={:?}",
        report.reasons, report.diagnostics
    );
}

#[test]
fn maria_hill_put_counters_on_it_and_feminine() {
    let card = maria_hill_oracle();
    let text = card.oracle_text.as_deref().unwrap();
    let pctx = PatternCtx { card: &card };
    let parsed = try_parse(text, text, &pctx).expect("trigger should parse");
    let Ability::TriggeredAbility {
        when: Some(when),
        effects,
        ..
    } = &parsed.abilities[0]
    else {
        panic!("expected triggered ability");
    };
    assert!(
        matches!(
            atom_event(when),
            Event::BecomesTapped {
                who: EventSubject::Ref {
                    object: ObjectRef::Source
                },
                reason: Some(TapReason::TeamworkCost),
            }
        ),
        "Maria Hill trigger subject should be Source, got {when:?}"
    );
    let Effect::PutCounters { on, .. } = &effects[0] else {
        panic!("expected put counters, got {:?}", effects[0]);
    };
    assert!(
        matches!(on, ObjectRef::Source),
        "on her should remap to ObjectRef::Source, got {on:?}"
    );
    assert!(matches!(effects[1], Effect::DrawCards { .. }));

    let compiled = crate::compile::compile(&card).unwrap();
    let state = compiled.graph.play_lines[0]
        .object_state()
        .expect("permanent state");
    assert_eq!(state.grammatical_gender, Some(GrammaticalGender::Feminine));
}

#[test]
fn etb_it_connives_is_source() {
    let mut card = ctx();
    card.name = "Red Room Recruit".into();
    card.oracle_text = Some("When this creature enters, it connives.".into());
    let compiled = crate::compile::compile(&card).unwrap();
    let Ability::TriggeredAbility { effects, .. } = compiled.graph.play_lines[0]
        .ability_slice()
        .iter()
        .find(|a| matches!(a, Ability::TriggeredAbility { .. }))
        .expect("etb trigger")
    else {
        unreachable!()
    };
    assert!(
        matches!(
            &effects[0],
            Effect::KeywordAction {
                subject: Some(ObjectRef::Source),
                ..
            }
        ),
        "ETB it connives should be Source, got {:?}",
        effects[0]
    );
    assert!(
        crate::round_trip_ok(&card).expect("etb connive should emit"),
        "ETB it connives must still emit as it, not drop closedOk"
    );
}

#[test]
fn tigra_named_etb_trigger_is_source() {
    let mut card = ctx();
    card.name = "Tigra, Feline Fury".into();
    card.type_line = Some("Legendary Creature — Cat Human Hero".into());
    let text = "When Tigra enters, draw a card.";
    let pctx = PatternCtx { card: &card };
    let parsed = try_parse(text, text, &pctx).expect("trigger should parse");
    let Ability::TriggeredAbility {
        when: Some(when), ..
    } = &parsed.abilities[0]
    else {
        panic!("expected triggered ability");
    };
    assert!(
        matches!(
            atom_event(when),
            Event::Enters {
                who: EventSubject::Ref {
                    object: ObjectRef::Source
                }
            }
        ),
        "Tigra named ETB should be Source, got {when:?}"
    );
}

#[test]
fn hydra_this_creature_dealer_is_source() {
    let mut card = ctx();
    card.name = "HYDRA Assault Robot".into();
    card.type_line = Some("Artifact Creature — Robot Villain".into());
    let text =
        "Whenever another Villain and/or artifact you control enters, this creature deals 1 damage to target opponent.";
    let pctx = PatternCtx { card: &card };
    let parsed = try_parse(text, text, &pctx).expect("trigger should parse");
    let Ability::TriggeredAbility { effects, .. } = &parsed.abilities[0] else {
        panic!("expected triggered ability");
    };
    let Effect::Damage {
        dealer: Some(dealer),
        ..
    } = &effects[0]
    else {
        panic!("expected damage, got {:?}", effects[0]);
    };
    assert!(
        matches!(dealer, ObjectRef::Source),
        "HYDRA this-creature dealer should be Source, got {dealer:?}"
    );
}

#[test]
fn alien_invasion_this_enchantment_is_source() {
    let mut card = ctx();
    card.name = "Alien Invasion".into();
    card.type_line = Some("Enchantment".into());
    let text = "At the beginning of combat on your turn, create a 1/1 red Alien creature token with haste and \"This token attacks each combat if able.\" Put a +1/+1 counter on it for each invasion counter on this enchantment, then put an invasion counter on this enchantment.";
    let pctx = PatternCtx { card: &card };
    let parsed = try_parse(text, text, &pctx).expect("trigger should parse");
    let Ability::TriggeredAbility { effects, .. } = &parsed.abilities[0] else {
        panic!("expected triggered ability");
    };
    let Some(Effect::PutCounters {
        counter,
        on: ObjectRef::Source,
        quantity: crate::ir::Quantity::Fixed { amount: 1 },
        ..
    }) = effects.iter().find(|e| {
        matches!(
            e,
            Effect::PutCounters {
                counter,
                ..
            } if counter == "invasion"
        )
    })
    else {
        panic!("expected invasion counter on Source, got {effects:?}");
    };
    assert_eq!(counter, "invasion");
}

fn load_msh(slug: &str) -> CardOracle {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/cards/sets/msh")
        .join(slug)
        .join("oracle.json");
    serde_json::from_str(
        &std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display())),
    )
    .unwrap()
}

fn assert_closes(slug: &str) {
    let card = load_msh(slug);
    let report = crate::honest::closed_ok(&card).unwrap();
    if report.ok {
        return;
    }
    let compiled = crate::compile(&card).unwrap();
    let back = crate::decompile(&compiled.graph).unwrap();
    panic!(
        "{slug} reasons={:?} diags={:?}\nwant:\n{}\ngot:\n{}",
        report.reasons,
        report.diagnostics,
        card.oracle_text.as_deref().unwrap_or(""),
        back.oracle_text.as_deref().unwrap_or(""),
    );
}

#[test]
fn kang_temporal_tyrant_closes() {
    assert_closes("kang-temporal-tyrant");
}

#[test]
fn madame_masque_closes() {
    assert_closes("madame-masque");
}

fn ant_man_army_oracle() -> CardOracle {
    CardOracle {
        oracle_key: "Ant-Man's Army".into(),
        name: "Ant-Man's Army".into(),
        mana_cost: Some("{2}{G}".into()),
        cmc: Some(3.0),
        type_line: Some("Creature — Insect".into()),
        oracle_text: Some(
            "When this creature enters, create a Food token or a Treasure token. (A Food token is an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\" A Treasure token is an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")"
                .into(),
        ),
        colors: Some(vec!["G".into()]),
        color_identity: vec!["G".into()],
        keywords: vec!["Treasure".into(), "Food".into()],
        power: Some("3".into()),
        toughness: Some("2".into()),
        loyalty: None,
        defense: None,
        layout: "normal".into(),
        faces: None,
    }
}

#[test]
fn ant_man_army_closes() {
    let card = ant_man_army_oracle();
    let report = crate::honest::closed_ok(&card).unwrap();
    assert!(
        report.ok,
        "reasons={:?} diags={:?}",
        report.reasons, report.diagnostics
    );
}

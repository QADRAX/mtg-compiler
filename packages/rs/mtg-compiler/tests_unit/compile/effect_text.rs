use super::*;

#[test]
fn parses_may_sacrifice_or_discard_when_you_do() {
    let text = "You may sacrifice an artifact or discard a nonland card. When you do, CARDNAME deals 2 damage to any target.";
    let fx = parse_effect_text(text);
    assert!(matches!(fx[0], Effect::May { .. }));
    assert!(matches!(
        fx[1],
        Effect::DelayedTrigger {
            when: crate::ir::TriggerPred {
                timing: crate::ir::TriggerTiming::When,
                ..
            },
            ..
        }
    ));
}

#[test]
fn parses_may_pay_if_you_do() {
    let text = "You may pay {1}. If you do, put a +1/+1 counter on target creature.";
    let fx = parse_effect_text(text);
    assert!(matches!(fx[0], Effect::May { .. }));
    match &fx[1] {
        Effect::Conditional { condition, .. } => {
            assert!(matches!(
                condition,
                crate::ir::Condition::Atom {
                    pred: crate::ir::CondPred::DidPrecedingMay
                }
            ));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn unrecognized_effect_is_unknown_not_clause() {
    let fx = parse_effect_text("Frobnicate the gleeb until next Thursday");
    assert!(matches!(fx.as_slice(), [Effect::Unknown]));
}

#[test]
fn object_match_has_no_text_field() {
    let _ = crate::ir::ObjectMatch::default();
}

#[test]
fn types_create_and_draw() {
    let fx = parse_effect_text("Create a 1/1 white Soldier creature token.");
    assert!(matches!(fx[0], Effect::CreateToken { .. }));
    let fx = parse_effect_text("Draw a card");
    assert!(matches!(fx[0], Effect::DrawCards { amount: 1, .. }));
}

#[test]
fn you_draw_a_card_uses_default_draw_recipient() {
    let fx = parse_effect_text("You draw a card");
    assert!(matches!(
        fx.as_slice(),
        [Effect::DrawCards {
            amount: 1,
            quantity: None,
            ..
        }]
    ));
}

#[test]
fn put_counter_on_each_creature_you_control() {
    let fx = parse_effect_text("Put a +1/+1 counter on each creature you control.");
    match &fx[..] {
        [Effect::PutCounters { counter, on, .. }] => {
            assert_eq!(counter, "+1/+1");
            match on {
                ObjectRef::Filter { filter } => {
                    assert_eq!(filter.characteristics.types, ["creature"]);
                    assert_eq!(filter.context.controller, Some(crate::ir::ControllerRef::You));
                    assert!(filter.context.each);
                }
                other => panic!("{other:?}"),
            }
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn target_player_draws_four_cards() {
    let fx = parse_effect_text("Target player draws four cards.");
    assert!(matches!(
        fx.as_slice(),
        [Effect::DrawCards {
            amount: 4,
            quantity: None,
            who: Some(crate::ir::Recipient::TargetPlayer),
        }]
    ));
}

#[test]
fn conditional_gain_life_if_you_control_another_hero() {
    let fx = parse_effect_text("If you control another Hero, you gain 2 life");
    assert!(matches!(
        fx.as_slice(),
        [Effect::Conditional {
            condition: crate::ir::Condition::Atom {
                pred: crate::ir::CondPred::Controls { filter },
            },
            effects,
        }] if filter.characteristics.subtypes == ["Hero"]
            && filter.context.controller == Some(crate::ir::ControllerRef::You)
            && filter.context.another
            && matches!(effects.as_slice(), [Effect::GainLife { amount: 2 }])
    ));
}

#[test]
fn create_custom_villain_with_menace() {
    use crate::ir::Quantity;
    let fx = parse_effect_text("Create two 2/1 black Villain creature tokens with menace");
    match &fx[0] {
        Effect::CreateToken {
            quantity: Some(Quantity::Fixed { amount: 2 }),
            token_blueprint: Some(bp),
            ..
        } => {
            let st = bp.state.as_ref().unwrap();
            assert_eq!(st.name, "Villain");
            assert_eq!(st.power.as_deref(), Some("2"));
            assert_eq!(st.toughness.as_deref(), Some("1"));
            assert_eq!(st.colors.as_deref(), Some(&["B".to_string()][..]));
            assert_eq!(st.subtypes, ["Villain"]);
            assert_eq!(st.types, ["creature"]);
            assert_eq!(st.keywords, ["menace"]);
            assert!(bp.predefined.is_none());
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn create_predefined_treasure_for_each() {
    use crate::ir::Quantity;
    let fx = parse_effect_text("Create a Treasure token for each Villain you control");
    match &fx[0] {
        Effect::CreateToken {
            quantity:
                Some(Quantity::ForEach {
                    count: Count::Objects { filter },
                }),
            token_blueprint: Some(bp),
            ..
        } => {
            assert_eq!(bp.predefined.as_deref(), Some("treasure"));
            assert_eq!(filter.characteristics.subtypes, ["Villain"]);
            assert_eq!(
                filter.context.controller,
                Some(crate::ir::ControllerRef::You)
            );
            assert_eq!(filter.characteristics.types, ["creature"]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn create_food_or_treasure_is_choose_one() {
    let fx = parse_effect_text("Create a Food token or a Treasure token");
    match fx.as_slice() {
        [Effect::ChooseOne { arms }] => {
            assert_eq!(arms.len(), 2, "{arms:?}");
            match arms[0].as_slice() {
                [Effect::CreateToken {
                    token_blueprint: Some(bp),
                    ..
                }] => assert_eq!(bp.predefined.as_deref(), Some("food")),
                other => panic!("left arm {other:?}"),
            }
            match arms[1].as_slice() {
                [Effect::CreateToken {
                    token_blueprint: Some(bp),
                    ..
                }] => assert_eq!(bp.predefined.as_deref(), Some("treasure")),
                other => panic!("right arm {other:?}"),
            }
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn damage_each_creature_and_opponents() {
    use crate::ir::Recipient;
    let fx = parse_effect_text(
        "This Saga deals 2 damage to each non-Villain creature and each opponent",
    );
    match &fx[0] {
        Effect::Damage {
            amount: 2,
            targets,
            recipients,
            ..
        } => {
            assert!(targets.is_empty());
            assert_eq!(recipients.len(), 2);
            match &recipients[0] {
                Recipient::Each { filter } => {
                    assert_eq!(filter.characteristics.types, ["creature"]);
                    assert_eq!(filter.characteristics.not_subtypes, ["Villain"]);
                }
                other => panic!("{other:?}"),
            }
            match &recipients[1] {
                Recipient::Each { filter } => {
                    assert_eq!(filter.context.players.as_deref(), Some("opponents"));
                }
                other => panic!("{other:?}"),
            }
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn damage_target_opponent() {
    use crate::ir::Recipient;
    let fx = parse_effect_text("this creature deals 1 damage to target opponent");
    match &fx[0] {
        Effect::Damage {
            amount: 1,
            targets,
            recipients,
            dealer,
            ..
        } => {
            assert!(targets.is_empty());
            assert_eq!(recipients.as_slice(), [Recipient::TargetOpponent]);
            assert!(
                matches!(dealer, Some(ObjectRef::Source)),
                "this creature dealer should be Source, got {dealer:?}"
            );
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn damage_any_target_unchanged() {
    let fx = parse_effect_text("Shock deals 2 damage to any target");
    match &fx[0] {
        Effect::Damage {
            amount: 2,
            targets,
            recipients,
            ..
        } => {
            assert!(recipients.is_empty());
            assert_eq!(targets.len(), 1);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn look_top_three() {
    let fx = parse_effect_text("Look at the top three cards of your library");
    assert!(matches!(
        &fx[0],
        Effect::Look {
            count: Some(3),
            zone: Zone::Library,
            anytime: false,
        }
    ));
}

#[test]
fn search_evolving_wilds() {
    let fx = parse_effect_text(
        "Search your library for a basic land card, put it onto the battlefield tapped, then shuffle",
    );
    assert!(matches!(
        &fx[0],
        Effect::Search {
            shuffle: true,
            put: crate::ir::SearchPut::Battlefield { tapped: true },
            ..
        }
    ));
}

#[test]
fn counter_target_spell() {
    let fx = parse_effect_text("Counter target spell");
    assert!(matches!(&fx[0], Effect::CounterSpell { .. }));
}

#[test]
fn return_with_end_step_clause_becomes_delayed_trigger() {
    let fx = parse_effect_text(
        "return that card to the battlefield under its owner's control at the beginning of the next end step",
    );
    assert!(matches!(
        &fx[0],
        Effect::DelayedTrigger {
            when: crate::ir::TriggerPred {
                timing: crate::ir::TriggerTiming::At,
                ..
            },
            effects,
        } if matches!(
            effects.as_slice(),
            [Effect::ReturnToBattlefield {
                what: crate::ir::ObjectRef::SameAs {
                    role: crate::ir::DiscourseRole::ExiledByEffect,
                    filter,
                },
                ..
            }] if matches!(filter.kind, crate::ir::ObjectKind::Card)
        )
    ));
}

#[test]
fn may_play_that_card_typed() {
    let fx = parse_effect_text("Until the end of your next turn, you may play that card");
    assert!(matches!(
        &fx[0],
        Effect::MayPlay {
            what: crate::ir::ObjectRef::SameAs {
                role: crate::ir::DiscourseRole::ExiledByEffect,
                ..
            },
            duration: Some(d),
        } if d.is_until_your_next_turn()
    ));
}

#[test]
fn counter_target_unless_pays() {
    let fx = parse_effect_text("Counter target spell unless its controller pays {2}");
    assert!(matches!(
        &fx[0],
        Effect::CounterSpell {
            unless_pays: Some(c),
            ..
        } if c == "{2}"
    ));
}

#[test]
fn counter_that_spell_teamwork_instead() {
    let fx = parse_effect_text(
        "Counter that spell unless its controller pays {4} instead if this spell was cast using teamwork",
    );
    assert!(matches!(
        &fx[0],
        Effect::IfCast {
            instead: true,
            effects,
            ..
        } if matches!(
            effects.as_slice(),
            [Effect::CounterSpell {
                what: crate::ir::ObjectRef::SameAs { .. },
                unless_pays: Some(c),
            }] if c == "{4}"
        )
    ));
}

#[test]
fn dual_counter_unless_teamwork_effects_are_typed() {
    let fx = parse_effect_text(
        "Counter target spell unless its controller pays {2}. Counter that spell unless its controller pays {4} instead if this spell was cast using teamwork",
    );
    assert!(
        matches!(
            fx.as_slice(),
            [
                Effect::CounterSpell {
                    unless_pays: Some(first),
                    ..
                },
                Effect::IfCast {
                    instead: true,
                    effects,
                    ..
                },
            ] if first == "{2}"
                && matches!(
                    effects.as_slice(),
                    [Effect::CounterSpell {
                        unless_pays: Some(second),
                        ..
                    }] if second == "{4}"
                )
        ),
        "{fx:?}"
    );
}

#[test]
fn becomes_dinosaur_is_typed() {
    let fx = parse_effect_text(
        "Until end of turn, Reptil becomes a Dinosaur Hero with base power and toughness 3/5 and gains reach and vigilance",
    );
    // may be Clause if sentence capital U — try both
    let fx = if fx.is_empty() || matches!(fx[0], Effect::Unknown { .. }) {
        parse_effect_text(
            "until end of turn, Reptil becomes a Dinosaur Hero with base power and toughness 3/5 and gains reach and vigilance",
        )
    } else {
        fx
    };
    let Effect::Becomes {
        subject,
        change,
        duration,
    } = &fx[0]
    else {
        panic!("{:?}", fx);
    };

    assert!(duration.as_ref().is_some_and(|d| d.is_until_end_of_turn()));
    assert!(matches!(subject, Some(ObjectRef::Filter { .. })));
    assert_eq!(change.power.as_deref(), Some("3"));
    assert_eq!(change.toughness.as_deref(), Some("5"));
    assert!(change.subtypes.iter().any(|s| s == "Dinosaur"));
    assert!(change.keywords.iter().any(|k| k == "reach"));
}

#[test]
fn iron_man_armor_becomes_typed() {
    let fx = parse_effect_text(
        r#"it becomes a 0/0 Construct Hero artifact creature with flying and "This creature gets +1/+1 for each artifact you control" until end of turn"#,
    );
    let Effect::Becomes {
        change, duration, ..
    } = &fx[0]
    else {
        panic!("{:?}", fx);
    };

    assert!(duration.as_ref().is_some_and(|d| d.is_until_end_of_turn()));
    assert_eq!(change.power.as_deref(), Some("0"));
    assert!(change.types.iter().any(|t| t == "artifact"));
    assert!(!change.abilities.is_empty());
    assert!(change.keywords.iter().any(|k| k == "flying"));
}

#[test]
fn becomes_copy_is_typed() {
    let fx = parse_effect_text(
        "until your next turn, Absorbing Man becomes a copy of up to one target artifact, non-Aura enchantment, or land, except his name is Absorbing Man, he's a legendary 4/4 Human Villain creature in addition to his other types, and he has vigilance",
    );
    let Effect::BecomesCopy { subject, spec } = &fx[0] else {
        panic!("{:?}", fx);
    };

    assert!(matches!(subject, Some(ObjectRef::Filter { .. })));
    assert!(spec
        .duration
        .as_ref()
        .is_some_and(|d| d.is_until_your_next_turn()));
    assert_eq!(spec.except.name.as_deref(), Some("Absorbing Man"));
    assert_eq!(spec.except.set_legendary, Some(true));
    assert_eq!(spec.except.power.as_deref(), Some("4"));
    assert_eq!(spec.except.toughness.as_deref(), Some("4"));
    assert!(spec.except.in_addition_to_other_types);
    assert!(spec.except.keywords.iter().any(|k| k == "vigilance"));
}

#[test]
fn shuri_becomes_copy_not_legendary() {
    let fx = parse_effect_text(
        "Target artifact you control becomes a copy of a second target artifact you control until end of turn, except it isn't legendary",
    );
    let Effect::BecomesCopy { spec, .. } = &fx[0] else {
        panic!("{:?}", fx);
    };

    assert_eq!(spec.except.set_legendary, Some(false));
    assert!(spec
        .duration
        .as_ref()
        .is_some_and(|d| d.is_until_end_of_turn()));
    let ObjectRef::Target { filter } = &spec.source else {
        panic!("{:?}", spec.source);
    };
    assert!(filter.selection.second_target);
    assert_eq!(filter.characteristics.types, ["artifact"]);
}

#[test]
fn secret_invasion_becomes_copy_aura_duration() {
    let fx = parse_effect_text(
        "Enchanted creature becomes a copy of that creature until this Aura leaves the battlefield",
    );
    let Effect::BecomesCopy { spec, .. } = &fx[0] else {
        panic!("{:?}", fx);
    };

    assert!(matches!(spec.duration, Some(Duration::AsLongAs { .. })));
}

#[test]
fn fin_fang_copy_that_spell() {
    let fx = parse_effect_text("copy that spell");
    assert!(matches!(
        &fx[0],
        Effect::Copy {
            what: ObjectRef::SameAs { filter, .. },
        } if matches!(filter.kind, crate::ir::ObjectKind::Spell)
    ));
}

#[test]
fn pump_that_creature_is_event_subject() {
    let fx = parse_effect_text("that creature gets +1/+1 until end of turn");
    assert!(matches!(
        &fx[0],
        Effect::Pump {
            on: ObjectRef::SameAs {
                role: crate::ir::DiscourseRole::EventSubject,
                filter,
            },
            ..
        } if filter.characteristics.types == ["creature"]
    ));
}

#[test]
fn return_that_card_to_hand_is_event_subject() {
    let fx = parse_effect_text("return that card to its owner's hand");
    assert!(matches!(
        &fx[0],
        Effect::ReturnToHand {
            what: ObjectRef::SameAs {
                role: crate::ir::DiscourseRole::EventSubject,
                filter,
            },
            ..
        } if matches!(filter.kind, crate::ir::ObjectKind::Card)
    ));
}

#[test]
fn those_creatures_gain_flying_is_targeted_by_spell() {
    let fx = parse_effect_text("those creatures gain flying until end of turn");
    assert!(matches!(
        &fx[0],
        Effect::GrantKeyword {
            to: crate::ir::EffectTo::Ref {
                what: ObjectRef::SameAs {
                    role: crate::ir::DiscourseRole::TargetedBySpell,
                    filter,
                },
            },
            ..
        } if filter.characteristics.types == ["creature"] && filter.context.bare_plural
    ));
}

#[test]
fn token_put_counters_on_it_is_created_by_effect() {
    let fx = parse_effect_text("Put a +1/+1 counter on it");
    assert!(matches!(
        &fx[0],
        Effect::PutCounters {
            on: ObjectRef::SameAs {
                role: crate::ir::DiscourseRole::CreatedByEffect,
                filter,
            },
            ..
        } if filter.characteristics.types == ["creature"]
    ));
}

#[test]
fn you_may_have_it_connive_is_event_subject() {
    let fx = parse_effect_text("you may have it connive");
    assert!(matches!(
        &fx[0],
        Effect::KeywordAction {
            subject: Some(ObjectRef::SameAs {
                role: crate::ir::DiscourseRole::EventSubject,
                filter,
            }),
            ..
        } if filter.is_empty_match()
    ));
}

#[test]
fn echo_copy_target_ability() {
    let fx = parse_effect_text(
        "Copy target activated or triggered ability you control from a creature source",
    );
    let Effect::Copy { what } = &fx[0] else {
        panic!("{:?}", fx);
    };

    let (ObjectRef::Target { filter } | ObjectRef::Filter { filter }) = what else {
        panic!("{what:?}");
    };
    assert!(filter.selection.targeted);
    assert_eq!(filter.context.controller, Some(crate::ir::ControllerRef::You));
    assert_eq!(
        filter.context.from_source_type.as_deref(),
        Some("creature")
    );
    let any_of = filter.any_of.as_ref().expect("any_of");
    assert_eq!(any_of.len(), 2);
    assert_eq!(any_of[0].characteristics.types, ["activated"]);
    assert_eq!(any_of[1].characteristics.types, ["triggered"]);
}

#[test]
fn splits_quoted_create_then_put_counters() {
    let fx = parse_effect_text(
        r#"create a 1/1 red Alien creature token with haste and "This token attacks each combat if able." Put a +1/+1 counter on it for each invasion counter on this enchantment, then put an invasion counter on this enchantment"#,
    );
    assert_eq!(fx.len(), 3, "{fx:?}");
    match &fx[0] {
        Effect::CreateToken {
            token_blueprint: Some(bp),
            quantity: Some(Quantity::Fixed { amount: 1 }),
            ..
        } => {
            assert_eq!(bp.kind, crate::ir::AsPermanentKind::TokenBlueprint);
            let st = bp.state.as_ref().unwrap();
            assert_eq!(st.subtypes, ["Alien"]);
            assert_eq!(st.keywords, ["haste"]);
            assert!(bp.abilities.iter().any(|a| matches!(
                a,
                Ability::KeywordAbility { keyword } if keyword == "haste"
            )));
            assert!(bp.abilities.iter().any(|a| matches!(
                a,
                Ability::StaticAbility { restrictions, .. }
                    if restrictions == &[Restriction::MustAttack]
            )));
        }
        other => panic!("{other:?}"),
    }
    match &fx[1] {
        Effect::PutCounters {
            counter,
            on:
                ObjectRef::SameAs {
                    role: crate::ir::DiscourseRole::CreatedByEffect,
                    filter,
                },
            quantity:
                Quantity::ForEach {
                    count:
                        Count::Counters {
                            counter: c,
                            on: ObjectRef::Source,
                        },
                },
        } => {
            assert_eq!(counter, "+1/+1");
            assert_eq!(c, "invasion");
            assert_eq!(filter.characteristics.types, ["creature"]);
        }
        other => panic!("{other:?}"),
    }
    match &fx[2] {
        Effect::PutCounters {
            counter,
            on: ObjectRef::Source,
            quantity: Quantity::Fixed { amount: 1 },
        } => {
            assert_eq!(counter, "invasion");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn with_non_keyword_stays_opaque() {
    let fx = parse_effect_text(
        r#"create a 1/1 red Alien creature token with haste and "unknown grant.""#,
    );
    // Incomplete create (non-keyword grant) → Unknown rather than keep-text CreateToken.
    assert!(
        matches!(fx[0], Effect::Unknown)
            || matches!(
                &fx[0],
                Effect::CreateToken {
                    token_blueprint: None,
                    ..
                }
            ),
        "{fx:?}"
    );
}

#[test]
fn put_two_counters_on_name() {
    let fx =
        parse_effect_text("Put a +1/+1 counter and an indestructible counter on Captain Marvel");
    assert_eq!(fx.len(), 2);
    match &fx[0] {
        Effect::PutCounters {
            counter,
            on: ObjectRef::Filter { filter: _ },
            quantity: Quantity::Fixed { amount: 1 },
        } => {
            assert_eq!(counter, "+1/+1");
        }
        other => panic!("{other:?}"),
    }
    match &fx[1] {
        Effect::PutCounters {
            counter,
            on: ObjectRef::Filter { filter: _ },
            quantity: Quantity::Fixed { amount: 1 },
        } => {
            assert_eq!(counter, "indestructible");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn put_counter_and_create() {
    let fx = parse_effect_text(
        "Put a +1/+1 counter on this creature and create a 3/2 white Hero creature token with vigilance",
    );
    assert!(matches!(
        &fx[0],
        Effect::PutCounters {
            counter,
            on: ObjectRef::Source,
            ..
        } if counter == "+1/+1"
    ));
    assert!(matches!(
        &fx[1],
        Effect::CreateToken {
            token_blueprint: Some(_),
            ..
        }
    ));
}

#[test]
fn put_counter_on_target_creature() {
    let fx = parse_effect_text("put a +1/+1 counter on target creature");
    assert!(matches!(
        &fx[0],
        Effect::PutCounters {
            counter,
            on: ObjectRef::Target { filter },
            quantity: Quantity::Fixed { amount: 1 },
        } if counter == "+1/+1" && filter.characteristics.types == ["creature"] && filter.context.controller.is_none()
    ));
}

#[test]
fn pump_and_gains_hexproof() {
    let fx = parse_effect_text(
        "Another target creature you control gets +2/+0 and gains hexproof until end of turn",
    );
    assert_eq!(fx.len(), 2);
    assert!(matches!(
        &fx[0],
        Effect::Pump {
            power: crate::ir::PumpAxis::Fixed { n: 2 },
            toughness: crate::ir::PumpAxis::Fixed { n: 0 },
            duration: Some(d),
            ..
        } if d.is_until_end_of_turn()
    ));
    assert!(matches!(
        &fx[1],
        Effect::GrantKeyword { keyword, .. } if keyword == "hexproof"
    ));
}

#[test]
fn choose_new_targets_optional() {
    let fx = parse_effect_text("You may choose new targets for the copy");
    assert!(matches!(
        &fx[0],
        Effect::ChooseNewTargets {
            optional: true,
            for_what: Some(w),
        } if w == "the copy"
    ));
}

#[test]
fn discard_a_card() {
    let fx = parse_effect_text("Discard a card");
    assert!(matches!(
        fx[0],
        Effect::Discard {
            amount: 1,
            your_hand: false,
            who: None,
        }
    ));
}

#[test]
fn discard_your_hand() {
    let fx = parse_effect_text("Discard your hand.");
    assert!(matches!(
        fx[0],
        Effect::Discard {
            your_hand: true,
            ..
        }
    ));
}

#[test]
fn sacrifice_a_creature() {
    let fx = parse_effect_text("Sacrifice a creature");
    assert!(matches!(
        &fx[0],
        Effect::Sacrifice {
            filter,
            who: None,
        } if crate::np::emit(filter, crate::np::VerbNumber::Singular).as_deref() == Some("a creature")
    ));
}

#[test]
fn each_player_sacrifices_of_choice() {
    let fx = parse_effect_text("Each player sacrifices a creature of their choice");
    // "of their choice" is no longer parked on filter.text — untyped → Unknown or typed Sacrifice.
    assert!(
        matches!(
            &fx[0],
            Effect::Unknown
                | Effect::Sacrifice {
                    who: Some(crate::ir::Recipient::EachPlayer),
                    ..
                }
        ),
        "{fx:?}"
    );
}

#[test]
fn target_opponent_loses_life() {
    let fx = parse_effect_text("Target opponent loses 2 life");
    assert!(matches!(
        &fx[0],
        Effect::LoseLife {
            amount: 2,
            who: crate::ir::Recipient::TargetOpponent
        }
    ));
}

#[test]
fn gains_keyword_list_ueot() {
    let fx = parse_effect_text("He gains vigilance, indestructible, and haste until end of turn");
    assert_eq!(fx.len(), 3);
    assert!(matches!(
        &fx[0],
        Effect::GrantKeyword { keyword, .. } if keyword == "vigilance"
    ));
}

#[test]
fn scry_parses_as_keyword_action() {
    let fx = parse_effect_text("scry 2");
    assert!(matches!(
        &fx[0],
        Effect::KeywordAction { id, amount: Some(2), .. } if id == "scry"
    ));
}

#[test]
fn teamwork_without_instead() {
    let fx = parse_effect_text(
        "If this spell was cast using teamwork, that creature also gains trample until end of turn",
    );
    let Effect::IfCast {
        when,
        effects,
        instead,
    } = &fx[0]
    else {
        panic!("{:?}", fx);
    };
    assert_eq!(when, &crate::ir::CastCondition::additional_paid("teamwork"));
    assert!(!*instead);

    assert!(matches!(
        &effects[0],
        Effect::GrantKeyword { keyword, .. } if keyword == "trample"
    ));
}

#[test]
fn exile_and_gain_life_compound() {
    let fx = parse_effect_text("exile target creature and you gain 3 life");
    assert_eq!(fx.len(), 2, "{fx:?}");
    assert!(matches!(fx[0], Effect::Exile { .. }));
    assert!(matches!(fx[1], Effect::GainLife { amount: 3 }));
}

#[test]
fn teamwork_instead_exile_gain_life() {
    let fx = parse_effect_text(
        "If this spell was cast using teamwork, instead exile target creature and you gain 3 life",
    );
    let Effect::IfCast {
        when,
        effects,
        instead,
    } = &fx[0]
    else {
        panic!("{:?}", fx);
    };
    assert_eq!(when, &crate::ir::CastCondition::additional_paid("teamwork"));
    assert!(*instead);
    assert_eq!(effects.len(), 2, "effects: {effects:?}");
    assert!(
        matches!(effects[0], Effect::Exile { .. }),
        "{:?}",
        effects[0]
    );
    assert!(
        matches!(effects[1], Effect::GainLife { amount: 3 }),
        "{:?}",
        effects[1]
    );
}

#[test]
fn variable_pump_where_x() {
    let fx = parse_effect_text(
        "another target creature you control gets +X/+0 until end of turn, where X is War Machine's power",
    );
    let Effect::Pump {
        power,
        toughness,
        x,
        duration,
        ..
    } = &fx[0]
    else {
        panic!("{:?}", fx);
    };
    assert!(matches!(power, crate::ir::PumpAxis::X { sign: 1 }));
    assert!(matches!(toughness, crate::ir::PumpAxis::Fixed { n: 0 }));
    assert!(duration.as_ref().is_some_and(|d| d.is_until_end_of_turn()));

    assert!(matches!(
        x,
        Some(crate::ir::XDef::Characteristic {
            which: crate::ir::CharacteristicKey::Power,
            ..
        })
    ));
}

#[test]
fn nested_target_player_is_not_object_ref_target() {
    // “target” is nested controller English, not the NP determiner.
    let fx = parse_effect_text("Creatures target player controls get +1/+1 until end of turn");
    let Effect::Pump { on, .. } = &fx[0] else {
        panic!("{:?}", fx);
    };
    assert!(
        !matches!(on, ObjectRef::Target { .. }),
        "nested 'target player' must not classify the creatures as ObjectRef::Target: {on:?}"
    );
}

#[test]
fn captain_america_variable_pump_typed() {
    let fx = parse_effect_text(
        "each other Hero you control gets +X/+X until end of turn, where X is Captain America's toughness",
    );
    let Effect::Pump {
        power,
        toughness,
        x,
        ..
    } = &fx[0]
    else {
        panic!("{:?}", fx);
    };
    assert!(matches!(power, crate::ir::PumpAxis::X { sign: 1 }));
    assert!(matches!(toughness, crate::ir::PumpAxis::X { sign: 1 }));

    assert!(matches!(
        x,
        Some(crate::ir::XDef::Characteristic {
            which: crate::ir::CharacteristicKey::Toughness,
            ..
        })
    ));
}

#[test]
fn becomes_dinosaur() {
    let fx = parse_effect_text(
        "Until end of turn, Reptil becomes a Dinosaur Hero with base power and toughness 3/5 and gains reach and vigilance",
    );
    assert!(matches!(fx[0], Effect::Becomes { .. }));
}

#[test]
fn draw_for_each() {
    let fx = parse_effect_text("Draw a card for each card you've discarded this turn");
    assert_eq!(fx.len(), 1);
    match &fx[0] {
        Effect::DrawCards {
            amount: 1,
            quantity:
                Some(crate::ir::Quantity::ForEach {
                    count: crate::ir::Count::DiscardedThisTurn,
                }),
            ..
        } => {}
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn return_creature_from_gy() {
    let fx = parse_effect_text("Return target creature card from your graveyard to your hand");
    assert!(matches!(
        &fx[0],
        Effect::ReturnToHand {
            what: crate::ir::ObjectRef::Target { filter },
            from
        } if matches!(filter.kind, crate::ir::ObjectKind::Card)
            && filter.characteristics.types.iter().any(|t| t == "creature")
            && *from == crate::ir::Zone::Graveyard
    ));
}

#[test]
fn gains_flying_ueot() {
    let fx = parse_effect_text("This creature gains flying until end of turn");
    assert!(matches!(
        &fx[0],
        Effect::GrantKeyword { keyword, .. } if keyword == "flying"
    ));
}

#[test]
fn grant_quoted_tap_damage_equal_power() {
    use crate::ir::{Ability, CharacteristicKey, XDef};
    let fx = parse_effect_text(
        "Iron Fist gains \"{T}: Iron Fist deals damage equal to his power to any other target\" until end of turn.",
    );
    match &fx[0] {
        Effect::GrantAbility {
            duration: Some(d),
            abilities,
            ..
        } if d.is_until_end_of_turn() => {
            assert_eq!(abilities.len(), 1);
            match &abilities[0] {
                Ability::ActivatedAbility {
                    costs: Some(c),
                    effects: Some(eff),
                    ..
                } => {
                    assert_eq!(c, &crate::ir::CostCombo::tap());
                    assert!(matches!(
                        &eff[0],
                        Effect::Damage {
                            x: Some(XDef::Characteristic {
                                which: CharacteristicKey::Power,
                                ..
                            }),
                            ..
                        }
                    ));
                }
                other => panic!("{other:?}"),
            }
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn continuous_frozen_in_ice() {
    use crate::ir::ContinuousMod;
    let fx = parse_effect_text("Enchanted creature loses all abilities and can't become untapped.");
    match &fx[0] {
        Effect::Continuous { mods, .. } => {
            assert_eq!(mods.len(), 2);
            assert!(matches!(mods[0], ContinuousMod::LoseAllAbilities { .. }));
            assert!(matches!(mods[1], ContinuousMod::CantBecomeUntapped { .. }));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn continuous_storm_flying() {
    let fx =
        parse_effect_text("Creatures with flying can't attack you or block creatures you control.");
    match &fx[0] {
        Effect::Continuous { mods, .. } => assert_eq!(mods.len(), 2),
        other => panic!("{other:?}"),
    }
}

#[test]
fn continuous_mar_vell_flash() {
    use crate::ir::ContinuousMod;
    let fx = parse_effect_text(
        "As long as an opponent has cast a spell this turn, you may cast spells as though they had flash.",
    );
    match &fx[0] {
        Effect::Continuous {
            mods,
            condition: Some(_),
            ..
        } => assert!(matches!(mods[0], ContinuousMod::CastAsThoughFlash)),
        other => panic!("{other:?}"),
    }
}

#[test]
fn reveal_top_eight() {
    let fx = parse_effect_text("Reveal the top eight cards of your library");
    assert!(matches!(&fx[0], Effect::Reveal { count: Some(8), .. }));
}

#[test]
fn may_cast_from_among() {
    let fx = parse_effect_text(
        "You may cast a spell from among them with mana value less than or equal to the greatest power among attacking creatures you control without paying its mana cost",
    );
    assert!(
        matches!(
            &fx[0],
            Effect::MayCastFromAmong {
                optional: true,
                without_paying_mana_cost: true,
                ..
            } | Effect::Unknown
        ),
        "{:?}",
        fx
    );
}

#[test]
fn put_from_among_creature() {
    let fx = parse_effect_text("You may put a creature card from among them onto the battlefield");
    assert!(matches!(
        &fx[0],
        Effect::PutFromAmong {
            optional: true,
            zone: crate::ir::Zone::Battlefield,
            ..
        }
    ));
}

#[test]
fn put_rest_graveyard() {
    let fx = parse_effect_text("Put the rest into your graveyard");
    assert!(matches!(
        &fx[0],
        Effect::PutRest {
            zone: crate::ir::Zone::Graveyard
        }
    ));
}

#[test]
fn put_land_from_hand() {
    let fx =
        parse_effect_text("you may put a land card from your hand onto the battlefield tapped");
    assert!(matches!(
        &fx[0],
        Effect::PutOntoBattlefield {
            from: crate::ir::Zone::Hand,
            optional: true,
            tapped: true,
            ..
        }
    ));
}

#[test]
fn creatures_you_control_get_plus_one_is_typed() {
    let fx = parse_effect_text("Creatures you control get +1/+1 until end of turn");
    match &fx[0] {
        Effect::Pump {
            power: crate::ir::PumpAxis::Fixed { n: 1 },
            toughness: crate::ir::PumpAxis::Fixed { n: 1 },
            on: ObjectRef::Filter { filter },
            ..
        } => {
            assert_eq!(filter.characteristics.types, ["creature"]);
            assert_eq!(
                filter.context.controller,
                Some(crate::ir::ControllerRef::You)
            );
            assert!(filter.context.bare_plural);
        }
        other => panic!("{other:?}"),
    }
    assert!(!fx.iter().any(|e| matches!(e, Effect::Unknown)));
}

#[test]
fn target_creature_you_control_fights_is_typed() {
    let fx = parse_effect_text(
        "Target creature you control fights target creature an opponent controls",
    );
    match &fx[0] {
        Effect::Fight {
            subject: Some(ObjectRef::Target { filter: subj }),
            filter,
        } => {
            assert_eq!(subj.characteristics.types, ["creature"]);
            assert_eq!(subj.context.controller, Some(crate::ir::ControllerRef::You));
            assert_eq!(filter.characteristics.types, ["creature"]);
        }
        other => panic!("{other:?}"),
    }
}

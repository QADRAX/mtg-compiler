use super::effects::{emit_add_mana, emit_effect, emit_object_ref};
use super::*;
use crate::ir::{
    ActionCombo, AsPermanent, CharacteristicKey, CondPred, Condition, CostAtom, CostCombo, Count,
    DiscourseRole, EffectTo, Event, EventSubject, GrammaticalGender, ObjectFilter, ObjectKind,
    ObjectMatch, ObjectRef, ObjectState, PumpAxis, Quantity, Span, SpendRestriction, TriggerPred,
    XDef, Zone,
};

fn alien_effects() -> Vec<Effect> {
    let bp = AsPermanent::token(
        ObjectState {
            name: "Alien".into(),
            supertypes: vec![],
            types: vec!["creature".into()],
            subtypes: vec!["Alien".into()],
            power: Some("1".into()),
            toughness: Some("1".into()),
            loyalty: None,
            defense: None,
            colors: Some(vec!["R".into()]),
            keywords: vec!["haste".into()],
            grammatical_gender: None,
        },
        vec![
            Ability::keyword("haste"),
            Ability::StaticAbility {
                name: None,
                layer: None,
                condition: None,
                restrictions: vec![Restriction::MustAttack],
                effects: vec![],
                resolution: crate::ir::ResolutionKind::StaticContinuous,
            },
        ],
    );
    vec![
        Effect::CreateToken {
            quantity: Some(Quantity::Fixed { amount: 1 }),
            token_blueprint: Some(Box::new(bp)),
        },
        Effect::PutCounters {
            counter: "+1/+1".into(),
            on: ObjectRef::SameAs {
                role: DiscourseRole::CreatedByEffect,
                filter: ObjectMatch {
                    characteristics: crate::ir::Characteristics {
                        types: vec!["creature".into()],
                        ..Default::default()
                    },
                    ..ObjectMatch::default()
                },
            },
            quantity: Quantity::ForEach {
                count: Count::Counters {
                    counter: "invasion".into(),
                    on: ObjectRef::Source,
                },
            },
        },
        Effect::PutCounters {
            counter: "invasion".into(),
            on: ObjectRef::Source,
            quantity: Quantity::Fixed { amount: 1 },
        },
    ]
}

#[test]
fn emits_alien_invasion_paragraph() {
    let types = vec!["enchantment".into()];
    let ctx = EmitCtx {
        source_types: &types,
        source_supertypes: &[],
        source_subtypes: &[],
        source_name: None,
        grammatical_gender: None,
    };
    let when = TriggerPred::begin_combat_you();
    let text = emit_triggered(&when, &alien_effects(), &ctx).unwrap();
    assert_eq!(
        text,
        "At the beginning of combat on your turn, create a 1/1 red Alien creature token with haste and \"This token attacks each combat if able.\" Put a +1/+1 counter on it for each invasion counter on this enchantment, then put an invasion counter on this enchantment."
    );
}

#[test]
fn emits_flying_keyword_ability() {
    let a = Ability::keyword("flying");
    let ctx = EmitCtx::default();
    assert_eq!(emit_ability(&a, &ctx).as_deref(), Some("Flying"));
}

#[test]
fn coalesce_flying_vigilance_line() {
    let abs = vec![Ability::KeywordAbilities {
        keywords: vec!["flying".into(), "vigilance".into()],
    }];
    let types = vec!["creature".into()];
    let ctx = EmitCtx {
        source_types: &types,
        source_supertypes: &[],
        source_subtypes: &[],
        source_name: None,
        grammatical_gender: None,
    };
    let text = emit_ability_list(&abs, &ctx).unwrap();
    assert_eq!(text, "Flying, vigilance");
}

#[test]
fn emits_tap_add_white() {
    let a = Ability::ActivatedAbility {
        name: None,
        costs: Some(CostCombo::tap()),
        effects: Some(vec![Effect::AddMana {
            mana: "{W}".into(),
            x: None,
            spend_only: None,
            cant_spend_to: None,
        }]),
        tags: None,
        limits: None,
        activation: None,
        activate_reduction: None,
        resolution: crate::ir::ResolutionKind::ManaAbility,
    };
    let ctx = EmitCtx::default();
    assert_eq!(emit_ability(&a, &ctx).as_deref(), Some("{T}: Add {W}."));
}

#[test]
fn emit_avengers_tower_spend() {
    let hero_spell = ObjectFilter {
        kind: ObjectKind::Spell,
        characteristics: crate::ir::Characteristics {
            subtypes: vec!["Hero".into()],
            ..Default::default()
        },
        ..Default::default()
    };
    let hero_source = ObjectFilter {
        kind: ObjectKind::Source,
        characteristics: crate::ir::Characteristics {
            subtypes: vec!["Hero".into()],
            ..Default::default()
        },
        ..Default::default()
    };
    let restriction = SpendRestriction::Or(vec![
        SpendRestriction::CastSpell { filter: hero_spell },
        SpendRestriction::ActivateAbility {
            source_filter: hero_source,
            keyword: None,
        },
    ]);

    assert_eq!(
        emit_add_mana("any", None, Some(&restriction), None, &EmitCtx::default()).as_deref(),
        Some(
            "Add one mana of any color. Spend this mana only to cast a Hero spell or to activate an ability of a Hero source"
        )
    );
}

#[test]
fn emit_ronin_spend() {
    let equipment_spell = ObjectFilter {
        kind: ObjectKind::Spell,
        characteristics: crate::ir::Characteristics {
            subtypes: vec!["Equipment".into()],
            ..Default::default()
        },
        ..Default::default()
    };
    let restriction = SpendRestriction::Or(vec![
        SpendRestriction::CastSpell {
            filter: equipment_spell,
        },
        SpendRestriction::ActivateAbility {
            source_filter: ObjectFilter::default(),
            keyword: Some("equip".into()),
        },
    ]);

    assert_eq!(
        emit_add_mana("2 any_one", None, Some(&restriction), None, &EmitCtx::default()).as_deref(),
        Some(
            "Add two mana of any one color. Spend this mana only to cast Equipment spells or activate equip abilities"
        )
    );
}

#[test]
fn emit_hydraulic_cant() {
    let restriction = SpendRestriction::CastSpell {
        filter: ObjectFilter {
            kind: ObjectKind::Spell,
            characteristics: crate::ir::Characteristics {
                not_types: vec!["artifact".into()],
                ..Default::default()
            },
            ..Default::default()
        },
    };

    assert_eq!(
        emit_add_mana("{U}", None, None, Some(&restriction), &EmitCtx::default()).as_deref(),
        Some("Add {U}. This mana can't be spent to cast a nonartifact spell")
    );
}

#[test]
fn emit_unknown_spend_is_none() {
    let restriction = SpendRestriction::Unknown("cast a weird thing".into());

    assert!(emit_add_mana("any", None, Some(&restriction), None, &EmitCtx::default()).is_none());
}

#[test]
fn emit_spend_cast_spell_with_extra_constraints_is_none() {
    let mut filters = vec![
        ObjectFilter {
            kind: ObjectKind::Spell,
            characteristics: crate::ir::Characteristics {
                subtypes: vec!["Hero".into()],
                types: vec!["creature".into()],
                ..Default::default()
            },
            ..Default::default()
        },
        ObjectFilter {
            kind: ObjectKind::Spell,
            characteristics: crate::ir::Characteristics {
                not_types: vec!["artifact".into()],
                subtypes: vec!["Hero".into()],
                ..Default::default()
            },
            ..Default::default()
        },
        ObjectFilter {
            kind: ObjectKind::Spell,
            characteristics: crate::ir::Characteristics {
                subtypes: vec!["Equipment".into()],
                ..Default::default()
            },
            context: crate::ir::MatchContext {
                controller: Some(crate::ir::ControllerRef::You),
                ..Default::default()
            },
            ..Default::default()
        },
    ];
    filters.push(ObjectFilter {
        kind: ObjectKind::Spell,
        characteristics: crate::ir::Characteristics {
            types: vec!["artifact".into()],
            ..Default::default()
        },
        selection: crate::ir::Selection {
            targeted: true,
            ..Default::default()
        },
        ..Default::default()
    });

    for filter in filters {
        let restriction = SpendRestriction::CastSpell { filter };
        assert!(emit_add_mana("any", None, Some(&restriction), None, &EmitCtx::default()).is_none());
    }
}

#[test]
fn emit_spend_activate_with_extra_constraints_is_none() {
    let restrictions = [
        SpendRestriction::ActivateAbility {
            source_filter: ObjectFilter {
                kind: ObjectKind::Source,
                characteristics: crate::ir::Characteristics {
                    types: vec!["creature".into()],
                    subtypes: vec!["Hero".into()],
                    ..Default::default()
                },
                ..Default::default()
            },
            keyword: None,
        },
        SpendRestriction::ActivateAbility {
            source_filter: ObjectFilter {
                kind: ObjectKind::Source,
                characteristics: crate::ir::Characteristics {
                    subtypes: vec!["Hero".into()],
                    not_types: vec!["artifact".into()],
                    ..Default::default()
                },
                ..Default::default()
            },
            keyword: None,
        },
        SpendRestriction::ActivateAbility {
            source_filter: ObjectFilter {
                kind: ObjectKind::Source,
                characteristics: crate::ir::Characteristics {
                    subtypes: vec!["Villain".into()],
                    ..Default::default()
                },
                any_of: Some(vec![ObjectFilter::default()]),
                ..Default::default()
            },
            keyword: None,
        },
    ];

    for restriction in restrictions {
        assert!(emit_add_mana("any", None, Some(&restriction), None, &EmitCtx::default()).is_none());
    }
}

#[test]
fn emit_spend_equip_with_source_filter_is_none() {
    let restriction = SpendRestriction::ActivateAbility {
        source_filter: ObjectFilter {
            kind: ObjectKind::Source,
            ..Default::default()
        },
        keyword: Some("equip".into()),
    };

    assert!(emit_add_mana("any", None, Some(&restriction), None, &EmitCtx::default()).is_none());
}

#[test]
fn emits_named_etb_draw() {
    let a = Ability::TriggeredAbility {
        name: Some("Avian Telepathy".into()),
        when: Some(TriggerPred::etb_this()),
        condition: None,
        restrictions: vec![],
        effects: vec![Effect::draw_cards(1)],
        modal: None,
        limits: None,
        resolution: crate::ir::ResolutionKind::UsesStack,
    };
    let types = vec!["creature".into()];
    let ctx = EmitCtx {
        source_types: &types,
        source_supertypes: &[],
        source_subtypes: &[],
        source_name: None,
        grammatical_gender: None,
    };
    assert_eq!(
        emit_ability(&a, &ctx).as_deref(),
        Some("Avian Telepathy — When this creature enters, draw a card.")
    );
}

#[test]
fn emits_draw_spell() {
    let a = Ability::SpellAbility {
        effects: Some(vec![Effect::draw_cards(2)]),
        modal: None,
        resolution: crate::ir::ResolutionKind::UsesStack,
    };
    let ctx = EmitCtx::default();
    assert_eq!(emit_ability(&a, &ctx).as_deref(), Some("Draw two cards."));
}

#[test]
fn emits_food_token() {
    let bp = AsPermanent::predefined_token("food");
    let e = Effect::CreateToken {
        quantity: Some(Quantity::Fixed { amount: 1 }),
        token_blueprint: Some(Box::new(bp)),
    };
    let ctx = EmitCtx::default();
    assert_eq!(
        emit_effect(&e, &ctx).as_deref(),
        Some("create a Food token")
    );
}

#[test]
fn emits_food_or_treasure_elliptical() {
    let e = Effect::ChooseOne {
        arms: vec![
            vec![Effect::CreateToken {
                quantity: Some(Quantity::Fixed { amount: 1 }),
                token_blueprint: Some(Box::new(AsPermanent::predefined_token("food"))),
            }],
            vec![Effect::CreateToken {
                quantity: Some(Quantity::Fixed { amount: 1 }),
                token_blueprint: Some(Box::new(AsPermanent::predefined_token("treasure"))),
            }],
        ],
    };
    let ctx = EmitCtx::default();
    assert_eq!(
        emit_effect(&e, &ctx).as_deref(),
        Some("create a Food token or a Treasure token")
    );
}

#[test]
fn emits_two_colorless_creatures() {
    let bp = AsPermanent::token(
        ObjectState {
            name: "Wall".into(),
            supertypes: vec![],
            types: vec!["creature".into()],
            subtypes: vec!["Wall".into()],
            power: Some("0".into()),
            toughness: Some("4".into()),
            loyalty: None,
            defense: None,
            colors: Some(vec![]),
            keywords: vec![],
            grammatical_gender: None,
        },
        vec![],
    );
    let e = Effect::CreateToken {
        quantity: Some(Quantity::Fixed { amount: 2 }),
        token_blueprint: Some(Box::new(bp)),
    };
    let ctx = EmitCtx::default();
    assert_eq!(
        emit_effect(&e, &ctx).as_deref(),
        Some("create two 0/4 colorless Wall creature tokens")
    );
}

#[test]
fn emits_ward_2() {
    assert_eq!(emit_keyword_slug("ward_2").as_deref(), Some("Ward {2}"));
}

#[test]
fn emits_destroy_target_creature() {
    let e = Effect::Destroy {
        filter: "target creature".into(),
    };
    let ctx = EmitCtx::default();
    assert_eq!(
        emit_effect(&e, &ctx).as_deref(),
        Some("destroy target creature")
    );
}

#[test]
fn emits_pump_ueot() {
    let e = Effect::pump_fixed(
        2,
        2,
        ObjectRef::Target {
            filter: crate::np::parse("target creature"),
        },
        true,
    );
    let ctx = EmitCtx::default();
    assert_eq!(
        emit_effect(&e, &ctx).as_deref(),
        Some("target creature gets +2/+2 until end of turn")
    );
}

#[test]
fn emits_pacifism_static() {
    let a = Ability::StaticAbility {
        name: None,
        layer: None,
        condition: None,
        restrictions: vec![],
        effects: vec![Effect::CantAttackOrBlock {
            to: EffectTo::EnchantedCreature,
        }],
        resolution: crate::ir::ResolutionKind::StaticContinuous,
    };
    let ctx = EmitCtx::default();
    assert_eq!(
        emit_ability(&a, &ctx).as_deref(),
        Some("Enchanted creature can't attack or block.")
    );
}

#[test]
fn emits_sacrifice_self_creature() {
    let types = vec!["creature".into()];
    let ctx = EmitCtx {
        source_types: &types,
        source_supertypes: &[],
        source_subtypes: &[],
        source_name: None,
        grammatical_gender: None,
    };
    assert_eq!(
        emit_effect(&Effect::SacrificeSelf, &ctx).as_deref(),
        Some("sacrifice this creature")
    );
}

#[test]
fn emits_dies_create() {
    let types = vec!["creature".into()];
    let ctx = EmitCtx {
        source_types: &types,
        source_supertypes: &[],
        source_subtypes: &[],
        source_name: None,
        grammatical_gender: None,
    };
    let a = Ability::TriggeredAbility {
        name: None,
        when: Some(TriggerPred::when(Event::Dies {
            who: EventSubject::source(),
        })),
        condition: None,
        restrictions: vec![],
        effects: vec![Effect::CreateToken {
            quantity: Some(Quantity::Fixed { amount: 1 }),
            token_blueprint: Some(Box::new(AsPermanent::token(
                ObjectState {
                    name: "Villain".into(),
                    supertypes: vec![],
                    types: vec!["creature".into()],
                    subtypes: vec!["Villain".into()],
                    power: Some("2".into()),
                    toughness: Some("1".into()),
                    loyalty: None,
                    defense: None,
                    colors: Some(vec!["B".into()]),
                    keywords: vec!["menace".into()],
                    grammatical_gender: None,
                },
                vec![Ability::keyword("menace")],
            ))),
        }],
        modal: None,
        limits: None,
        resolution: crate::ir::ResolutionKind::UsesStack,
    };
    assert_eq!(
        emit_ability(&a, &ctx).as_deref(),
        Some("When this creature dies, create a 2/1 black Villain creature token with menace.")
    );
}

#[test]
fn emits_equip_and_enters_tapped() {
    let ctx = EmitCtx::default();
    let equip = Ability::ActivatedAbility {
        name: None,
        costs: Some(CostCombo::mana("{2}")),
        effects: Some(vec![Effect::Attach {
            to: "target_creature_you_control".into(),
        }]),
        tags: Some(vec!["equip".into()]),
        limits: None,
        activation: None,
        activate_reduction: None,
        resolution: crate::ir::ResolutionKind::UsesStack,
    };
    assert_eq!(emit_ability(&equip, &ctx).as_deref(), Some("Equip {2}"));

    let types = vec!["land".into()];
    let land_ctx = EmitCtx {
        source_types: &types,
        source_supertypes: &[],
        source_subtypes: &[],
        source_name: None,
        grammatical_gender: None,
    };
    let tapped = Ability::enters_tapped_replacement();
    assert_eq!(
        emit_ability(&tapped, &land_ctx).as_deref(),
        Some("This land enters tapped.")
    );
}

#[test]
fn does_not_emit_replacement_with_choices() {
    let ability = Ability::ReplacementEffect {
        when: ReplacementEvent::enters_source(),
        choices: vec![crate::ir::ReplacementChoice::Color],
        effects: vec![Effect::EntersTapped],
        resolution: crate::ir::ResolutionKind::StaticContinuous,
    };

    assert_eq!(emit_ability(&ability, &EmitCtx::default()), None);
}

#[test]
fn does_not_emit_unknown_replacement_event() {
    let ability = Ability::ReplacementEffect {
        when: ReplacementEvent::Unknown,
        choices: vec![],
        effects: vec![Effect::EntersTapped],
        resolution: crate::ir::ResolutionKind::StaticContinuous,
    };

    assert_eq!(emit_ability(&ability, &EmitCtx::default()), None);
}

#[test]
fn does_not_emit_replacement_for_non_source_subject() {
    let ability = Ability::ReplacementEffect {
        when: ReplacementEvent::EntersBattlefield {
            who: EventSubject::you(),
        },
        choices: vec![],
        effects: vec![Effect::EntersTapped],
        resolution: crate::ir::ResolutionKind::StaticContinuous,
    };

    assert_eq!(emit_ability(&ability, &EmitCtx::default()), None);
}

#[test]
fn emits_typed_enters_with_counter_replacement() {
    let types = vec!["creature".into()];
    let ctx = EmitCtx {
        source_types: &types,
        source_supertypes: &[],
        source_subtypes: &[],
        source_name: Some("Captain America, First Avenger"),
        grammatical_gender: None,
    };
    let ability = Ability::enters_with_counters_replacement("shield", ObjectRef::Source, 1);

    assert_eq!(
        emit_ability(&ability, &ctx).as_deref(),
        Some("Captain America enters with a shield counter on him.")
    );
}

#[test]
fn emits_landfall_put_counters_and() {
    let types = vec!["enchantment".into()];
    let ctx = EmitCtx {
        source_types: &types,
        source_supertypes: &[],
        source_subtypes: &["Plan".into()],
        source_name: None,
        grammatical_gender: None,
    };
    let a = Ability::TriggeredAbility {
        name: Some("Landfall".into()),
        when: Some(TriggerPred::filtered_enters(ObjectFilter {
            characteristics: crate::ir::Characteristics {
                types: vec!["land".into()],
                ..Default::default()
            },
            context: crate::ir::MatchContext {
                controller: Some(crate::ir::ControllerRef::You),
                ..Default::default()
            },
            ..Default::default()
        })),
        effects: vec![
            Effect::put_n_counters("+1/+1", ObjectRef::target_creature_you_control(), 1),
            Effect::put_n_counters("plan", ObjectRef::source(), 1),
        ],
        condition: None,
        restrictions: vec![],
        modal: None,
        limits: None,
        resolution: crate::ir::ResolutionKind::UsesStack,
    };
    assert_eq!(
        emit_ability(&a, &ctx).as_deref(),
        Some(
            "Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature you control and a plan counter on this enchantment."
        )
    );
}

#[test]
fn emits_creatures_become_tapped_draw_discard_put() {
    let types = vec!["enchantment".into()];
    let ctx = EmitCtx {
        source_types: &types,
        source_supertypes: &[],
        source_subtypes: &["Plan".into()],
        source_name: None,
        grammatical_gender: None,
    };
    let a = Ability::TriggeredAbility {
        name: None,
        when: Some(TriggerPred::whenever(Event::BecomesTapped {
            who: EventSubject::filter(ObjectFilter {
                characteristics: crate::ir::Characteristics {
                    types: vec!["creature".into()],
                    ..Default::default()
                },
                context: crate::ir::MatchContext {
                    controller: Some(crate::ir::ControllerRef::You),
                    ..Default::default()
                },
                selection: crate::ir::Selection {
                    quantity: Some(crate::ir::QuantitySpec::OneOrMore),
                    ..Default::default()
                },
                ..Default::default()
            }),
            reason: None,
        })),
        effects: vec![
            Effect::draw_cards(1),
            Effect::Discard {
                amount: 1,
                your_hand: false,
                who: None,
            },
            Effect::put_n_counters("plan", ObjectRef::source(), 1),
        ],
        condition: None,
        restrictions: vec![],
        modal: None,
        limits: None,
        resolution: crate::ir::ResolutionKind::UsesStack,
    };
    assert_eq!(
        emit_ability(&a, &ctx).as_deref(),
        Some(
            "Whenever one or more creatures you control become tapped, draw a card, then discard a card and put a plan counter on this enchantment."
        )
    );
}

#[test]
fn emits_parametric_villain_etb() {
    let ctx = EmitCtx::default();
    let when = TriggerPred::filtered_enters(ObjectFilter {
        characteristics: crate::ir::Characteristics {
            subtypes: vec!["Villain".into()],
            ..Default::default()
        },
        context: crate::ir::MatchContext {
            controller: Some(crate::ir::ControllerRef::You),
            another: true,
            ..Default::default()
        },
        ..Default::default()
    });
    assert_eq!(
        emit_trigger_event(&when, &ctx).as_deref(),
        Some("Whenever another Villain you control enters, ")
    );
}

#[test]
fn emits_parametric_put_counter() {
    let ctx = EmitCtx::default();
    let when = TriggerPred::put_counter(
        "+1/+1",
        ObjectFilter {
            characteristics: crate::ir::Characteristics {
                types: vec!["creature".into()],
                ..Default::default()
            },
            context: crate::ir::MatchContext {
                another: true,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    assert_eq!(
        emit_trigger_event(&when, &ctx).as_deref(),
        Some("Whenever you put a +1/+1 counter on another creature, ")
    );
}

#[test]
fn emits_cast_spell_targeting_creature_you_control() {
    let ctx = EmitCtx::default();
    let when = TriggerPred::cast_spell_targeting(
        ObjectFilter::default(),
        ObjectFilter {
            characteristics: crate::ir::Characteristics {
                types: vec!["creature".into()],
                ..Default::default()
            },
            context: crate::ir::MatchContext {
                controller: Some(crate::ir::ControllerRef::You),
                ..Default::default()
            },
            ..Default::default()
        },
    );
    assert_eq!(
        emit_trigger_event(&when, &ctx).as_deref(),
        Some("Whenever you cast a spell that targets a creature you control, ")
    );
}

#[test]
fn emits_instant_sorcery_targeting_artifact_or_land() {
    let ctx = EmitCtx::default();
    let when = TriggerPred::cast_spell_targeting(
        ObjectFilter {
            characteristics: crate::ir::Characteristics {
                types: vec!["instant".into(), "sorcery".into()],
                ..Default::default()
            },
            ..Default::default()
        },
        ObjectFilter {
            characteristics: crate::ir::Characteristics {
                types: vec!["artifact".into(), "land".into()],
                ..Default::default()
            },
            ..Default::default()
        },
    );
    assert_eq!(
        emit_trigger_event(&when, &ctx).as_deref(),
        Some("Whenever you cast an instant or sorcery spell that targets an artifact or land, ")
    );
}

#[test]
fn emits_source_from_graveyard_as_this_card() {
    let e = Effect::ReturnToHand {
        what: ObjectRef::Source,
        from: Zone::Graveyard,
    };
    assert_eq!(
        emit_effect(&e, &EmitCtx::default()).as_deref(),
        Some("return this card from your graveyard to your hand")
    );
}

#[test]
fn emits_target_player_draws_four() {
    let e = Effect::DrawCards {
        amount: 4,
        quantity: None,
        who: Some(crate::ir::Recipient::TargetPlayer),
    };
    assert_eq!(
        emit_effect(&e, &EmitCtx::default()).as_deref(),
        Some("target player draws four cards")
    );
}

#[test]
fn emit_draw_for_each_discarded() {
    let e = Effect::DrawCards {
        amount: 1,
        quantity: Some(Quantity::ForEach {
            count: Count::DiscardedThisTurn,
        }),
        who: None,
    };
    assert_eq!(
        emit_effect(&e, &EmitCtx::default()).as_deref(),
        Some("draw a card for each card you've discarded this turn")
    );
}

#[test]
fn emits_source_as_her_when_feminine() {
    let ctx = EmitCtx {
        source_types: &["creature".into()],
        source_supertypes: &[],
        source_subtypes: &[],
        source_name: Some("Agent Maria Hill"),
        grammatical_gender: Some(GrammaticalGender::Feminine),
    };
    assert_eq!(
        emit_object_ref(&ObjectRef::Source, &ctx).as_deref(),
        Some("her")
    );
}

#[test]
fn emits_source_as_him_when_masculine() {
    let ctx = EmitCtx {
        source_types: &["creature".into()],
        source_supertypes: &[],
        source_subtypes: &[],
        source_name: Some("Iron Fist"),
        grammatical_gender: Some(GrammaticalGender::Masculine),
    };
    assert_eq!(
        emit_object_ref(&ObjectRef::Source, &ctx).as_deref(),
        Some("him")
    );
}

#[test]
fn emits_source_as_it_when_neuter() {
    let ctx = EmitCtx {
        source_types: &["creature".into()],
        source_supertypes: &[],
        source_subtypes: &[],
        source_name: Some("HYDRA Assault Robot"),
        grammatical_gender: Some(GrammaticalGender::Neuter),
    };
    assert_eq!(
        emit_object_ref(&ObjectRef::Source, &ctx).as_deref(),
        Some("it")
    );
}

#[test]
fn emits_source_as_name_when_legendary_no_gender() {
    let ctx = EmitCtx {
        source_types: &["creature".into()],
        source_supertypes: &["Legendary".into()],
        source_subtypes: &["Cat".into(), "Human".into(), "Hero".into()],
        source_name: Some("Tigra, Feline Fury"),
        grammatical_gender: None,
    };
    assert_eq!(
        emit_object_ref(&ObjectRef::Source, &ctx).as_deref(),
        Some("Tigra")
    );
}

#[test]
fn emits_source_as_this_creature_when_nonlegendary_no_gender() {
    let ctx = EmitCtx {
        source_types: &["artifact".into(), "creature".into()],
        source_supertypes: &[],
        source_subtypes: &["Robot".into(), "Villain".into()],
        source_name: Some("HYDRA Assault Robot"),
        grammatical_gender: None,
    };
    assert_eq!(
        emit_object_ref(&ObjectRef::Source, &ctx).as_deref(),
        Some("this creature")
    );
}

#[test]
fn emits_source_as_this_enchantment_when_enchantment_types() {
    let ctx = EmitCtx {
        source_types: &["enchantment".into()],
        source_supertypes: &[],
        source_subtypes: &[],
        source_name: Some("Alien Invasion"),
        grammatical_gender: None,
    };
    assert_eq!(
        emit_object_ref(&ObjectRef::Source, &ctx).as_deref(),
        Some("this enchantment")
    );
}

#[test]
fn emits_source_as_this_saga_when_saga_subtype() {
    let ctx = EmitCtx {
        source_types: &["enchantment".into()],
        source_supertypes: &[],
        source_subtypes: &["Saga".into()],
        source_name: Some("Avengers: Under Siege"),
        grammatical_gender: None,
    };
    assert_eq!(
        emit_object_ref(&ObjectRef::Source, &ctx).as_deref(),
        Some("this Saga")
    );
}

#[test]
fn emits_source_as_it_when_gender_and_name_none() {
    let ctx = EmitCtx {
        source_types: &[],
        source_supertypes: &[],
        source_subtypes: &[],
        source_name: None,
        grammatical_gender: None,
    };
    assert_eq!(
        emit_object_ref(&ObjectRef::Source, &ctx).as_deref(),
        Some("it")
    );
}

#[test]
fn source_possessive_follows_gender() {
    let types = vec!["creature".into()];
    let feminine = EmitCtx {
        source_types: &types,
        source_supertypes: &[],
        source_subtypes: &[],
        source_name: Some("Agent Maria Hill"),
        grammatical_gender: Some(GrammaticalGender::Feminine),
    };
    let masculine = EmitCtx {
        source_types: &types,
        source_supertypes: &[],
        source_subtypes: &[],
        source_name: Some("Iron Fist"),
        grammatical_gender: Some(GrammaticalGender::Masculine),
    };
    let none = EmitCtx {
        source_types: &types,
        source_supertypes: &[],
        source_subtypes: &[],
        source_name: None,
        grammatical_gender: None,
    };
    assert_eq!(super::util::source_possessive(&feminine), "her");
    assert_eq!(super::util::source_possessive(&masculine), "his");
    assert_eq!(super::util::source_possessive(&none), "its");
}

#[test]
fn emits_where_x_is_her_power() {
    let types = vec!["creature".into()];
    let ctx = EmitCtx {
        source_types: &types,
        source_supertypes: &[],
        source_subtypes: &[],
        source_name: Some("Agent Maria Hill"),
        grammatical_gender: Some(GrammaticalGender::Feminine),
    };
    let e = Effect::Pump {
        power: PumpAxis::X { sign: 1 },
        toughness: PumpAxis::Fixed { n: 0 },
        on: ObjectRef::Target {
            filter: crate::np::parse("target creature"),
        },
        x: Some(XDef::Characteristic {
            of: ObjectRef::Source,
            which: CharacteristicKey::Power,
        }),
        duration: Some(Span::until_end_of_turn()),
    };
    assert_eq!(
        emit_effect(&e, &ctx).as_deref(),
        Some("target creature gets +X/+0 until end of turn, where X is her power")
    );
}

fn emit_ctx() -> EmitCtx<'static> {
    EmitCtx {
        source_types: &[],
        source_supertypes: &[],
        source_subtypes: &[],
        source_name: None,
        grammatical_gender: None,
    }
}

fn minimal_emit_ctx() -> EmitCtx<'static> {
    emit_ctx()
}

#[test]
fn emit_mana_tap_discard_prefix() {
    let c = CostCombo::all(vec![
        CostCombo::mana("{2}"),
        CostCombo::tap(),
        CostCombo::atom(CostAtom::Discard {
            filter: ObjectMatch {
                kind: ObjectKind::Card,
                ..Default::default()
            },
        }),
    ]);
    assert_eq!(
        activation_prefix(&c, &minimal_emit_ctx()),
        "{2}, {T}, Discard a card: "
    );
}

#[test]
fn emits_same_as_that_card() {
    let r = ObjectRef::SameAs {
        role: DiscourseRole::ExiledByEffect,
        filter: ObjectMatch {
            kind: ObjectKind::Card,
            ..ObjectMatch::default()
        },
    };
    assert_eq!(
        emit_object_ref(&r, &emit_ctx()).as_deref(),
        Some("that card")
    );
}

#[test]
fn emits_same_as_that_creature() {
    let r = ObjectRef::SameAs {
        role: DiscourseRole::EventSubject,
        filter: ObjectMatch {
            characteristics: crate::ir::Characteristics {
                types: vec!["creature".into()],
                ..Default::default()
            },
            ..ObjectMatch::default()
        },
    };
    assert_eq!(
        emit_object_ref(&r, &emit_ctx()).as_deref(),
        Some("that creature")
    );
}

#[test]
fn emits_same_as_those_creatures() {
    let r = ObjectRef::SameAs {
        role: DiscourseRole::TargetedBySpell,
        filter: ObjectMatch {
            characteristics: crate::ir::Characteristics {
                types: vec!["creature".into()],
                ..Default::default()
            },
            context: crate::ir::MatchContext {
                bare_plural: true,
                ..Default::default()
            },
            ..ObjectMatch::default()
        },
    };
    assert_eq!(
        emit_object_ref(&r, &emit_ctx()).as_deref(),
        Some("those creatures")
    );
}

#[test]
fn emits_same_as_the_exiled_card() {
    let r = ObjectRef::SameAs {
        role: DiscourseRole::ExiledByEffect,
        filter: ObjectMatch {
            kind: ObjectKind::Card,
            zone: Some(Zone::Exile),
            ..ObjectMatch::default()
        },
    };
    assert_eq!(
        emit_object_ref(&r, &emit_ctx()).as_deref(),
        Some("the exiled card")
    );
}

#[test]
fn emits_same_as_empty_filter_as_it() {
    let r = ObjectRef::SameAs {
        role: DiscourseRole::EventSubject,
        filter: ObjectMatch::default(),
    };
    assert_eq!(emit_object_ref(&r, &emit_ctx()).as_deref(), Some("it"));
}

#[test]
fn emits_created_by_effect_creature_as_it() {
    let r = ObjectRef::SameAs {
        role: DiscourseRole::CreatedByEffect,
        filter: ObjectMatch {
            characteristics: crate::ir::Characteristics {
                types: vec!["creature".into()],
                ..Default::default()
            },
            ..ObjectMatch::default()
        },
    };
    assert_eq!(emit_object_ref(&r, &emit_ctx()).as_deref(), Some("it"));
}

#[test]
fn emit_may_or_sacrifice_discard() {
    let effect = Effect::May {
        action: Some(ActionCombo(CostCombo::or(vec![
            CostCombo::atom(CostAtom::Sacrifice {
                filter: ObjectMatch {
                    characteristics: crate::ir::Characteristics {
                        types: vec!["artifact".into()],
                        ..Default::default()
                    },
                    ..Default::default()
                },
            }),
            CostCombo::atom(CostAtom::Discard {
                filter: ObjectMatch {
                    kind: ObjectKind::Card,
                    characteristics: crate::ir::Characteristics {
                        not_types: vec!["land".into()],
                        ..Default::default()
                    },
                    ..Default::default()
                },
            }),
        ]))),
        effects: None,
    };

    let text = emit_effect(&effect, &emit_ctx()).unwrap();
    assert!(text.contains("you may sacrifice"));
    assert!(text.contains("or discard"));
}

#[test]
fn join_may_delayed_trigger_when_you_do() {
    let effects = vec![
        Effect::May {
            action: Some(ActionCombo(CostCombo::mana("{2}"))),
            effects: None,
        },
        Effect::DelayedTrigger {
            when: TriggerPred::when_you_did_preceding_may(),
            effects: vec![Effect::Damage {
                amount: 2,
                x: None,
                targets: vec![],
                recipients: vec![crate::ir::Recipient::You],
                dealer: Some(ObjectRef::Source),
            }],
        },
    ];
    let ctx = EmitCtx {
        source_name: Some("Test Source"),
        ..emit_ctx()
    };

    assert!(emit_effects_sentence(&effects, &ctx)
        .unwrap()
        .contains("When you do"));
}

#[test]
fn emit_delayed_return_includes_end_step_clause() {
    let effect = Effect::DelayedTrigger {
        when: TriggerPred::at(crate::ir::Instant::next_end_step()),
        effects: vec![Effect::ReturnToBattlefield {
            what: ObjectRef::that_card(),
            tapped: false,
        }],
    };

    assert_eq!(
        emit_effect(&effect, &emit_ctx()).as_deref(),
        Some(
            "return that card to the battlefield under its owner's control at the beginning of the next end step"
        )
    );
}

#[test]
fn join_exile_and_delayed_return_reconstructs_oracle_sentences() {
    let effects = vec![
        Effect::Exile {
            filter: crate::np::parse("target creature"),
            duration: None,
        },
        Effect::DelayedTrigger {
            when: TriggerPred::at(crate::ir::Instant::next_end_step()),
            effects: vec![Effect::ReturnToBattlefield {
                what: ObjectRef::that_card(),
                tapped: false,
            }],
        },
    ];

    assert_eq!(
        emit_effects_sentence(&effects, &emit_ctx()).as_deref(),
        Some(
            "Exile target creature. Return that card to the battlefield under its owner's control at the beginning of the next end step."
        )
    );
}

#[test]
fn join_may_conditional_if_you_do() {
    let effects = vec![
        Effect::May {
            action: Some(ActionCombo(CostCombo::mana("{2}"))),
            effects: None,
        },
        Effect::Conditional {
            condition: Condition::atom(CondPred::DidPrecedingMay),
            effects: vec![Effect::draw_cards(1)],
        },
    ];

    assert!(emit_effects_sentence(&effects, &emit_ctx())
        .unwrap()
        .contains("If you do"));
}

#[test]
fn emit_if_you_control_preserves_control_filter() {
    let effects = crate::compile::parse_effect_text("If you control another Hero, you gain 2 life");

    let text = emit_effects_sentence(&effects, &emit_ctx()).expect("conditional should emit");
    assert!(
        text.to_ascii_lowercase().contains("control another hero"),
        "{text}"
    );
}

#[test]
fn greatest_mana_value_x_damage_emits() {
    let fx = crate::compile::parse_effect_text(
        "This Saga deals X damage to any target, where X is the greatest mana value among artifacts you control",
    );
    let text = emit_effect(&fx[0], &EmitCtx::default()).expect("emit");
    assert!(text.contains("deals X damage to any target"));
    assert!(text.contains("greatest mana value among artifacts you control"));
}

#[test]
fn emits_abilities_cost_less_hulk_static() {
    let fx = crate::compile::parse_effect_text(
        "Power-up abilities of other creatures you control cost {3} less to activate.",
    );
    let text = emit_effect(&fx[0], &EmitCtx::default()).expect("emit");
    assert!(text.contains("cost {3} less to activate"));
    assert!(text.contains("other creatures you control"));
}

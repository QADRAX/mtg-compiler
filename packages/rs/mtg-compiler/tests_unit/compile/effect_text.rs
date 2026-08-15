use super::*;

#[test]
fn types_create_and_draw() {
    let fx = parse_effect_text("Create a 1/1 white Soldier creature token.");
    assert!(matches!(fx[0], Effect::CreateToken { .. }));
    let fx = parse_effect_text("Draw a card");
    assert!(matches!(fx[0], Effect::DrawCards { amount: 1 }));
}

#[test]
fn create_custom_villain_with_menace() {
    use crate::ir::Quantity;
    let fx = parse_effect_text(
        "Create two 2/1 black Villain creature tokens with menace",
    );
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
    let fx = parse_effect_text(
        "Create a Treasure token for each Villain you control",
    );
    match &fx[0] {
        Effect::CreateToken {
            quantity: Some(Quantity::ForEach {
                count: Count::Objects { filter },
            }),
            token_blueprint: Some(bp),
            ..
        } => {
            assert_eq!(bp.predefined.as_deref(), Some("treasure"));
            assert_eq!(filter.subtypes, ["Villain"]);
            assert_eq!(filter.controller.as_deref(), Some("you"));
            assert_eq!(filter.types, ["creature"]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn create_choice_stays_opaque() {
    let fx = parse_effect_text("Create a Food token or a Treasure token");
    match &fx[0] {
        Effect::CreateToken {
            token_blueprint: None,
            quantity: None,
            ..
        } => {}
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
                    assert_eq!(filter.types, ["creature"]);
                    assert_eq!(filter.not_subtypes, ["Villain"]);
                }
            }
            match &recipients[1] {
                Recipient::Each { filter } => {
                    assert_eq!(filter.players.as_deref(), Some("opponents"));
                }
            }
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
fn opaque_becomes_clause() {
    let fx = parse_effect_text(
        "until your next turn, Absorbing Man becomes a copy of up to one target artifact",
    );
    assert!(matches!(fx[0], Effect::Clause { .. }));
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
            on: ObjectRef::It,
            quantity:
                Quantity::ForEach {
                    count:
                        Count::Counters {
                            counter: c,
                            on: ObjectRef::This,
                        },
                },
        } => {
            assert_eq!(counter, "+1/+1");
            assert_eq!(c, "invasion");
        }
        other => panic!("{other:?}"),
    }
    match &fx[2] {
        Effect::PutCounters {
            counter,
            on: ObjectRef::This,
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
    match &fx[0] {
        Effect::CreateToken {
            token_blueprint: None,
            ..
        } => {}
        other => panic!("{other:?}"),
    }
}

#[test]
fn discard_a_card() {
    let fx = parse_effect_text("Discard a card");
    assert!(matches!(
        fx[0],
        Effect::Discard {
            amount: 1,
            your_hand: false
        }
    ));
}

#[test]
fn discard_your_hand() {
    let fx = parse_effect_text("Discard your hand.");
    assert!(matches!(fx[0], Effect::Discard { your_hand: true, .. }));
}

#[test]
fn sacrifice_a_creature() {
    let fx = parse_effect_text("Sacrifice a creature");
    assert!(matches!(
        &fx[0],
        Effect::Sacrifice { filter } if filter == "a creature"
    ));
}

#[test]
fn return_creature_from_gy() {
    let fx = parse_effect_text(
        "Return target creature card from your graveyard to your hand",
    );
    assert!(matches!(
        &fx[0],
        Effect::ReturnToHand { filter, from }
            if filter == "target creature card" && from == "graveyard"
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

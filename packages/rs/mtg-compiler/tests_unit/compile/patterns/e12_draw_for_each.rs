#![cfg(test)]

use crate::ir::{Ability, CondPred, Condition, Count, Effect, Quantity, Recipient};

#[test]
fn armor_wars_chapter_i_draw_for_each_if_you_do() {
    let text = "You may draw a card for each artifact you control. If you do, each opponent draws a card.";
    let fx = crate::compile::parse_effect_text(text);
    assert_eq!(fx.len(), 2);
    let Effect::May {
        action: None,
        effects: Some(may_fx),
    } = &fx[0]
    else {
        panic!("{:?}", fx[0]);
    };
    let Effect::DrawCards {
        amount: 1,
        quantity: Some(Quantity::ForEach {
            count: Count::Objects { filter },
        }),
        who: None,
    } = &may_fx[0]
    else {
        panic!("{:?}", may_fx);
    };
    assert_eq!(filter.characteristics.types, ["artifact"]);
    assert_eq!(filter.context.controller, Some(crate::ir::ControllerRef::You));

    let Effect::Conditional {
        condition,
        effects: payoff,
    } = &fx[1]
    else {
        panic!("{:?}", fx[1]);
    };
    assert!(matches!(
        condition,
        Condition::Atom {
            pred: CondPred::DidPrecedingMay,
        }
    ));
    assert!(matches!(
        &payoff[0],
        Effect::DrawCards {
            amount: 1,
            who: Some(Recipient::EachOpponent),
            ..
        }
    ));
}

#[test]
fn emits_armor_wars_chapter_i() {
    use crate::decompile::{emit_ability, EmitCtx};

    let fx = crate::compile::parse_effect_text(
        "You may draw a card for each artifact you control. If you do, each opponent draws a card.",
    );
    let types = vec!["enchantment".into()];
    let ctx = EmitCtx {
        source_types: &types,
        source_supertypes: &[],
        source_subtypes: &[],
        source_name: Some("Armor Wars"),
        grammatical_gender: None,
    };
    let text = emit_ability(
        &Ability::SagaChapter {
            chapter: 1,
            effects: fx,
        },
        &ctx,
    )
    .unwrap();
    assert_eq!(
        text,
        "I — You may draw a card for each artifact you control. If you do, each opponent draws a card."
    );
}

#[test]
fn armor_wars_chapter_i_saga_is_typed() {
    use crate::oracle::CardOracle;
    use std::fs;
    use std::path::PathBuf;

    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/cards/sets/msh/armor-wars/oracle.json");
    let card: CardOracle = serde_json::from_str(
        &fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display())),
    )
    .unwrap();
    let compiled = crate::compile(&card).unwrap();
    let chapter_i = compiled
        .graph
        .play_lines
        .iter()
        .flat_map(|pl| pl.ability_slice().iter())
        .find_map(|a| match a {
            Ability::SagaChapter {
                chapter: 1,
                effects,
            } => Some(effects.as_slice()),
            _ => None,
        })
        .expect("typed chapter I");
    assert_eq!(chapter_i.len(), 2);
    assert!(!chapter_i.iter().any(|e| matches!(e, Effect::Unknown)));
}

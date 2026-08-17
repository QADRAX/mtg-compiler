use super::*;
use crate::ir::{Effect, ObjectRef};
use crate::oracle::CardOracle;
use std::fs;
use std::path::PathBuf;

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
fn saga_chapter_this_saga_damage_is_typed() {
    let card = load_msh("avengers-under-siege");
    let pctx = PatternCtx { card: &card };
    let text = "II — This Saga deals 2 damage to each non-Villain creature and each opponent.";
    let m = try_parse(text, text, &pctx).expect("saga chapter");
    match &m.abilities[0] {
        Ability::SagaChapter {
            chapter: 2,
            effects,
        } => {
            assert!(
                matches!(
                    &effects[0],
                    Effect::Damage {
                        amount: 2,
                        dealer: Some(ObjectRef::Source),
                        ..
                    }
                ),
                "{effects:?}"
            );
            assert!(!effects.iter().any(|e| matches!(e, Effect::Unknown)));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn origin_iii_put_counter_on_each_is_typed() {
    let card = CardOracle {
        oracle_key: "Origin of the Avengers".into(),
        name: "Origin of the Avengers".into(),
        mana_cost: Some("{1}{W}".into()),
        cmc: Some(2.0),
        type_line: Some("Enchantment — Saga".into()),
        oracle_text: None,
        colors: Some(vec!["W".into()]),
        color_identity: vec!["W".into()],
        keywords: vec!["Scry".into()],
        power: None,
        toughness: None,
        loyalty: None,
        defense: None,
        layout: "saga".into(),
        faces: None,
    };
    let pctx = PatternCtx { card: &card };
    let text = "III — Put a +1/+1 counter on each creature you control.";
    let m = try_parse(text, text, &pctx).expect("saga chapter");
    match &m.abilities[0] {
        Ability::SagaChapter {
            chapter: 3,
            effects,
        } => match &effects[..] {
            [Effect::PutCounters {
                counter,
                on: ObjectRef::Filter { filter },
                ..
            }] => {
                assert_eq!(counter, "+1/+1");
                assert!(filter.context.each);
            }
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

#[test]
fn avengers_under_siege_closes() {
    assert_closes("avengers-under-siege");
}

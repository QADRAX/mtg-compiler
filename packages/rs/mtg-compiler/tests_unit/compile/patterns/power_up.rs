use super::*;
use crate::ir::{Ability, Effect, ObjectKind, ObjectRef};
use crate::oracle::CardOracle;
use std::fs;
use std::path::PathBuf;

fn named(name: &str) -> CardOracle {
    CardOracle {
        oracle_key: name.into(),
        name: name.into(),
        mana_cost: None,
        cmc: Some(4.0),
        type_line: Some("Legendary Creature — Gamma Villain".into()),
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
fn power_up_put_counter_on_name_then_fights() {
    let card = named("Abomination, Terrifying Titan");
    let pctx = PatternCtx { card: &card };
    let text = "Power-up — {5}{R/G}{R/G}: Put a +1/+1 counter on Abomination. He fights up to one target creature an opponent controls.";
    let m = try_parse(text, text, &pctx).expect("power_up");
    match &m.abilities[0] {
        Ability::ActivatedAbility {
            effects: Some(fx),
            limits,
            tags,
            ..
        } => {
            assert_eq!(limits.as_ref().and_then(|l| l.power_up), Some(true));
            assert!(tags
                .as_ref()
                .is_some_and(|t| t.iter().any(|x| x == "power_up")));
            assert!(fx.iter().any(|e| matches!(e, Effect::PutCounters { .. })));
            assert!(fx.iter().any(|e| matches!(e, Effect::Fight { .. })));
            assert!(!fx.iter().any(|e| matches!(e, Effect::Unknown { .. })));
            let Effect::PutCounters { on, .. } = &fx[0] else {
                panic!("expected PutCounters first, got {:?}", fx[0]);
            };
            assert!(
                matches!(on, ObjectRef::Source)
                    || matches!(
                        on,
                        ObjectRef::Filter {
                            filter
                        } if filter.kind == ObjectKind::Source
                    ),
                "named host should map to Source, got {on:?}"
            );
            let Effect::Fight { subject, .. } = &fx[1] else {
                panic!("expected Fight second, got {:?}", fx[1]);
            };
            assert!(
                matches!(subject, Some(ObjectRef::Source)),
                "He fights should map subject to Source, got {subject:?}"
            );
        }
        other => panic!("{other:?}"),
    }
}

fn is_named_source(on: &ObjectRef) -> bool {
    matches!(on, ObjectRef::Source)
        || matches!(
            on,
            ObjectRef::Filter {
                filter
            } if filter.kind == ObjectKind::Source
        )
}

fn power_up_effects<'a>(m: &'a PatternMatch) -> &'a [Effect] {
    match &m.abilities[0] {
        Ability::ActivatedAbility {
            effects: Some(fx),
            limits,
            tags,
            ..
        } => {
            assert_eq!(limits.as_ref().and_then(|l| l.power_up), Some(true));
            assert!(tags
                .as_ref()
                .is_some_and(|t| t.iter().any(|x| x == "power_up")));
            assert!(!fx.iter().any(|e| matches!(e, Effect::Unknown { .. })));
            fx
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn power_up_put_plus_one_and_indestructible_counter_on_name() {
    let card = named("Captain Marvel, Earth's Protector");
    let pctx = PatternCtx { card: &card };
    let text = "Power-up — {5}{W}{W}: Put a +1/+1 counter and an indestructible counter on Captain Marvel.";
    let m = try_parse(text, text, &pctx).expect("power_up");
    let fx = power_up_effects(&m);
    assert_eq!(fx.len(), 2, "{fx:?}");
    match &fx[0] {
        Effect::PutCounters {
            counter,
            on,
            quantity: crate::ir::Quantity::Fixed { amount: 1 },
        } => {
            assert_eq!(counter, "+1/+1");
            assert!(is_named_source(on), "{on:?}");
        }
        other => panic!("{other:?}"),
    }
    match &fx[1] {
        Effect::PutCounters {
            counter,
            on,
            quantity: crate::ir::Quantity::Fixed { amount: 1 },
        } => {
            assert_eq!(counter, "indestructible");
            assert!(is_named_source(on), "{on:?}");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn power_up_put_counter_on_name_then_gains_keywords() {
    let card = named("Hercules, Prince of Power");
    let pctx = PatternCtx { card: &card };
    let text = "Power-up — {4}{G}: Put a +1/+1 counter on Hercules. He gains vigilance, indestructible, and haste until end of turn.";
    let m = try_parse(text, text, &pctx).expect("power_up");
    let fx = power_up_effects(&m);
    assert!(fx.iter().any(|e| matches!(e, Effect::PutCounters { .. })));
    let grants: Vec<_> = fx
        .iter()
        .filter_map(|e| match e {
            Effect::GrantKeyword { keyword, to } => Some((keyword.as_str(), to)),
            _ => None,
        })
        .collect();
    assert_eq!(
        grants.iter().map(|(k, _)| *k).collect::<Vec<_>>(),
        ["vigilance", "indestructible", "haste"]
    );
    for (_, to) in grants {
        assert!(
            matches!(
                to,
                crate::ir::EffectTo::Ref {
                    what: ObjectRef::Source
                }
            ),
            "{to:?}"
        );
    }
}

#[test]
fn power_up_destroy_then_put_counter_on_name() {
    let card = named("She-Hulk, Jade Defender");
    let pctx = PatternCtx { card: &card };
    let text = "Power-up — {4}{G}{G}: Destroy up to one target artifact or enchantment. Put a +1/+1 counter on She-Hulk.";
    let m = try_parse(text, text, &pctx).expect("power_up");
    let fx = power_up_effects(&m);
    assert!(fx.iter().any(|e| matches!(e, Effect::Destroy { .. })));
    let put = fx.iter().find(|e| matches!(e, Effect::PutCounters { .. }));
    match put {
        Some(Effect::PutCounters { on, counter, .. }) => {
            assert_eq!(counter, "+1/+1");
            assert!(is_named_source(on), "{on:?}");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn power_up_put_two_counters_on_this_creature() {
    let card = named("Hulk, Gamma Goliath");
    let pctx = PatternCtx { card: &card };
    let text = "Power-up — {4}{G}{G}: Put two +1/+1 counters on this creature.";
    let m = try_parse(text, text, &pctx).expect("power_up");
    let fx = power_up_effects(&m);
    match &fx[0] {
        Effect::PutCounters {
            counter,
            on: ObjectRef::Source,
            quantity: crate::ir::Quantity::Fixed { amount: 2 },
        } => {
            assert_eq!(counter, "+1/+1");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn power_up_put_counter_and_draw() {
    let card = named("Bold Biochemist");
    let pctx = PatternCtx { card: &card };
    let text = "Power-up — {5}{U}: Put a +1/+1 counter on this creature and draw two cards.";
    let m = try_parse(text, text, &pctx).expect("power_up");
    let fx = power_up_effects(&m);
    assert!(matches!(
        &fx[0],
        Effect::PutCounters {
            on: ObjectRef::Source,
            ..
        }
    ));
    assert!(matches!(fx[1], Effect::DrawCards { amount: 2, .. }));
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
fn abomination_power_up_closes() {
    assert_closes("abomination-terrifying-titan");
}

#[test]
fn captain_marvel_power_up_closes() {
    assert_closes("captain-marvel-earth-s-protector");
}

#[test]
fn hercules_power_up_closes() {
    assert_closes("hercules-prince-of-power");
}

#[test]
fn she_hulk_power_up_closes() {
    assert_closes("she-hulk-jade-defender");
}

#[test]
fn ninja_of_the_hand_power_up_closes() {
    assert_closes("ninja-of-the-hand");
}

#[test]
fn unliving_legionnaire_power_up_closes() {
    assert_closes("unliving-legionnaire");
}

#[test]
fn bold_biochemist_power_up_closes() {
    assert_closes("bold-biochemist");
}

#[test]
fn pet_avengers_power_up_closes() {
    assert_closes("pet-avengers");
}

#[test]
fn ultron_drone_power_up_closes() {
    assert_closes("ultron-drone");
}

#[test]
fn power_up_abilities_cost_less_is_not_activated_frame() {
    let card = named("Hulk, Gamma Goliath");
    let pctx = PatternCtx { card: &card };
    let text = "Power-up abilities of other creatures you control cost {3} less to activate.";
    assert!(
        try_parse(text, text, &pctx).is_none(),
        "ability-cost reduction is not the activated Power-up frame"
    );
}

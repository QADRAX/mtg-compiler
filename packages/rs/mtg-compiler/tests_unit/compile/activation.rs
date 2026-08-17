use super::*;
use crate::compile::patterns::parse_costs;
use crate::decompile::{can_emit_ability, emit_ability, EmitCtx};
use crate::ir::{Ability, CostAtom, CostCombo, Effect, ObjectKind};

#[test]
fn parse_emit_as_sorcery() {
    let a = parse_activate_only("Activate only as a sorcery.").unwrap();
    assert!(matches!(
        a.timing,
        Some(ActivationTiming::AsSpeed {
            speed: Speed::Sorcery
        })
    ));
    assert_eq!(
        emit_activate_only(&a).as_deref(),
        Some("Activate only as a sorcery")
    );
}

#[test]
fn parse_emit_land_or_basic() {
    let text =
        "Activate only if this land entered this turn or if you control a basic land.";
    let a = parse_activate_only(text).unwrap();
    assert!(matches!(a.only_if, Some(Condition::Or { .. })));
    assert_eq!(
        emit_activate_only(&a).as_deref(),
        Some(
            "Activate only if this land entered this turn or if you control a basic land"
        )
    );
}

#[test]
fn parse_baxter_toughness() {
    let a = parse_activate_only(
        "Activate only if you control a creature with toughness 4 or greater.",
    )
    .unwrap();
    assert!(matches!(a.only_if, Some(Condition::Atom { .. })));
    assert_eq!(
        emit_activate_only(&a).as_deref(),
        Some("Activate only if you control a creature with toughness 4 or greater")
    );
}

#[test]
fn parse_during_your_turn_and_once() {
    let a = parse_activate_only("Activate only during your turn and only once each turn.")
        .unwrap();
    assert!(a.timing.is_some());
    assert!(a.frequency.is_some());
    assert_eq!(
        emit_activate_only(&a).as_deref(),
        Some("Activate only during your turn and only once each turn")
    );
}

#[test]
fn emit_restricted_or_mana() {
    let act = parse_activate_only(
        "Activate only if this land entered this turn or if you control a basic land.",
    )
    .unwrap();
    let a = Ability::ActivatedAbility {
        name: None,
        costs: Some(CostCombo::tap()),
        effects: Some(vec![Effect::AddMana {
            mana: "{B} or {R}".into(),
            x: None,
            spend_only: None,
            cant_spend_to: None,
        }]),
        tags: None,
        limits: None,
        activation: Some(act),
        activate_reduction: None,
        resolution: crate::ir::ResolutionKind::ManaAbility,
    };
    let types = vec!["land".into()];
    let ctx = EmitCtx {
        source_types: &types,
        source_supertypes: &[],
        source_subtypes: &[],
        source_name: Some("Dark Fortress"),
        grammatical_gender: None,
    };
    assert!(
        can_emit_ability(&a, &ctx),
        "emit={:?}",
        emit_ability(&a, &ctx)
    );
    assert_eq!(
        emit_ability(&a, &ctx).as_deref(),
        Some(
            "{T}: Add {B} or {R}. Activate only if this land entered this turn or if you control a basic land."
        )
    );
}

#[test]
fn compile_dark_fortress_restricted_mana_typed() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../fixtures/cards/sets/msh/dark-fortress/oracle.json"
    );
    let raw = std::fs::read_to_string(path).unwrap();
    let card: crate::oracle::CardOracle = serde_json::from_str(&raw).unwrap();
    let res = crate::compile(&card).unwrap();
    let abs = res.graph.play_lines[0].ability_slice();
    assert_eq!(abs.len(), 2, "{abs:?}");
    match &abs[1] {
        Ability::ActivatedAbility {
            activation: Some(act),
            effects: Some(fx),
            ..
        } => {
            assert!(matches!(fx[0], Effect::AddMana { .. }));
            assert!(matches!(act.only_if, Some(Condition::Or { .. })));
        }
        other => panic!("expected typed restricted mana: {other:?}"),
    }
}

#[test]
fn parse_bullseye_activation_cost_is_combo() {
    let c = parse_costs("{3}, {T}, Sacrifice an artifact or discard a nonland card").unwrap();
    match c {
        CostCombo::All { parts } => {
            assert_eq!(parts.len(), 3);
            assert!(matches!(parts[2], CostCombo::Or { .. }));
        }
        other => panic!("expected All combo, got {other:?}"),
    }
}

#[test]
fn parse_sacrifice_this_land_is_source() {
    let c = parse_costs("{T}, Sacrifice this land").unwrap();
    match c {
        CostCombo::All { parts } => match &parts[1] {
            CostCombo::Atom {
                atom: CostAtom::Sacrifice { filter },
            } => assert!(matches!(filter.kind, ObjectKind::Source)),
            other => panic!("expected sacrifice this, got {other:?}"),
        },
        other => panic!("expected All combo, got {other:?}"),
    }
}

#[test]
fn parse_pay_life_atom() {
    let c = parse_costs("Pay 2 life").unwrap();
    assert!(matches!(
        c,
        CostCombo::Atom {
            atom: CostAtom::PayLife { amount: 2 }
        }
    ));
}

#[test]
fn parse_unparsed_cost_is_unknown_without_text() {
    let c = parse_costs("Do a backflip").unwrap();
    let v = serde_json::to_value(&c).unwrap();
    assert_eq!(v["kind"], "atom");
    assert_eq!(v["atom"]["kind"], "unknown");
    assert!(v["atom"].get("text").is_none());
}

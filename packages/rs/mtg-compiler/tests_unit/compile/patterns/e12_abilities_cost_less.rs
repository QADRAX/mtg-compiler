#![cfg(test)]

use crate::ir::{ControllerRef, Effect, NumPred};

#[test]
fn hulk_static_abilities_cost_less_is_typed() {
    let fx = crate::compile::parse_effect_text(
        "Power-up abilities of other creatures you control cost {3} less to activate.",
    );
    let Effect::AbilitiesCostLess {
        amount,
        ability_tags,
        other,
        sources,
    } = &fx[0]
    else {
        panic!("{:?}", fx);
    };
    assert_eq!(amount, "{3}");
    assert_eq!(ability_tags.as_slice(), ["power_up"]);
    assert!(*other);
    assert_eq!(sources.characteristics.types, ["creature"]);
    assert_eq!(sources.context.controller, Some(ControllerRef::You));
}

#[test]
fn raft_activated_has_activate_reduction() {
    use crate::compile::patterns::parse_activated_line;
    use crate::ir::{Ability, CondPred, Condition, CostReduction, Effect};

    let text = "{2}, {T}: Tap target creature. This ability costs {1} less to activate if it targets a creature with power 3 or less.";
    let ability = parse_activated_line(text, None).expect("parse activated");
    let Ability::ActivatedAbility {
        effects: Some(fx),
        activate_reduction: Some(CostReduction { amount, condition }),
        ..
    } = ability
    else {
        panic!("expected activated with reduction");
    };
    assert_eq!(amount, "{1}");
    assert!(matches!(&fx[0], Effect::Tap { .. }));
    let Condition::Atom {
        pred: CondPred::Targets { filter },
    } = condition.as_ref().unwrap()
    else {
        panic!("{:?}", condition);
    };
    assert_eq!(filter.characteristics.types, ["creature"]);
    assert_eq!(filter.characteristics.power, Some(NumPred::Lte { n: 3 }));
    assert!(filter.selection.targeted);
}

#[test]
fn raft_security_officer_closes() {
    use crate::honest::closed_ok;
    use crate::oracle::CardOracle;
    use std::fs;
    use std::path::PathBuf;

    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/cards/sets/msh/raft-security-officer/oracle.json");
    let card: CardOracle = serde_json::from_str(
        &fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display())),
    )
    .unwrap();
    let report = closed_ok(&card).unwrap();
    assert!(
        report.ok,
        "reasons={:?} diags={:?}",
        report.reasons,
        report.diagnostics
    );
}

#[test]
fn emits_raft_activate_reduction() {
    use crate::decompile::{emit_ability, EmitCtx};
    use crate::ir::{
        Ability, Characteristics, CondPred, Condition, CostCombo, CostReduction, Effect,
        NumPred, ObjectMatch, ResolutionKind, Selection,
    };

    let a = Ability::ActivatedAbility {
        name: None,
        costs: Some(CostCombo::all(vec![
            CostCombo::mana("{2}"),
            CostCombo::tap(),
        ])),
        effects: Some(vec![Effect::Tap {
            filter: crate::np::parse("target creature"),
        }]),
        tags: None,
        limits: None,
        activation: None,
        activate_reduction: Some(CostReduction {
            amount: "{1}".into(),
            condition: Some(Condition::atom(CondPred::Targets {
                filter: ObjectMatch {
                    characteristics: Characteristics {
                        types: vec!["creature".into()],
                        power: Some(NumPred::Lte { n: 3 }),
                        ..Default::default()
                    },
                    selection: Selection {
                        targeted: true,
                        ..Default::default()
                    },
                    ..Default::default()
                },
            })),
        }),
        resolution: ResolutionKind::UsesStack,
    };
    let ctx = EmitCtx::default();
    assert_eq!(
        emit_ability(&a, &ctx).as_deref(),
        Some("{2}, {T}: Tap target creature. This ability costs {1} less to activate if it targets a creature with power 3 or less.")
    );
}

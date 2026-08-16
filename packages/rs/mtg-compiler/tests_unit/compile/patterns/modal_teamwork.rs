use super::*;
use crate::ir::{Effect, ObjectRef, PumpAxis};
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
fn black_panther_modal_pump_mode_is_typed() {
    let card = load_msh("black-panther-vanguard");
    let pctx = PatternCtx { card: &card };
    let text = "Whenever another nontoken Hero you control enters, choose one —\n• Create a 1/1 white Soldier creature token.\n• Creatures you control get +1/+1 until end of turn.";
    let m = try_parse_modal(text, text, &pctx).expect("modal trigger");
    match &m.abilities[0] {
        Ability::TriggeredAbility {
            modal: Some(modal), ..
        } => {
            assert_eq!(modal.modes.len(), 2);
            assert!(
                matches!(modal.modes[0].effects[0], Effect::CreateToken { .. }),
                "{:?}",
                modal.modes[0].effects
            );
            match &modal.modes[1].effects[0] {
                Effect::Pump {
                    power: PumpAxis::Fixed { n: 1 },
                    toughness: PumpAxis::Fixed { n: 1 },
                    on: ObjectRef::Filter { filter },
                    ..
                } => {
                    assert_eq!(filter.characteristics.types, ["creature"]);
                    assert_eq!(
                        filter.context.controller,
                        Some(crate::ir::ControllerRef::You)
                    );
                }
                other => panic!("{other:?}"),
            }
            assert!(!modal
                .modes
                .iter()
                .any(|mode| mode.effects.iter().any(|e| matches!(e, Effect::Unknown))));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn black_panther_vanguard_closes() {
    assert_closes("black-panther-vanguard");
}

#[test]
fn go_nuts_closes() {
    assert_closes("go-nuts");
}

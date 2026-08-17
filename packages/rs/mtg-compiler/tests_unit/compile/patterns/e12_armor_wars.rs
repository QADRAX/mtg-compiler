#![cfg(test)]

use crate::ir::{Ability, CharacteristicKey, ControllerRef, Effect, Recipient, XDef};

#[test]
fn armor_wars_chapter_iii_greatest_among_target_opponent_is_typed() {
    let text = "This Saga deals X damage to target opponent, where X is the greatest mana value among artifacts you control.";
    let fx = crate::compile::parse_effect_text(text);
    let Effect::Damage {
        x: Some(XDef::GreatestAmong { among, which }),
        targets,
        recipients,
        dealer,
        ..
    } = &fx[0]
    else {
        panic!("{:?}", fx);
    };
    assert!(matches!(which, CharacteristicKey::ManaValue));
    assert_eq!(among.characteristics.types, ["artifact"]);
    assert_eq!(among.context.controller, Some(ControllerRef::You));
    assert!(targets.is_empty());
    assert_eq!(recipients.as_slice(), [Recipient::TargetOpponent]);
    assert!(matches!(dealer, Some(crate::ir::ObjectRef::Source) | None));
}

#[test]
fn emits_armor_wars_chapter_iii() {
    use crate::decompile::{emit_ability, EmitCtx};

    let text = "This Saga deals X damage to target opponent, where X is the greatest mana value among artifacts you control.";
    let fx = crate::compile::parse_effect_text(text);
    let parts = crate::compile::parse_type_line("Enchantment — Saga");
    let ctx = EmitCtx {
        source_types: &parts.types,
        source_supertypes: &parts.supertypes,
        source_subtypes: &parts.subtypes,
        source_name: Some("Armor Wars"),
        grammatical_gender: None,
    };
    assert_eq!(
        emit_ability(
            &Ability::SagaChapter {
                chapter: 3,
                effects: fx,
            },
            &ctx,
        )
        .as_deref(),
        Some("III — This Saga deals X damage to target opponent, where X is the greatest mana value among artifacts you control.")
    );
}

#[test]
fn armor_wars_closes() {
    use crate::honest::closed_ok;
    use crate::oracle::CardOracle;
    use std::fs;
    use std::path::PathBuf;

    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/cards/sets/msh/armor-wars/oracle.json");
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

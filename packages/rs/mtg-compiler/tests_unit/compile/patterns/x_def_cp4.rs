use crate::compile::patterns::mana_ability;
use crate::compile::patterns::PatternCtx;
use crate::ir::{Ability, CharacteristicKey, ControllerRef, Effect, ObjectRef, Target, TargetFilter, XDef};
use std::fs;
use std::path::PathBuf;

fn load_msh(slug: &str) -> crate::oracle::CardOracle {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/cards/sets/msh")
        .join(slug)
        .join("oracle.json");
    serde_json::from_str(
        &fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display())),
    )
    .unwrap()
}

#[test]
fn doc_samson_mana_ability_is_typed() {
    let card = load_msh("doc-samson-super-psychiatrist");
    let pctx = PatternCtx { card: &card };
    let text = "{T}: Add X mana of any one color, where X is Doc Samson's power.";
    let m = mana_ability::try_parse(text, text, &pctx).expect("mana");
    let Ability::ActivatedAbility {
        effects: Some(fx),
        ..
    } = &m.abilities[0]
    else {
        panic!("{:?}", m.abilities);
    };
    let Effect::AddMana {
        mana,
        x: Some(XDef::Characteristic { of, which }),
        ..
    } = &fx[0]
    else {
        panic!("{:?}", fx);
    };
    assert_eq!(mana, "X any_one");
    assert!(matches!(which, CharacteristicKey::Power));
    assert!(matches!(of, ObjectRef::Source | ObjectRef::Filter { .. }));
}

#[test]
fn doc_samson_mana_ability_emits() {
    let card = load_msh("doc-samson-super-psychiatrist");
    let pctx = PatternCtx { card: &card };
    let text = "{T}: Add X mana of any one color, where X is Doc Samson's power.";
    let m = mana_ability::try_parse(text, text, &pctx).expect("mana");
    let parts = crate::compile::parse_type_line(card.type_line.as_deref().unwrap_or(""));
    let ctx = crate::decompile::EmitCtx {
        source_types: &parts.types,
        source_supertypes: &parts.supertypes,
        source_subtypes: &parts.subtypes,
        source_name: Some(card.name.as_str()),
        grammatical_gender: None,
    };
    assert!(crate::decompile::can_emit_ability(&m.abilities[0], &ctx));
    let emitted = crate::decompile::emit_ability(&m.abilities[0], &ctx).expect("emit");
    assert!(emitted.contains("Add X mana of any one color"));
    assert!(emitted.contains("where X is"));
    assert!(emitted.contains("power"));
}

#[test]
fn greatest_mana_value_x_damage_is_typed() {
    let fx = crate::compile::parse_effect_text(
        "This Saga deals X damage to any target, where X is the greatest mana value among artifacts you control",
    );
    let Effect::Damage {
        x: Some(XDef::GreatestAmong { among, which }),
        targets,
        ..
    } = &fx[0]
    else {
        panic!("{:?}", fx);
    };
    assert!(matches!(which, CharacteristicKey::ManaValue));
    assert_eq!(among.characteristics.types, ["artifact"]);
    assert_eq!(among.context.controller, Some(ControllerRef::You));
    assert!(matches!(
        targets.as_slice(),
        [Target::Target {
            filter: TargetFilter {
                any_target: Some(true),
                ..
            }
        }]
    ));
}

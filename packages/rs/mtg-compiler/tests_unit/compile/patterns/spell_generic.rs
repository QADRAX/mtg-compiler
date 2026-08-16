use crate::honest;
use crate::ir::Ability;
use crate::oracle::CardOracle;

#[test]
fn dual_counter_unless_teamwork_spell_closes() {
    let card = CardOracle {
        oracle_key: "We Say Thee Nay!".into(),
        name: "We Say Thee Nay!".into(),
        mana_cost: Some("{1}{U}".into()),
        cmc: Some(2.0),
        type_line: Some("Instant — Arcane".into()),
        oracle_text: Some(
            "Teamwork 2 (As an additional cost to cast this spell, you may tap any number of creatures you control with total power 2 or more.)\nCounter target spell unless its controller pays {2}. Counter that spell unless its controller pays {4} instead if this spell was cast using teamwork."
                .into(),
        ),
        colors: Some(vec!["U".into()]),
        color_identity: vec!["U".into()],
        keywords: vec!["Teamwork".into()],
        power: None,
        toughness: None,
        loyalty: None,
        defense: None,
        layout: "normal".into(),
        faces: None,
    };

    let effects = crate::compile::parse_effect_text(
        "Counter target spell unless its controller pays {2}. Counter that spell unless its controller pays {4} instead if this spell was cast using teamwork.",
    );
    let ability = Ability::SpellAbility {
        effects: Some(effects),
        modal: None,
        resolution: crate::ir::ResolutionKind::UsesStack,
    };
    let source_types = vec!["instant".to_string()];
    let source_subtypes = vec!["Arcane".to_string()];
    let emit_ctx = crate::decompile::EmitCtx {
        source_types: &source_types,
        source_supertypes: &[],
        source_subtypes: &source_subtypes,
        source_name: Some("We Say Thee Nay!"),
        grammatical_gender: None,
    };
    if let Ability::SpellAbility {
        effects: Some(effects),
        ..
    } = &ability
    {
        for (index, effect) in effects.iter().enumerate() {
            let single = Ability::SpellAbility {
                effects: Some(vec![effect.clone()]),
                modal: None,
                resolution: crate::ir::ResolutionKind::UsesStack,
            };
            assert!(
                crate::decompile::can_emit_ability(&single, &emit_ctx),
                "dual-counter effect {index} is not emit-complete: {effect:?}"
            );
        }
    }
    assert!(
        crate::decompile::can_emit_ability(&ability, &emit_ctx),
        "typed dual-counter ability must be emit-complete"
    );

    let report = honest::closed_ok(&card).expect("compile");
    assert!(
        report.ok,
        "reasons={:?} diagnostics={:?}",
        report.reasons, report.diagnostics
    );
}

#![cfg(test)]

use crate::ir::{Ability, ControllerRef, Effect, ReplacementEvent};

#[test]
fn np_emits_permanent_you_control() {
    use crate::ir::{Characteristics, ControllerRef, MatchContext, ObjectFilter};
    let f = ObjectFilter {
        characteristics: Characteristics {
            types: vec!["permanent".into()],
            ..Default::default()
        },
        context: MatchContext {
            controller: Some(ControllerRef::You),
            ..Default::default()
        },
        ..Default::default()
    };
    assert_eq!(
        crate::np::emit(&f, crate::np::VerbNumber::Singular).as_deref(),
        Some("a permanent you control")
    );
}

#[test]
fn doc_samson_replacement_is_typed() {
    let text = "If you would put one or more counters on a permanent you control, put that many plus one of each of those kinds of counters on that permanent instead.";
    let card = doc_samson_card();
    let pctx = crate::compile::patterns::PatternCtx { card: &card };
    let m = crate::compile::patterns::try_match_paragraph(text, &pctx)
        .expect("replacement match")
        .0;
    let Ability::ReplacementEffect {
        when: ReplacementEvent::WouldPutCounters { on },
        choices,
        effects,
        ..
    } = &m.abilities[0]
    else {
        panic!("{:?}", m.abilities);
    };
    assert!(choices.is_empty());
    assert_eq!(on.context.controller, Some(ControllerRef::You));
    assert!(matches!(
        &effects[0],
        Effect::ModifyPutCounters {
            bonus_per_kind: 1
        }
    ));
}

#[test]
fn emits_doc_samson_replacement() {
    use crate::decompile::{emit_ability, EmitCtx};

    let card = doc_samson_card();
    let pctx = crate::compile::patterns::PatternCtx { card: &card };
    let text = "If you would put one or more counters on a permanent you control, put that many plus one of each of those kinds of counters on that permanent instead.";
    let m = crate::compile::patterns::try_match_paragraph(text, &pctx)
        .unwrap()
        .0;
    let types = vec!["creature".into()];
    let subtypes = vec!["gamma".into(), "doctor".into(), "hero".into()];
    let ctx = EmitCtx {
        source_types: &types,
        source_supertypes: &[],
        source_subtypes: &subtypes,
        source_name: Some("Doc Samson, Super Psychiatrist"),
        grammatical_gender: None,
    };
    assert_eq!(emit_ability(&m.abilities[0], &ctx).as_deref(), Some(text));
}

#[test]
fn doc_samson_closes() {
    use crate::honest::closed_ok;
    use crate::oracle::CardOracle;
    use std::fs;
    use std::path::PathBuf;

    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/cards/sets/msh/doc-samson-super-psychiatrist/oracle.json");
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

fn doc_samson_card() -> crate::oracle::CardOracle {
    crate::oracle::CardOracle {
        oracle_key: "Doc Samson, Super Psychiatrist".into(),
        name: "Doc Samson, Super Psychiatrist".into(),
        mana_cost: Some("{4}{G}".into()),
        cmc: Some(5.0),
        type_line: Some("Legendary Creature — Gamma Doctor Hero".into()),
        oracle_text: None,
        colors: Some(vec!["G".into()]),
        color_identity: vec!["G".into()],
        keywords: vec![],
        power: Some("3".into()),
        toughness: Some("6".into()),
        loyalty: None,
        defense: None,
        layout: "normal".into(),
        faces: None,
    }
}

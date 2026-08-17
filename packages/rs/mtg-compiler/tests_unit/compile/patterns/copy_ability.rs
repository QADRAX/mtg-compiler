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
fn echo_closes() {
    assert_closes("echo-perceptive-prodigy");
}

#[test]
fn shuri_activated_emits() {
    let card = load_msh("shuri-wakandan-inventor");
    let ab = crate::compile::patterns::parse_activated_line(
        "{1}, {T}: Target artifact you control becomes a copy of a second target artifact you control until end of turn, except it isn't legendary. Activate only as a sorcery.",
        None,
    )
    .expect("parse activated");
    let parts = crate::compile::parse_type_line(card.type_line.as_deref().unwrap_or(""));
    let ctx = crate::decompile::EmitCtx {
        source_types: &parts.types,
        source_supertypes: &parts.supertypes,
        source_subtypes: &parts.subtypes,
        source_name: Some(card.name.as_str()),
        grammatical_gender: None,
    };
    assert!(
        crate::decompile::can_emit_ability(&ab, &ctx),
        "{ab:?}"
    );
    let text = crate::decompile::emit_ability(&ab, &ctx).expect("emit");
    assert!(text.contains("second target artifact"));
}

#[test]
fn shuri_closes() {
    assert_closes("shuri-wakandan-inventor");
}

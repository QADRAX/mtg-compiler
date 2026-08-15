use super::*;
use crate::ir::{
    Ability, AsPermanent, CompileResult, Costs, Coverage, Diagnostic, Effect, GameLine,
    ObjectState, PlayLine, Quantity, Speed, IR_VERSION,
};
use crate::oracle::CardOracle;

fn dummy_state() -> ObjectState {
    ObjectState {
        name: "T".into(),
        supertypes: vec![],
        types: vec!["creature".into()],
        subtypes: vec![],
        power: Some("1".into()),
        toughness: Some("1".into()),
        loyalty: None,
        defense: None,
        colors: None,
        keywords: vec![],
    }
}

fn result_with_abilities(abilities: Vec<Ability>, diags: Vec<Diagnostic>) -> CompileResult {
    let pl = PlayLine::cast_permanent(
        None,
        Costs::from_card(None, 0.0, vec![]),
        Speed::Sorcery,
        AsPermanent::new(dummy_state(), abilities),
        None,
    );
    CompileResult {
        graph: GameLine {
            ir_version: IR_VERSION.into(),
            oracle_key: "T".into(),
            name: Some("T".into()),
            layout: "normal".into(),
            type_line: Some("Creature".into()),
            color_identity: vec![],
            keywords: vec![],
            play_lines: vec![pl],
            use_lines: None,
            diagnostics: if diags.is_empty() {
                None
            } else {
                Some(diags.clone())
            },
            coverage: Some(Coverage {
                typed_chars: Some(8),
                raw_chars: Some(0),
                typed_ratio: Some(1.0),
            }),
        },
        diagnostics: diags,
        coverage: None,
    }
}

#[test]
fn swallowed_create_text_is_skip() {
    let r = result_with_abilities(
        vec![Ability::SpellAbility {
            effects: Some(vec![Effect::CreateToken {
                text: Some(
                    "create a 1/1 red Alien creature token with haste. Put a +1/+1 counter on it"
                        .into(),
                ),
                quantity: Some(Quantity::Fixed { amount: 1 }),
                token_blueprint: None,
            }]),
            modal: None,
            oracle_paragraph: None,
        }],
        vec![],
    );
    let st = classify(&r, false);
    assert_eq!(st.class, FixtureClass::Skip);
    assert!(st.leftovers.iter().any(|s| s == "swallowed"));
}

#[test]
fn crew_n_keyword_is_not_leftover() {
    let r = result_with_abilities(vec![Ability::keyword("crew_1")], vec![]);
    let st = classify(&r, false);
    assert_eq!(st.class, FixtureClass::Candidate, "{:?}", st.leftovers);
}

#[test]
fn fake_keyword_is_skip() {
    let r = result_with_abilities(vec![Ability::keyword("trick_arrows")], vec![]);
    let st = classify(&r, false);
    assert_eq!(st.class, FixtureClass::Skip);
    assert!(st.leftovers.iter().any(|s| s == "unknown_keyword:trick_arrows"));
}

#[test]
fn opaque_diag_is_skip() {
    let r = result_with_abilities(
        vec![],
        vec![Diagnostic::opaque_effect("T", "effects[0]", "Create two goblins")],
    );
    let st = classify(&r, false);
    assert_eq!(st.class, FixtureClass::Skip);
    assert!(st.leftovers.iter().any(|s| s == "opaque_effect"));
}

#[test]
fn filter_text_is_leftover() {
    use crate::ir::{ObjectFilter, ObjectRef, Zone};
    let r = result_with_abilities(
        vec![Ability::SpellAbility {
            effects: Some(vec![Effect::ReturnToHand {
                what: ObjectRef::Target {
                    filter: ObjectFilter {
                        text: Some("up to one target creature card".into()),
                        ..Default::default()
                    },
                },
                from: Zone::Graveyard,
            }]),
            modal: None,
            oracle_paragraph: None,
        }],
        vec![],
    );
    let st = classify(&r, false);
    assert_eq!(st.class, FixtureClass::Skip);
    assert!(st.leftovers.iter().any(|s| s == "filter_text"), "{:?}", st.leftovers);
}

#[test]
fn compile_golden_wins_even_with_leftovers() {
    let r = result_with_abilities(
        vec![Ability::raw_clause("nope")],
        vec![],
    );
    let st = classify(&r, true);
    assert_eq!(st.class, FixtureClass::Golden { stale: true });
    assert!(st.leftovers.iter().any(|s| s == "raw_clause"));
}

fn fixture_oracle(slug: &str) -> CardOracle {
    let mut root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    root.push("../../../fixtures/cards");
    let dir = crate::find_fixture(&root, slug).unwrap_or_else(|e| panic!("{slug}: {e}"));
    serde_json::from_str(&std::fs::read_to_string(dir.path.join("oracle.json")).unwrap_or_else(
        |e| panic!("read {}: {e}", dir.path.display()),
    ))
    .unwrap()
}

#[test]
fn alien_invasion_is_golden_not_stale() {
    let compiled = crate::compile::compile(&fixture_oracle("alien-invasion")).unwrap();
    let st = classify(&compiled, true);
    assert_eq!(st.class, FixtureClass::Golden { stale: false });
    assert!(st.leftovers.is_empty(), "{:?}", st.leftovers);
}

#[test]
fn shock_without_golden_flag_is_candidate() {
    let compiled = crate::compile::compile(&fixture_oracle("shock")).unwrap();
    let st = classify(&compiled, false);
    assert_eq!(st.class, FixtureClass::Candidate, "{:?}", st.leftovers);
    assert!(st.leftovers.is_empty());
}

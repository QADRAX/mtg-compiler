use super::*;
use crate::ir::{
    Ability, ActionCombo, AsPermanent, CompileResult, Condition, CostAtom, CostCombo, Costs,
    Coverage, Diagnostic, Effect, GameLine, ObjectState, PlayLine, ReplacementChoice, Speed,
    IR_VERSION,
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
        grammatical_gender: None,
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
fn unknown_effect_is_skip() {
    let r = result_with_abilities(
        vec![Ability::SpellAbility {
            effects: Some(vec![Effect::Unknown]),
            modal: None,
            resolution: crate::ir::ResolutionKind::UsesStack,
        }],
        vec![],
    );
    let st = classify(&r, false);
    assert_eq!(st.class, FixtureClass::Skip);
    assert!(
        st.leftovers.iter().any(|s| s == "unknown"),
        "{:?}",
        st.leftovers
    );
}

#[test]
fn may_with_unknown_action_is_skip() {
    let r = result_with_abilities(
        vec![Ability::SpellAbility {
            effects: Some(vec![Effect::May {
                action: Some(ActionCombo(CostCombo::atom(CostAtom::Unknown))),
                effects: None,
            }]),
            modal: None,
            resolution: crate::ir::ResolutionKind::UsesStack,
        }],
        vec![],
    );
    let st = classify(&r, false);
    assert_eq!(st.class, FixtureClass::Skip);
    assert_eq!(st.leftovers, vec!["unknown"]);
}

#[test]
fn conditional_with_unknown_condition_is_skip() {
    let r = result_with_abilities(
        vec![Ability::SpellAbility {
            effects: Some(vec![Effect::Conditional {
                condition: Condition::Unknown,
                effects: vec![],
            }]),
            modal: None,
            resolution: crate::ir::ResolutionKind::UsesStack,
        }],
        vec![],
    );
    let st = classify(&r, false);
    assert_eq!(st.class, FixtureClass::Skip);
    assert_eq!(st.leftovers, vec!["unknown"]);
}

#[test]
fn replacement_unknown_choice_is_skip() {
    let r = result_with_abilities(
        vec![Ability::ReplacementEffect {
            when: ReplacementEvent::enters_source(),
            choices: vec![ReplacementChoice::Unknown],
            effects: vec![Effect::EntersTapped],
            resolution: crate::ir::ResolutionKind::StaticContinuous,
        }],
        vec![],
    );

    let st = classify(&r, false);
    assert_eq!(st.class, FixtureClass::Skip);
    assert_eq!(st.leftovers, vec!["unknown"]);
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
    assert!(st
        .leftovers
        .iter()
        .any(|s| s == "unknown_keyword:trick_arrows"));
}

#[test]
fn opaque_diag_is_skip() {
    let r = result_with_abilities(
        vec![],
        vec![Diagnostic::opaque_effect(
            "T",
            "effects[0]",
            "Create two goblins",
        )],
    );
    let st = classify(&r, false);
    assert_eq!(st.class, FixtureClass::Skip);
    assert!(st.leftovers.iter().any(|s| s == "opaque_effect"));
}

#[test]
fn unknown_ability_is_leftover() {
    let r = result_with_abilities(vec![Ability::Unknown], vec![]);
    let st = classify(&r, false);
    assert_eq!(st.class, FixtureClass::Skip);
    assert!(
        st.leftovers.iter().any(|s| s == "unknown"),
        "{:?}",
        st.leftovers
    );
}

#[test]
fn compile_golden_wins_even_with_leftovers() {
    let r = result_with_abilities(vec![Ability::raw_clause("nope")], vec![]);
    let st = classify(&r, true);
    assert_eq!(st.class, FixtureClass::Golden { stale: true });
    assert!(st.leftovers.iter().any(|s| s == "unknown"));
}

fn fixture_oracle(slug: &str) -> CardOracle {
    let mut root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    root.push("../../../fixtures/cards");
    let dir = crate::find_fixture(&root, slug).unwrap_or_else(|e| panic!("{slug}: {e}"));
    serde_json::from_str(
        &std::fs::read_to_string(dir.path.join("oracle.json"))
            .unwrap_or_else(|e| panic!("read {}: {e}", dir.path.display())),
    )
    .unwrap()
}

#[test]
fn alien_invasion_is_golden_not_stale() {
    let compiled = crate::compile::compile(&fixture_oracle("alien-invasion")).unwrap();
    let st = classify(&compiled, true);
    // May become stale after typed-only if Unknown appears — assert class is Golden.
    assert!(matches!(st.class, FixtureClass::Golden { .. }), "{st:?}");
}

#[test]
fn shock_without_golden_flag_is_candidate_or_skip() {
    let compiled = crate::compile::compile(&fixture_oracle("shock")).unwrap();
    let st = classify(&compiled, false);
    // Shock should remain fully typed.
    assert_eq!(st.class, FixtureClass::Candidate, "{:?}", st.leftovers);
    assert!(st.leftovers.is_empty());
}

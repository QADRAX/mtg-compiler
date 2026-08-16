use super::infer_grammatical_gender;
use crate::compile::spine::{build_state, parse_type_line};
use crate::ir::{Diagnostic, GrammaticalGender};
use crate::oracle::CardOracle;

fn oracle(name: &str, type_line: &str, text: &str) -> CardOracle {
    CardOracle {
        oracle_key: name.into(),
        name: name.into(),
        mana_cost: Some("{W}".into()),
        cmc: Some(1.0),
        type_line: Some(type_line.into()),
        oracle_text: Some(text.into()),
        colors: Some(vec!["W".into()]),
        color_identity: vec!["W".into()],
        keywords: vec![],
        power: Some("2".into()),
        toughness: Some("1".into()),
        loyalty: None,
        defense: None,
        layout: "normal".into(),
        faces: None,
    }
}

#[test]
fn infers_feminine_from_on_her() {
    let (g, conflict) = infer_grammatical_gender(
        "Whenever Agent Maria Hill becomes tapped to pay a teamwork cost, put a +1/+1 counter on her and draw a card.",
    );
    assert_eq!(g, Some(GrammaticalGender::Feminine));
    assert!(!conflict);
}

#[test]
fn infers_masculine_from_on_him() {
    let (g, conflict) =
        infer_grammatical_gender("Whenever ~ is dealt damage, put a +1/+1 counter on him.");
    assert_eq!(g, Some(GrammaticalGender::Masculine));
    assert!(!conflict);
}

#[test]
fn none_when_no_pronoun_cues() {
    let (g, conflict) = infer_grammatical_gender("Whenever you cast a spell, draw a card.");
    assert_eq!(g, None);
    assert!(!conflict);
}

#[test]
fn conflict_when_both_genders() {
    let (g, conflict) =
        infer_grammatical_gender("Put a +1/+1 counter on him. Put a +1/+1 counter on her.");
    assert_eq!(g, None);
    assert!(conflict);
}

#[test]
fn infers_feminine_from_her_power() {
    let (g, conflict) = infer_grammatical_gender("~'s power is equal to her power.");
    assert_eq!(g, Some(GrammaticalGender::Feminine));
    assert!(!conflict);
}

#[test]
fn infers_masculine_from_his_toughness() {
    let (g, conflict) =
        infer_grammatical_gender("This creature's toughness is equal to his toughness.");
    assert_eq!(g, Some(GrammaticalGender::Masculine));
    assert!(!conflict);
}

#[test]
fn infers_feminine_from_she_gains() {
    let (g, conflict) =
        infer_grammatical_gender("Whenever ~ attacks, she gains flying until end of turn.");
    assert_eq!(g, Some(GrammaticalGender::Feminine));
    assert!(!conflict);
}

#[test]
fn infers_neuter_from_on_it() {
    let (g, conflict) = infer_grammatical_gender("Put a +1/+1 counter on it.");
    assert_eq!(g, Some(GrammaticalGender::Neuter));
    assert!(!conflict);
}

#[test]
fn none_for_on_it_after_create_token() {
    let (g, conflict) = infer_grammatical_gender(
        "Create a 1/1 red Alien creature token. Put a +1/+1 counter on it.",
    );
    assert_eq!(g, None);
    assert!(!conflict);
}

#[test]
fn none_for_bare_it_without_source_pattern() {
    let (g, conflict) =
        infer_grammatical_gender("Destroy target creature. It can't be regenerated.");
    assert_eq!(g, None);
    assert!(!conflict);
}

#[test]
fn gender_conflict_diagnostic_fields() {
    let d = Diagnostic::gender_conflict("K", "playLines[0].asPermanent.state", "on him. on her.");
    assert_eq!(d.code, "parse.gender_conflict");
    assert_eq!(d.severity, "warning");
    assert_eq!(d.oracle_key, "K");
    assert_eq!(d.message, "Conflicting source gender pronouns");
    assert_eq!(d.path.as_deref(), Some("playLines[0].asPermanent.state"));
    assert_eq!(d.snippet.as_deref(), Some("on him. on her."));
}

#[test]
fn build_state_sets_feminine_from_on_her() {
    let card = oracle(
        "Agent Maria Hill",
        "Legendary Creature — Human Spy Hero",
        "Whenever Agent Maria Hill becomes tapped to pay a teamwork cost, put a +1/+1 counter on her and draw a card.",
    );
    let parts = parse_type_line(card.type_line.as_deref().unwrap_or(""));
    let state = build_state(&card, &parts);
    assert_eq!(state.grammatical_gender, Some(GrammaticalGender::Feminine));
}

#[test]
fn compile_pushes_gender_conflict_diagnostic() {
    let card = oracle(
        "Conflict Creature",
        "Creature — Human",
        "Put a +1/+1 counter on him. Put a +1/+1 counter on her.",
    );
    let result = crate::compile::compile(&card).unwrap();
    let state = result.graph.play_lines[0]
        .object_state()
        .expect("permanent state");
    assert_eq!(state.grammatical_gender, None);
    let hit = result
        .diagnostics
        .iter()
        .find(|d| d.code == "parse.gender_conflict")
        .expect("gender_conflict diagnostic");
    assert_eq!(hit.path.as_deref(), Some("playLines[0].asPermanent.state"));
    assert!(hit.snippet.as_ref().is_some_and(|s| s.contains("on him")));
}

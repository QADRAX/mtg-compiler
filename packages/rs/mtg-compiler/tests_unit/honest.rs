use super::*;
use std::fs;
use std::path::PathBuf;

fn fixtures_cards() -> PathBuf {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("../../../fixtures/cards");
    path
}

fn load_oracle(slug: &str) -> CardOracle {
    // Prefer new layout; fall back to flat during migration.
    let root = fixtures_cards();
    let candidates = [
        root.join("sets/msh").join(slug).join("oracle.json"),
        root.join("core").join(slug).join("oracle.json"),
        root.join(slug).join("oracle.json"),
    ];
    for p in &candidates {
        if p.is_file() {
            return serde_json::from_str(&fs::read_to_string(p).unwrap()).unwrap();
        }
    }
    panic!("oracle not found for {slug}");
}

#[test]
fn unknown_effect_is_not_honest() {
    use crate::ir::{
        Ability, AsPermanent, Costs, Coverage, Effect, GameLine, ObjectState, PlayLine, Speed,
        IR_VERSION,
    };
    let pl = PlayLine::cast_permanent(
        None,
        Costs::from_card(None, 0.0, vec![]),
        Speed::Sorcery,
        AsPermanent::new(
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
            },
            vec![Ability::SpellAbility {
                effects: Some(vec![Effect::Unknown]),
                modal: None,
                resolution: crate::ir::ResolutionKind::UsesStack,
            }],
        ),
        None,
    );
    let graph = GameLine {
        ir_version: IR_VERSION.into(),
        oracle_key: "T".into(),
        name: Some("T".into()),
        layout: "normal".into(),
        type_line: Some("Creature".into()),
        color_identity: vec![],
        keywords: vec![],
        play_lines: vec![pl],
        use_lines: None,
        diagnostics: None,
        coverage: Some(Coverage {
            typed_chars: Some(0),
            raw_chars: Some(8),
            typed_ratio: Some(0.0),
        }),
    };
    let leftovers = crate::fixture_status::leftovers(&crate::ir::CompileResult {
        graph: graph.clone(),
        diagnostics: vec![],
        coverage: None,
    });
    assert!(leftovers.iter().any(|s| s == "unknown"), "{leftovers:?}");
}

#[test]
fn alien_invasion_is_honest() {
    let card = load_oracle("alien-invasion");
    let report = honest_ok(&card).unwrap();
    assert!(
        report.ok,
        "alien-invasion should be honest: {:?}",
        report.reasons
    );
}

#[test]
fn wave01_anchors_honest() {
    for slug in [
        "misty-knight-hero-for-hire",
        "team-tactics",
        "earth-s-mightiest-heroes",
    ] {
        let card = load_oracle(slug);
        let report = honest_ok(&card).unwrap();
        assert!(report.ok, "{slug} should be honest: {report:?}");
    }
}

#[test]
fn strict_with_reopens_pseudo_keyword_goldens() {
    for slug in ["cruel-alliance", "murdock-s-crusade"] {
        let card = load_oracle(slug);
        let report = honest_ok(&card).unwrap();
        assert!(!report.ok, "{slug} must remain open: {report:?}");
        assert!(report.reasons.contains(&ClosedReason::Untyped));
    }
}

#[test]
fn raw_gap_example_is_not_honest() {
    let card = load_oracle("raw-gap-example");
    let report = honest_ok(&card).unwrap();
    assert!(!report.ok);
    assert!(!report.reasons.is_empty());
}

#[test]
fn unmatched_ability_one_oracle_snippet_diagnostic() {
    // Abomination's Power-up is now typed; keep the snippet diagnostic check on a
    // still-unmatched paragraph (raw-gap-example's uniquely worded trigger).
    let card = load_oracle("raw-gap-example");
    let compiled = crate::compile(&card).unwrap();
    let unknown_ability: Vec<_> = compiled
        .diagnostics
        .iter()
        .filter(|d| d.code == "parse.unknown_ability" || d.code == "parse.unmatched_paragraph")
        .collect();
    assert!(
        !unknown_ability.is_empty(),
        "expected an unmatched-ability diagnostic, got {:?}",
        compiled.diagnostics
    );
    let snip = unknown_ability[0].snippet.as_deref().unwrap_or("");
    assert_ne!(snip, "unknown");
    assert!(!snip.is_empty());
}

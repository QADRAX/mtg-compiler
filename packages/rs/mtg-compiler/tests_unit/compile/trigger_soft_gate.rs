use crate::ir::Ability;
use crate::oracle::CardOracle;

fn card(name: &str, type_line: &str, oracle_text: &str) -> CardOracle {
    CardOracle {
        oracle_key: name.into(),
        name: name.into(),
        mana_cost: Some("{1}{G}".into()),
        cmc: Some(2.0),
        type_line: Some(type_line.into()),
        oracle_text: Some(oracle_text.into()),
        colors: None,
        color_identity: vec![],
        keywords: vec![],
        power: Some("1".into()),
        toughness: Some("1".into()),
        loyalty: None,
        defense: None,
        layout: "normal".into(),
        faces: None,
    }
}

#[test]
fn soft_gate_keeps_trigger_with_opaque_payoff() {
    let c = card(
        "Soft Gate Beast",
        "Creature — Beast",
        "Whenever you cast a noncreature spell, do something impossible.",
    );
    let res = crate::compile(&c).unwrap();
    let abs = res.graph.play_lines[0].ability_slice();
    assert!(
        matches!(abs[0], Ability::TriggeredAbility { .. }),
        "soft-gate must keep TriggeredAbility, got {:?}",
        abs[0]
    );
    assert!(
        !matches!(abs[0], Ability::Unknown),
        "must not collapse to Ability::Unknown"
    );
    let leftovers = crate::fixture_status::leftovers(&res);
    assert!(
        leftovers.iter().any(|l| l == "unknown"),
        "opaque payoff must remain a leftover: {leftovers:?}"
    );
}

#[test]
fn soft_gate_keeps_unknown_event_frame() {
    let c = card(
        "Council Watcher",
        "Creature — Advisor",
        "Whenever the galactic council convenes, draw a card.",
    );
    let res = crate::compile(&c).unwrap();
    let abs = res.graph.play_lines[0].ability_slice();
    match &abs[0] {
        Ability::TriggeredAbility { when: Some(w), .. } => {
            assert!(w.event.has_unknown());
        }
        other => panic!("expected framed trigger, got {other:?}"),
    }
}

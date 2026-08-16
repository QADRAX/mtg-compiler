//! GameTime Instant/Span serde tests.

use super::*;
use crate::ir::Condition;

#[test]
fn begin_combat_you_round_trips() {
    let i = Instant::begin_combat_you();
    let v = serde_json::to_value(&i).unwrap();
    assert_eq!(v["kind"], "beginning_of");
    assert_eq!(v["step"], "begin_combat");
    assert_eq!(v["whose"], "you");
    assert_eq!(v["which"]["kind"], "this");
    let back: Instant = serde_json::from_value(v).unwrap();
    assert_eq!(back, i);
}

#[test]
fn span_until_end_of_turn_and_for_turns() {
    let ueot = Span::until_end_of_turn();
    assert_eq!(
        serde_json::to_value(&ueot).unwrap(),
        serde_json::json!({
            "kind": "until_end_of",
            "step": "turn",
            "whose": "active",
            "which": { "kind": "this" }
        })
    );
    let two = Span::for_turns(2);
    assert_eq!(two.emit_english().as_deref(), Some("for 2 turns"));
    assert_eq!(
        Span::parse_english("for 2 turns"),
        Some(Span::for_turns(2))
    );
}

#[test]
fn span_until_your_next_upkeep() {
    let s = Span::until_your_next_upkeep();
    assert_eq!(
        s.emit_english().as_deref(),
        Some("until your next upkeep")
    );
    assert_eq!(Span::parse_english("until your next upkeep"), Some(s));
}

#[test]
fn span_as_long_as_aura() {
    let d = Span::parse_english("until this Aura leaves the battlefield").unwrap();
    assert!(matches!(
        d,
        Span::AsLongAs {
            condition: Condition::Atom {
                pred: crate::ir::CondPred::LeavesBattlefield {
                    who: crate::ir::ObjectRef::Source,
                },
            },
        }
    ));
}

#[test]
fn legacy_duration_alias_parse() {
    let d = Duration::parse_english("until end of turn").unwrap();
    assert_eq!(d, Span::until_end_of_turn());
    assert_eq!(d.emit_english().as_deref(), Some("until end of turn"));
}

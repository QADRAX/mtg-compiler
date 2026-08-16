//! TriggerPred serde tests.

use super::*;
use crate::ir::filter::{Characteristics, ObjectFilter};
use crate::ir::game_time::Instant;

#[test]
fn etb_this_round_trips() {
    let p = TriggerPred::etb_this();
    let v = serde_json::to_value(&p).unwrap();
    assert_eq!(v["timing"], "when");
    assert_eq!(v["event"]["kind"], "atom");
    assert_eq!(v["event"]["event"]["kind"], "enters");
    let back: TriggerPred = serde_json::from_value(v).unwrap();
    assert_eq!(back, p);
}

#[test]
fn begin_combat_at_instant() {
    let p = TriggerPred::begin_combat_you();
    assert_eq!(p.timing, TriggerTiming::At);
    match &p.event {
        EventExpr::Atom {
            event: Event::BeginningOf { at },
        } => assert_eq!(at, &Instant::begin_combat_you()),
        _ => panic!("expected BeginningOf"),
    }
}

#[test]
fn enters_or_attacks_composition() {
    let p = TriggerPred {
        timing: TriggerTiming::Whenever,
        event: EventExpr::Or {
            events: vec![
                EventExpr::atom(Event::Enters {
                    who: EventSubject::source(),
                }),
                EventExpr::atom(Event::Attacks {
                    who: EventSubject::source(),
                    alone: false,
                    defending: None,
                }),
            ],
        },
    };
    let v = serde_json::to_value(&p).unwrap();
    assert_eq!(v["event"]["kind"], "or");
    assert_eq!(v["event"]["events"].as_array().unwrap().len(), 2);
}

#[test]
fn cast_that_targets() {
    let spell = ObjectFilter::default();
    let target = ObjectFilter {
        characteristics: Characteristics {
            types: vec!["creature".into()],
            ..Default::default()
        },
        ..Default::default()
    };
    let p = TriggerPred::cast_spell_targeting(spell, target);
    match &p.event {
        EventExpr::Atom {
            event: Event::Casts {
                targets: Some(_), ..
            },
        } => {}
        _ => panic!("expected Casts with targets"),
    }
}

#[test]
fn draw_second() {
    let p = TriggerPred::whenever(Event::Draws {
        who: PlayerSubject::You,
        ordinal: Some(2),
    });
    let v = serde_json::to_value(&p).unwrap();
    assert_eq!(v["event"]["event"]["ordinal"], 2);
}

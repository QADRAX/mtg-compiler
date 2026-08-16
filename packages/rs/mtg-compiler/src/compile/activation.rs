//! Parse / emit CR 602.1b `Activate only…` instructions (wave 1).

use crate::ir::{
    ActivationInstructions, ActivationTiming, Characteristics, CondPred, Condition,
    ControllerRef, FreqWindow, Frequency, MatchContext, NumPred, ObjectMatch, ObjectRef,
    PlayerSubject, Speed, StepOrPhase, TurnWhose,
};

/// Parse trailing activation-instruction English (with or without leading `Activate only`).
pub fn parse_activate_only(text: &str) -> Option<ActivationInstructions> {
    let t = text.trim().trim_end_matches('.').trim();
    let lower = t.to_ascii_lowercase();
    let body = lower
        .strip_prefix("activate only ")
        .unwrap_or(lower.as_str())
        .trim();
    if body.is_empty() {
        return None;
    }

    // Combined: "during your turn and only once each turn"
    if let Some((a, b)) = body.split_once(" and only ") {
        let mut left = parse_activate_only(&format!("Activate only {a}"))?;
        let right = parse_activate_only(&format!("Activate only {b}"))?;
        merge_instructions(&mut left, right)?;
        return Some(left);
    }

    match body {
        "as a sorcery" => Some(ActivationInstructions {
            timing: Some(ActivationTiming::AsSpeed {
                speed: Speed::Sorcery,
            }),
            only_if: None,
            frequency: None,
        }),
        "as an instant" => Some(ActivationInstructions {
            timing: Some(ActivationTiming::AsSpeed {
                speed: Speed::Instant,
            }),
            only_if: None,
            frequency: None,
        }),
        "during your turn" => Some(ActivationInstructions {
            timing: Some(ActivationTiming::During {
                step: StepOrPhase::Turn,
                whose: TurnWhose::You,
            }),
            only_if: None,
            frequency: None,
        }),
        "once each turn" => Some(ActivationInstructions {
            timing: None,
            only_if: None,
            frequency: Some(Frequency::once_each_turn()),
        }),
        "if this land entered this turn or if you control a basic land" => {
            Some(ActivationInstructions {
                timing: None,
                only_if: Some(Condition::or(vec![
                    Condition::atom(CondPred::EnteredThisTurn {
                        who: ObjectRef::Source,
                    }),
                    Condition::atom(CondPred::Controls {
                        filter: basic_land_you_control(),
                    }),
                ])),
                frequency: None,
            })
        }
        "if you control a creature with toughness 4 or greater" => Some(ActivationInstructions {
            timing: None,
            only_if: Some(Condition::atom(CondPred::Controls {
                filter: creature_toughness_gte_you(4),
            })),
            frequency: None,
        }),
        _ => None,
    }
}

fn merge_instructions(
    into: &mut ActivationInstructions,
    other: ActivationInstructions,
) -> Option<()> {
    if into.timing.is_some() && other.timing.is_some() {
        return None;
    }
    if into.only_if.is_some() && other.only_if.is_some() {
        return None;
    }
    if into.frequency.is_some() && other.frequency.is_some() {
        return None;
    }
    if into.timing.is_none() {
        into.timing = other.timing;
    }
    if into.only_if.is_none() {
        into.only_if = other.only_if;
    }
    if into.frequency.is_none() {
        into.frequency = other.frequency;
    }
    Some(())
}

fn basic_land_you_control() -> ObjectMatch {
    ObjectMatch {
        characteristics: Characteristics {
            types: vec!["land".into()],
            supertypes: vec!["Basic".into()],
            ..Default::default()
        },
        context: MatchContext {
            controller: Some(ControllerRef::You),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn creature_toughness_gte_you(n: i64) -> ObjectMatch {
    ObjectMatch {
        characteristics: Characteristics {
            types: vec!["creature".into()],
            toughness: Some(NumPred::Gte { n }),
            ..Default::default()
        },
        context: MatchContext {
            controller: Some(ControllerRef::You),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Emit activation instructions (no leading period). Starts with `Activate only`.
pub fn emit_activate_only(act: &ActivationInstructions) -> Option<String> {
    if act.has_unknown() {
        return None;
    }
    let mut parts: Vec<String> = Vec::new();
    if let Some(t) = &act.timing {
        parts.push(emit_timing(t)?);
    }
    if let Some(c) = &act.only_if {
        parts.push(format!("if {}", emit_only_if(c)?));
    }
    if let Some(f) = &act.frequency {
        parts.push(emit_frequency(f)?);
    }
    if parts.is_empty() {
        return None;
    }
    // "during your turn" + "once each turn" → "during your turn and only once each turn"
    let body = if parts.len() == 2
        && matches!(
            &act.timing,
            Some(ActivationTiming::During {
                step: StepOrPhase::Turn,
                whose: TurnWhose::You
            })
        )
        && matches!(
            &act.frequency,
            Some(Frequency::AtMost { n: 1, .. })
        ) {
        format!("{} and only {}", parts[0], parts[1])
    } else {
        parts.join(" ")
    };
    Some(format!("Activate only {body}"))
}

fn emit_timing(t: &ActivationTiming) -> Option<String> {
    match t {
        ActivationTiming::AsSpeed {
            speed: Speed::Sorcery,
        } => Some("as a sorcery".into()),
        ActivationTiming::AsSpeed {
            speed: Speed::Instant,
        } => Some("as an instant".into()),
        ActivationTiming::During {
            step: StepOrPhase::Turn,
            whose: TurnWhose::You,
        } => Some("during your turn".into()),
        ActivationTiming::During { .. } | ActivationTiming::Unknown => None,
    }
}

fn emit_frequency(f: &Frequency) -> Option<String> {
    match f {
        Frequency::AtMost {
            n: 1,
            per: FreqWindow::Each {
                step: StepOrPhase::Turn,
                whose: TurnWhose::Active,
            },
        } => Some("once each turn".into()),
        _ => None,
    }
}

fn emit_only_if(c: &Condition) -> Option<String> {
    match c {
        Condition::Or { parts } if parts.len() == 2 => {
            let a = emit_only_if_atom(&parts[0])?;
            let b = emit_only_if_atom(&parts[1])?;
            // Oracle: "if A or if B"
            Some(format!("{a} or if {b}"))
        }
        _ => emit_only_if_atom(c),
    }
}

fn emit_only_if_atom(c: &Condition) -> Option<String> {
    match c {
        Condition::Atom {
            pred: CondPred::EnteredThisTurn {
                who: ObjectRef::Source,
            },
        } => Some("this land entered this turn".into()),
        Condition::Atom {
            pred: CondPred::Controls { filter },
        } => emit_controls(filter),
        Condition::Atom {
            pred:
                CondPred::HasCastThisTurn {
                    who: PlayerSubject::Opponent,
                    ..
                },
        } => Some("an opponent has cast a spell this turn".into()),
        _ => None,
    }
}

fn emit_controls(filter: &ObjectMatch) -> Option<String> {
    let ch = &filter.characteristics;
    if ch.types == ["land".to_string()]
        && ch.supertypes.iter().any(|s| s.eq_ignore_ascii_case("Basic"))
        && filter.context.controller == Some(ControllerRef::You)
    {
        return Some("you control a basic land".into());
    }
    if ch.types == ["creature".to_string()]
        && matches!(ch.toughness, Some(NumPred::Gte { n: 4 }))
        && filter.context.controller == Some(ControllerRef::You)
    {
        return Some("you control a creature with toughness 4 or greater".into());
    }
    None
}

#[cfg(test)]
#[path = "../../tests_unit/compile/activation.rs"]
mod tests;

use crate::ir::activation::{
    ActivationInstructions, ActivationTiming, FreqWindow, Frequency,
};
use crate::ir::{Speed, StepOrPhase, TurnWhose};

#[test]
fn as_sorcery_timing_roundtrips() {
    let a = ActivationInstructions {
        timing: Some(ActivationTiming::AsSpeed {
            speed: Speed::Sorcery,
        }),
        only_if: None,
        frequency: None,
    };
    let v = serde_json::to_value(&a).unwrap();
    assert_eq!(v["timing"]["kind"], "as_speed");
    assert_eq!(v["timing"]["speed"], "sorcery");
    let back: ActivationInstructions = serde_json::from_value(v).unwrap();
    assert_eq!(back, a);
}

#[test]
fn once_each_turn_frequency_roundtrips() {
    let f = Frequency::AtMost {
        n: 1,
        per: FreqWindow::Each {
            step: StepOrPhase::Turn,
            whose: TurnWhose::Active,
        },
    };
    let v = serde_json::to_value(&f).unwrap();
    assert_eq!(v["kind"], "at_most");
    assert_eq!(v["n"], 1);
    let back: Frequency = serde_json::from_value(v).unwrap();
    assert_eq!(back, f);
}

#[test]
fn during_your_turn_timing_roundtrips() {
    let t = ActivationTiming::During {
        step: StepOrPhase::Turn,
        whose: TurnWhose::You,
    };
    let v = serde_json::to_value(&t).unwrap();
    assert_eq!(v["kind"], "during");
    assert_eq!(v["whose"], "you");
    let back: ActivationTiming = serde_json::from_value(v).unwrap();
    assert_eq!(back, t);
}

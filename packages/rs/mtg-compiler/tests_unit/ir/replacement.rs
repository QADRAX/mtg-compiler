use crate::ir::*;

#[test]
fn enters_battlefield_replacement_roundtrips() {
    let ab = Ability::ReplacementEffect {
        when: ReplacementEvent::EntersBattlefield {
            who: EventSubject::source(),
        },
        choices: vec![],
        effects: vec![Effect::EntersTapped],
        resolution: ResolutionKind::StaticContinuous,
    };
    let v = serde_json::to_value(&ab).unwrap();
    assert_eq!(v["kind"], "replacement_effect");
    assert_eq!(v["when"]["kind"], "enters_battlefield");
    assert_eq!(v["when"]["who"]["kind"], "ref");
    assert_eq!(v["when"]["who"]["object"]["kind"], "source");
    assert!(v.get("choices").is_none());
    let back: Ability = serde_json::from_value(v).unwrap();
    assert_eq!(back, ab);
}

#[test]
fn replacement_choice_color_roundtrips() {
    let ab = Ability::ReplacementEffect {
        when: ReplacementEvent::EntersBattlefield {
            who: EventSubject::source(),
        },
        choices: vec![ReplacementChoice::Color],
        effects: vec![Effect::EntersTapped],
        resolution: ResolutionKind::StaticContinuous,
    };
    let v = serde_json::to_value(&ab).unwrap();
    assert_eq!(v["choices"][0]["kind"], "color");
    let back: Ability = serde_json::from_value(v).unwrap();
    assert_eq!(back, ab);
}

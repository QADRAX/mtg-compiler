use super::*;
use crate::ir::{Ability, AsPermanent, Effect, ObjectState, PlayLine, Speed, Target, TargetFilter};

fn dummy_permanent(abilities: Vec<Ability>) -> PlayLine {
    PlayLine::cast_permanent(
        None,
        crate::ir::Costs::from_card(None, 0.0, vec![]),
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
            abilities,
        ),
        None,
    )
}

#[test]
fn opaque_create_token_emits() {
    // Opaque create is now Unknown — diagnostic is unknown_effect.
    let pl = dummy_permanent(vec![Ability::SagaChapter {
        chapter: 1,
        effects: vec![Effect::create_token_opaque("Create two goblins")],
    }]);
    let diags = collect_opaque(&pl, "Test");
    assert_eq!(diags.len(), 1);
    assert_eq!(diags[0].code, "parse.unknown_effect");
}

#[test]
fn any_target_damage_not_opaque() {
    let pl = dummy_permanent(vec![Ability::SpellAbility {
        effects: Some(vec![Effect::Damage {
            amount: 2,
            x: None,
            targets: vec![Target::Target {
                filter: TargetFilter::any_target(),
            }],
            recipients: vec![],
            dealer: None,
        }]),
        modal: None,
        resolution: crate::ir::ResolutionKind::UsesStack,
    }]);
    assert!(collect_opaque(&pl, "Shock").is_empty());
}

#[test]
fn non_any_target_damage_is_opaque() {
    let pl = dummy_permanent(vec![Ability::SagaChapter {
        chapter: 2,
        effects: vec![Effect::Damage {
            amount: 2,
            x: None,
            targets: vec![Target::Target {
                filter: TargetFilter {
                    any_target: None,
                    other: false,
                    np: Default::default(),
                },
            }],
            recipients: vec![],
            dealer: None,
        }],
    }]);
    assert_eq!(collect_opaque(&pl, "Saga").len(), 1);
}

#[test]
fn unknown_effect_emits_diagnostic() {
    let pl = dummy_permanent(vec![Ability::TriggeredAbility {
        name: None,
        when: None,
        condition: None,
        restrictions: vec![],
        effects: vec![Effect::Unknown],
        modal: None,
        limits: None,
        resolution: crate::ir::ResolutionKind::UsesStack,
    }]);
    let diags = collect_opaque(&pl, "Absorbing");
    assert_eq!(diags.len(), 1);
    assert_eq!(diags[0].code, "parse.unknown_effect");
}

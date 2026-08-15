use super::*;
use crate::ir::{Ability, AsPermanent, Effect, ObjectRef, ObjectState, PlayLine, Speed, Target, TargetFilter};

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
            },
            abilities,
        ),
        None,
    )
}


#[test]
fn opaque_create_token_emits() {
    let pl = dummy_permanent(vec![Ability::SagaChapter {
        chapter: 1,
        effects: vec![Effect::create_token_opaque("Create two goblins")],
        oracle_paragraph: None,
    }]);
    let diags = collect_opaque(&pl, "Test");
    assert_eq!(diags.len(), 1);
    assert_eq!(diags[0].code, "parse.opaque_effect");
    assert!(diags[0].path.as_deref().unwrap().contains("effects[0]"));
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
        oracle_paragraph: None,
    }]);
    assert!(collect_opaque(&pl, "Shock").is_empty());
}

#[test]
fn text_filter_damage_is_opaque() {
    let pl = dummy_permanent(vec![Ability::SagaChapter {
        chapter: 2,
        effects: vec![Effect::Damage {
            amount: 2,
            x: None,
            targets: vec![Target::Target {
                filter: TargetFilter {
                    any_target: None,
                    text: Some("each creature".into()),
                },
            }],
            recipients: vec![],
            dealer: None,
        }],
        oracle_paragraph: None,
    }]);
    assert_eq!(collect_opaque(&pl, "Saga").len(), 1);
}

#[test]
fn becomes_copy_keep_text_is_opaque() {
    let pl = dummy_permanent(vec![Ability::TriggeredAbility {
        name: None,
        when: None,
        condition: None,
        restrictions: vec![],
        effects: vec![Effect::BecomesCopy {
            subject: None,
            spec: crate::ir::CopySpec {
                source: ObjectRef::filter_text("target artifact"),
                except: Default::default(),
                duration: None,
            },
            text: Some("until your next turn, it becomes a copy of target artifact".into()),
        }],
        modal: None,
        limits: None,
        oracle_paragraph: None,
    }]);
    let diags = collect_opaque(&pl, "Absorbing");
    assert_eq!(diags.len(), 1);
    assert_eq!(diags[0].code, "parse.keep_text_effect");
    assert!(diags[0].snippet.as_deref().unwrap().contains("becomes a copy"));
}

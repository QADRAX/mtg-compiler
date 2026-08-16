use super::*;

#[test]
fn object_ref_source_roundtrips() {
    let r = ObjectRef::Source;
    let v = serde_json::to_value(&r).unwrap();
    assert_eq!(v["kind"], "source");
    let back: ObjectRef = serde_json::from_value(v).unwrap();
    assert_eq!(back, ObjectRef::Source);
}

#[test]
fn object_ref_same_as_exiled_by_effect_roundtrips() {
    let r = ObjectRef::SameAs {
        role: DiscourseRole::ExiledByEffect,
        filter: ObjectMatch {
            kind: ObjectKind::Card,
            ..ObjectMatch::default()
        },
    };
    let v = serde_json::to_value(&r).unwrap();
    assert_eq!(v["kind"], "same_as");
    assert_eq!(v["role"], "exiled_by_effect");
    assert_eq!(v["filter"]["kind"], "card");
    let back: ObjectRef = serde_json::from_value(v).unwrap();
    assert_eq!(back, r);
}

#[test]
fn from_printed_that_card_is_same_as_exiled_by_effect() {
    assert!(matches!(
        ObjectRef::from_printed("that card"),
        ObjectRef::SameAs {
            role: DiscourseRole::ExiledByEffect,
            filter,
        } if matches!(filter.kind, ObjectKind::Card) && filter.zone.is_none()
    ));
}

#[test]
fn from_printed_that_creature_is_same_as_event_subject() {
    assert!(matches!(
        ObjectRef::from_printed("that creature"),
        ObjectRef::SameAs {
            role: DiscourseRole::EventSubject,
            filter,
        } if filter.characteristics.types == ["creature"]
    ));
}

#[test]
fn from_printed_those_creatures_is_same_as_targeted_by_spell() {
    assert!(matches!(
        ObjectRef::from_printed("those creatures"),
        ObjectRef::SameAs {
            role: DiscourseRole::TargetedBySpell,
            filter,
        } if filter.characteristics.types == ["creature"] && filter.context.bare_plural
    ));
}

#[test]
fn from_printed_the_exiled_card_is_same_as_exiled_zone() {
    assert!(matches!(
        ObjectRef::from_printed("the exiled card"),
        ObjectRef::SameAs {
            role: DiscourseRole::ExiledByEffect,
            filter,
        } if matches!(filter.kind, ObjectKind::Card) && filter.zone == Some(Zone::Exile)
    ));
}

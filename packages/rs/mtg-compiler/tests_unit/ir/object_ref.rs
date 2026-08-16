use super::*;
use crate::ir::EventSubject;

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
fn object_ref_same_as_created_by_effect_roundtrips() {
    let r = ObjectRef::SameAs {
        role: DiscourseRole::CreatedByEffect,
        filter: ObjectMatch {
            characteristics: Characteristics {
                types: vec!["creature".into()],
                ..Characteristics::default()
            },
            ..ObjectMatch::default()
        },
    };
    let v = serde_json::to_value(&r).unwrap();
    assert_eq!(v["kind"], "same_as");
    assert_eq!(v["role"], "created_by_effect");
    assert_eq!(v["filter"]["characteristics"]["types"][0], "creature");
    let back: ObjectRef = serde_json::from_value(v).unwrap();
    assert_eq!(back, r);
}

#[test]
fn from_printed_it_is_same_as_created_by_effect() {
    assert!(matches!(
        ObjectRef::from_printed("it"),
        ObjectRef::SameAs {
            role: DiscourseRole::CreatedByEffect,
            filter,
        } if filter.characteristics.types == ["creature"]
    ));
}

#[test]
fn old_printed_object_ref_kinds_are_rejected() {
    for kind in ["it", "that", "those", "the"] {
        let v = serde_json::json!({ "kind": kind });
        assert!(
            serde_json::from_value::<ObjectRef>(v).is_err(),
            "{kind} must not deserialize"
        );
    }
}

#[test]
fn object_ref_this_kind_is_rejected() {
    let v = serde_json::json!({ "kind": "this" });
    assert!(
        serde_json::from_value::<ObjectRef>(v).is_err(),
        "kind this must not deserialize as ObjectRef"
    );
}

#[test]
fn event_subject_source_name_kind_is_rejected() {
    let v = serde_json::json!({ "kind": "source_name" });
    assert!(
        serde_json::from_value::<EventSubject>(v).is_err(),
        "kind source_name must not deserialize as EventSubject"
    );
}

#[test]
fn event_subject_source_ref_roundtrips() {
    let s = EventSubject::source();
    let v = serde_json::to_value(&s).unwrap();
    assert_eq!(v["kind"], "ref");
    assert_eq!(v["object"]["kind"], "source");
    let back: EventSubject = serde_json::from_value(v).unwrap();
    assert_eq!(back, s);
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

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

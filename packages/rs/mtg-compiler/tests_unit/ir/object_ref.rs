use super::*;

#[test]
fn object_ref_source_roundtrips() {
    let r = ObjectRef::Source;
    let v = serde_json::to_value(&r).unwrap();
    assert_eq!(v["kind"], "source");
    let back: ObjectRef = serde_json::from_value(v).unwrap();
    assert_eq!(back, ObjectRef::Source);
}

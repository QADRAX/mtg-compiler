use super::*;
use crate::ir::{CharacteristicKey, ObjectRef, XDef};

#[test]
fn duration_until_eot_json() {
    let d = Duration::UntilEndOfTurn;
    let v = serde_json::to_value(&d).unwrap();
    assert_eq!(v, serde_json::json!({ "kind": "until_end_of_turn" }));
    assert_eq!(serde_json::from_value::<Duration>(v).unwrap(), d);
}

#[test]
fn xdef_toughness_of_this() {
    let x = XDef::Characteristic {
        of: ObjectRef::this(),
        which: CharacteristicKey::Toughness,
    };
    let v = serde_json::to_value(&x).unwrap();
    assert_eq!(v["kind"], "characteristic");
    assert_eq!(v["which"], "toughness");
}

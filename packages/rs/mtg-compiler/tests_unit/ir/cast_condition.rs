use super::*;

#[test]
fn additional_paid_teamwork_json() {
    let c = CastCondition::additional_paid("teamwork");
    let v = serde_json::to_value(&c).unwrap();
    assert_eq!(v["kind"], "additional_paid");
    assert_eq!(v["id"], "teamwork");
    assert_eq!(serde_json::from_value::<CastCondition>(v).unwrap(), c);
}

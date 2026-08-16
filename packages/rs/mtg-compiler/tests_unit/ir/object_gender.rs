use super::*;

#[test]
fn grammatical_gender_roundtrips_and_omits_none() {
    let mut s = ObjectState {
        name: "Agent Maria Hill".into(),
        supertypes: vec!["Legendary".into()],
        types: vec!["creature".into()],
        subtypes: vec!["Human".into()],
        power: Some("2".into()),
        toughness: Some("1".into()),
        loyalty: None,
        defense: None,
        colors: Some(vec!["W".into()]),
        keywords: vec![],
        grammatical_gender: Some(GrammaticalGender::Feminine),
    };
    let v = serde_json::to_value(&s).unwrap();
    assert_eq!(v["grammaticalGender"], "feminine");
    let back: ObjectState = serde_json::from_value(v).unwrap();
    assert_eq!(back.grammatical_gender, Some(GrammaticalGender::Feminine));

    s.grammatical_gender = None;
    let v2 = serde_json::to_value(&s).unwrap();
    assert!(v2.get("grammaticalGender").is_none());
}

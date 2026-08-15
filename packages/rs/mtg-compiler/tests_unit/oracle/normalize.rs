use super::*;

#[test]
fn strips_reminders_and_empty_text() {
    let card = CardOracle {
        oracle_key: "X".into(),
        name: "X".into(),
        mana_cost: Some("{G}".into()),
        cmc: Some(1.0),
        type_line: Some("Creature — Bear".into()),
        oracle_text: Some("Flying (This creature can't be blocked.)\n".into()),
        colors: Some(vec!["G".into()]),
        color_identity: vec!["G".into()],
        keywords: vec!["Flying".into()],
        power: Some("1".into()),
        toughness: Some("1".into()),
        loyalty: None,
        defense: None,
        layout: "normal".into(),
        faces: None,
    };
    let n = normalize_oracle(&card);
    assert_eq!(n.oracle_text.as_deref(), Some("Flying"));
}

#[test]
fn empty_string_oracle_becomes_none() {
    let card = CardOracle {
        oracle_key: "Grizzly Bears".into(),
        name: "Grizzly Bears".into(),
        mana_cost: Some("{1}{G}".into()),
        cmc: Some(2.0),
        type_line: Some("Creature — Bear".into()),
        oracle_text: Some("".into()),
        colors: Some(vec!["G".into()]),
        color_identity: vec!["G".into()],
        keywords: vec![],
        power: Some("2".into()),
        toughness: Some("2".into()),
        loyalty: None,
        defense: None,
        layout: "normal".into(),
        faces: None,
    };
    assert_eq!(normalize_oracle(&card).oracle_text, None);
}

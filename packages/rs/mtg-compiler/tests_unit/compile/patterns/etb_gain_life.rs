use super::*;
use crate::oracle::CardOracle;

fn land() -> CardOracle {
    CardOracle {
        oracle_key: "X".into(),
        name: "X".into(),
        mana_cost: None,
        cmc: Some(0.0),
        type_line: Some("Land".into()),
        oracle_text: None,
        colors: None,
        color_identity: vec![],
        keywords: vec![],
        power: None,
        toughness: None,
        loyalty: None,
        defense: None,
        layout: "normal".into(),
        faces: None,
    }
}

#[test]
fn parses_gain_1() {
    let c = land();
    let ctx = PatternCtx { card: &c };
    let m = try_parse("", "When this land enters, you gain 1 life.", &ctx).unwrap();
    assert_eq!(m.abilities.len(), 1);
}

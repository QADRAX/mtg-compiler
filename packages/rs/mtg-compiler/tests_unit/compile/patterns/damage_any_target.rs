use super::*;
use crate::oracle::CardOracle;

fn shock_ctx() -> CardOracle {
    CardOracle {
        oracle_key: "Shock".into(),
        name: "Shock".into(),
        mana_cost: Some("{R}".into()),
        cmc: Some(1.0),
        type_line: Some("Instant".into()),
        oracle_text: None,
        colors: Some(vec!["R".into()]),
        color_identity: vec!["R".into()],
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
fn parses_shock() {
    let card = shock_ctx();
    let pctx = PatternCtx { card: &card };
    let m = try_parse("", "Shock deals 2 damage to any target.", &pctx).unwrap();
    assert_eq!(m.abilities.len(), 1);
}

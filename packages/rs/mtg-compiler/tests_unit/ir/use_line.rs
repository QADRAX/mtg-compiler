use super::*;
use crate::ir::CostCombo;
use crate::oracle::CardOracle;

#[test]
fn flashback_useline_roundtrips() {
    let u = UseLine::flashback(CostCombo::mana("{2}{U}"));
    let v = serde_json::to_value(&u).unwrap();
    assert_eq!(v["kind"], "cast_alt");
    assert_eq!(v["mechanism"]["kind"], "flashback");
    assert_eq!(v["from"], "graveyard");
    assert_eq!(v["cost"]["kind"], "atom");
    let back: UseLine = serde_json::from_value(v).unwrap();
    assert_eq!(back, u);
}

#[test]
fn flashback_decompiles_from_typed_use_line() {
    let card: CardOracle = serde_json::from_value(serde_json::json!({
        "oracleKey": "Think Twice",
        "name": "Think Twice",
        "manaCost": "{1}{U}",
        "cmc": 2.0,
        "typeLine": "Instant",
        "oracleText": "Draw a card.\nFlashback {2}{U}",
        "colorIdentity": ["U"],
        "keywords": ["Flashback"],
        "layout": "normal"
    }))
    .unwrap();

    assert!(crate::round_trip_ok(&card).unwrap());
}

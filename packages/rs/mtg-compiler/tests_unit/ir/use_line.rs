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
fn basic_landcycling_useline_roundtrips() {
    let u = UseLine::basic_landcycling(CostCombo::mana("{1}{G}"));
    let v = serde_json::to_value(&u).unwrap();
    assert_eq!(v["kind"], "activate_in_hand");
    assert_eq!(v["mechanism"]["kind"], "basic_landcycling");
    assert_eq!(v["from"], "hand");
    assert_eq!(v["cost"]["kind"], "atom");
    assert_eq!(v["cost"]["atom"]["kind"], "mana");
    assert_eq!(v["cost"]["atom"]["cost"], "{1}{G}");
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

#[test]
fn basic_landcycling_decompiles_from_typed_use_line() {
    let card: CardOracle = serde_json::from_value(serde_json::json!({
        "oracleKey": "Sylvan Reclamation",
        "name": "Sylvan Reclamation",
        "manaCost": "{3}{G}{W}",
        "cmc": 5.0,
        "typeLine": "Instant",
        "colorIdentity": ["G", "W"],
        "layout": "normal"
    }))
    .unwrap();

    let mut compiled = crate::compile(&card).unwrap();
    compiled.graph.use_lines = Some(vec![UseLine::basic_landcycling(CostCombo::mana("{2}"))]);

    let decompiled = crate::decompile(&compiled.graph).unwrap();
    assert_eq!(
        decompiled.oracle_text.as_deref(),
        Some("Basic landcycling {2}")
    );
}

#[test]
fn multiface_use_line_decompiles_only_on_its_source_face() {
    let card: CardOracle = serde_json::from_value(serde_json::json!({
        "oracleKey": "Front // Back",
        "name": "Front // Back",
        "cmc": 2.0,
        "typeLine": "Instant // Sorcery",
        "colorIdentity": ["U"],
        "layout": "modal_dfc",
        "faces": [
            {
                "name": "Front",
                "manaCost": "{1}{U}",
                "typeLine": "Instant",
                "oracleText": "Flashback {2}{U}",
                "keywords": ["Flashback"]
            },
            {
                "name": "Back",
                "manaCost": "{2}{U}",
                "typeLine": "Sorcery"
            }
        ]
    }))
    .unwrap();

    let compiled = crate::compile(&card).unwrap();
    let decompiled = crate::decompile(&compiled.graph).unwrap();
    let faces = decompiled.faces.unwrap();
    assert_eq!(faces[0].oracle_text.as_deref(), Some("Flashback {2}{U}"));
    assert_eq!(faces[1].oracle_text, None);
}

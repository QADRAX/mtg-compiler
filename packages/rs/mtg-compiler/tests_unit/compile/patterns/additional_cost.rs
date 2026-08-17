use super::*;

#[test]
fn try_parse_discard_or_pay() {
    let card = crate::oracle::CardOracle {
        oracle_key: "Test".into(),
        name: "Test".into(),
        mana_cost: None,
        cmc: Some(1.0),
        type_line: Some("Instant".into()),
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
    };
    let pctx = PatternCtx { card: &card };
    let text = "As an additional cost to cast this spell, discard a card or pay {2}.";
    let m = try_parse(text, text, &pctx).expect("additional cost");
    let combo = m.cost_patch.and_then(|p| p.additional_combo).expect("combo");
    assert!(!combo.has_unknown());
    assert!(matches!(combo, crate::ir::CostCombo::Or { .. }));
}

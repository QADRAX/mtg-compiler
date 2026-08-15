use crate::compile::patterns::{try_match_paragraph, PatternCtx};
use crate::ir::Ability;
use crate::oracle::CardOracle;

#[test]
fn keyword_line_drops_reminder() {
    let card = CardOracle {
        oracle_key: "Agent of Atlas".into(),
        name: "Agent of Atlas".into(),
        mana_cost: Some("{1}{W}".into()),
        cmc: Some(2.0),
        type_line: Some("Creature — Human Spy Hero".into()),
        oracle_text: Some(
            "Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)"
                .into(),
        ),
        colors: Some(vec!["W".into()]),
        color_identity: vec!["W".into()],
        keywords: vec!["Prowess".into()],
        power: Some("2".into()),
        toughness: Some("2".into()),
        loyalty: None,
        defense: None,
        layout: "normal".into(),
        faces: None,
    };
    let para = card.oracle_text.as_deref().unwrap();
    let ctx = PatternCtx { card: &card };
    let (m, _) = try_match_paragraph(para, &ctx).unwrap();
    let kw = m.abilities.iter().find_map(|a| match a {
        Ability::KeywordAbility { keyword } => Some(keyword.as_str()),
        Ability::KeywordAbilities { keywords } => keywords.first().map(|s| s.as_str()),
        _ => None,
    });
    assert_eq!(kw, Some("prowess"));
    assert!(m
        .abilities
        .iter()
        .all(|a| !matches!(a, Ability::KeywordLine { .. })));
}

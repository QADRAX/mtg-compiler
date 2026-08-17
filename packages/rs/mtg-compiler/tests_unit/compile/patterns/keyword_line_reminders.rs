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
        .all(|a| !matches!(a, Ability::Unknown { .. })));
}

#[test]
fn keyword_line_sneak_mana_drops_reminder() {
    let card = CardOracle {
        oracle_key: "Elektra, Daughter of the Hand".into(),
        name: "Elektra, Daughter of the Hand".into(),
        mana_cost: Some("{2}{B}{B}".into()),
        cmc: Some(4.0),
        type_line: Some("Legendary Creature — Human Ninja Villain".into()),
        oracle_text: Some(
            "Sneak {1}{B}{B} (You may cast this spell for {1}{B}{B} if you also return an unblocked attacker you control to hand during the declare blockers step. She enters tapped and attacking.)"
                .into(),
        ),
        colors: Some(vec!["B".into()]),
        color_identity: vec!["B".into()],
        keywords: vec!["Sneak".into()],
        power: Some("3".into()),
        toughness: Some("3".into()),
        loyalty: None,
        defense: None,
        layout: "normal".into(),
        faces: None,
    };
    let para = card.oracle_text.as_deref().unwrap();
    let ctx = PatternCtx { card: &card };
    let (m, _) = try_match_paragraph(para, &ctx).unwrap();
    match &m.abilities[..] {
        [Ability::KeywordAbility { keyword }] => {
            assert_eq!(keyword, "sneak_{1}{B}{B}");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn elektra_sneak_is_keyword_ability() {
    let card = CardOracle {
        oracle_key: "Elektra, Daughter of the Hand".into(),
        name: "Elektra, Daughter of the Hand".into(),
        mana_cost: Some("{2}{B}{B}".into()),
        cmc: Some(4.0),
        type_line: Some("Legendary Creature — Human Ninja Villain".into()),
        oracle_text: Some(
            "Sneak {1}{B}{B} (You may cast this spell for {1}{B}{B} if you also return an unblocked attacker you control to hand during the declare blockers step. She enters tapped and attacking.)\nWhen Elektra enters, destroy target creature an opponent controls with power 3 or less."
                .into(),
        ),
        colors: Some(vec!["B".into()]),
        color_identity: vec!["B".into()],
        keywords: vec!["Sneak".into()],
        power: Some("3".into()),
        toughness: Some("3".into()),
        loyalty: None,
        defense: None,
        layout: "normal".into(),
        faces: None,
    };
    let compiled = crate::compile(&card).unwrap();
    let abs = compiled.graph.play_lines[0].ability_slice();
    match &abs[0] {
        Ability::KeywordAbility { keyword } => {
            assert_eq!(keyword, "sneak_{1}{B}{B}");
        }
        other => panic!("ability 0 {other:?}"),
    }
}

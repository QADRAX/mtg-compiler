use super::*;
use crate::oracle::CardOracle;

fn card_with_keywords(keywords: Vec<&str>) -> CardOracle {
    CardOracle {
        oracle_key: "Test".into(),
        name: "Test".into(),
        mana_cost: None,
        cmc: Some(1.0),
        type_line: Some("Creature".into()),
        oracle_text: None,
        colors: None,
        color_identity: vec![],
        keywords: keywords.into_iter().map(str::to_string).collect(),
        power: None,
        toughness: None,
        loyalty: None,
        defense: None,
        layout: "normal".into(),
        faces: None,
    }
}

#[test]
fn stamps_flying_skips_ability_word() {
    let card = card_with_keywords(vec!["Flying", "Avian Telepathy"]);
    let abs = keyword_abilities(&card);
    assert_eq!(abs.len(), 1);
    assert!(matches!(
        &abs[0],
        Ability::KeywordAbility { keyword } if keyword == "flying"
    ));
}

#[test]
fn skips_keyword_actions_even_if_listed() {
    let card = card_with_keywords(vec!["Flying", "Mill", "Treasure"]);
    let abs = keyword_abilities(&card);
    assert_eq!(abs.len(), 1);
}

#[test]
fn skips_keywords_only_inside_create_text() {
    let mut card = card_with_keywords(vec!["Trample"]);
    card.oracle_text = Some(
        "IV — Create Galactus, a legendary 16/16 black Elder Alien creature token with flying, trample, and \"Whenever Galactus attacks, destroy target land.\"".into(),
    );
    let abs = keyword_abilities(&card);
    assert!(abs.is_empty());
}


use super::*;

#[test]
fn split_avian_telepathy() {
    let (n, body) = split_ability_word("Avian Telepathy — When Falcon enters, draw a card.");
    assert_eq!(n.as_deref(), Some("Avian Telepathy"));
    assert!(body.starts_with("When Falcon"));
}

#[test]
fn split_leaves_plain_trigger() {
    let (n, body) = split_ability_word("When this creature enters, draw a card.");
    assert!(n.is_none());
    assert!(body.starts_with("When this"));
}

#[test]
fn split_mode_technopathy() {
    let (n, body) = split_mode_ability_word("Technopathy — Draw a card.");
    assert_eq!(n.as_deref(), Some("Technopathy"));
    assert_eq!(body, "Draw a card.");
}

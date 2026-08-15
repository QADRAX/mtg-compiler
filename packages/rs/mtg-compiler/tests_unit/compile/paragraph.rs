use super::*;

#[test]
fn strip_reminders_keeps_main_text() {
    assert_eq!(
        strip_reminders("Flying (This creature can't be blocked.)"),
        "Flying"
    );
}

#[test]
fn coalesce_joins_bullets() {
    let paras = vec![
        "Choose one.".into(),
        "• A.".into(),
        "• B.".into(),
        "Other.".into(),
    ];
    let out = coalesce_modal_paragraphs(&paras);
    assert_eq!(out.len(), 2);
    assert!(out[0].contains('•'));
}

#[test]
fn coalesce_joins_mid_sentence_choose() {
    let paras = vec![
        "When White Widow enters, choose one —".into(),
        "• Put a +1/+1 counter on each of up to two target creatures.".into(),
        "• Return target artifact or enchantment card from your graveyard to your hand.".into(),
    ];
    let out = coalesce_modal_paragraphs(&paras);
    assert_eq!(out.len(), 1);
    assert!(out[0].contains("choose one"));
    assert_eq!(out[0].matches('•').count(), 2);
}

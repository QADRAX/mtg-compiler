//! Oracle paragraph splitting (CR 113.2c / newline boundaries).

/// Splits oracle text into non-empty trimmed paragraphs.
pub fn split_paragraphs(oracle_text: &str) -> Vec<String> {
    oracle_text
        .split('\n')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

/// Removes parenthetical reminder text: `Foo (reminder.)` → `Foo`.
pub fn strip_reminders(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut depth = 0i32;
    for ch in text.chars() {
        match ch {
            '(' => depth += 1,
            ')' => depth = (depth - 1).max(0),
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// True when a paragraph introduces a modal choose (bullets may follow).
pub fn is_modal_header(p: &str) -> bool {
    if p.trim_start().starts_with('•') {
        return false;
    }
    let lower = p.to_ascii_lowercase();
    lower.contains("choose one")
        || lower.contains("choose two")
        || lower.contains("choose up to")
        || lower.contains("choose that many")
}

/// Joins modal headers with following `•` bullet paragraphs into one block.
pub fn coalesce_modal_paragraphs(paras: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < paras.len() {
        let p = &paras[i];
        if is_modal_header(p) {
            let mut block = p.clone();
            i += 1;
            while i < paras.len() && paras[i].trim_start().starts_with('•') {
                block.push('\n');
                block.push_str(&paras[i]);
                i += 1;
            }
            out.push(block);
        } else {
            out.push(p.clone());
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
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
}

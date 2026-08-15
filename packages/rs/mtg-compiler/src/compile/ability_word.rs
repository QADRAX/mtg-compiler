//! Ability-word prefix (`Title — body`) parsing.

/// Splits an ability-word prefix when present.
///
/// Returns `(Some(name), body)` for `Avian Telepathy — When …`, else `(None, s)`.
pub fn split_ability_word(s: &str) -> (Option<String>, &str) {
    let Some((left, right)) = s.split_once('—') else {
        return (None, s);
    };
    let l = left.trim();
    if l.contains(':') || l.len() > 48 {
        return (None, s);
    }
    let lu = l.to_ascii_uppercase();
    if is_roman(&lu) || l == "∞" {
        return (None, s);
    }
    let ll = l.to_ascii_lowercase();
    if ll.starts_with("choose ") {
        return (None, s);
    }
    (Some(l.to_string()), right.trim())
}

/// Mode-bullet variant (stricter length for `• Name — effects`).
pub fn split_mode_ability_word(s: &str) -> (Option<String>, &str) {
    let Some((left, right)) = s.split_once('—') else {
        return (None, s);
    };
    let l = left.trim();
    if l.contains(':') || l.len() > 32 {
        return (None, s);
    }
    let lu = l.to_ascii_uppercase();
    if is_roman(&lu) || l == "∞" {
        return (None, s);
    }
    (Some(l.to_string()), right.trim())
}

fn is_roman(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| matches!(c, 'I' | 'V' | 'X'))
}

#[cfg(test)]
#[path = "../../tests_unit/compile/ability_word.rs"]
mod tests;

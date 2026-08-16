//! Infer face `grammatical_gender` from source-anaphora pronouns in oracle text.

use crate::ir::GrammaticalGender;

/// Ability verbs that mark a gendered subject as the source (`she gains`, `he deals`).
const SOURCE_VERBS: &[&str] = &[
    "gains", "gets", "deals", "has", "becomes", "attacks", "blocks", "dies", "enters", "leaves",
    "fights", "can't", "doesn't", "connives",
];

const PT_KEYS: &[&str] = &["power", "toughness"];

/// Scans oracle for wave-1 source-anaphora gender cues.
///
/// Returns `(gender, conflict)`. Conflict (masculine + feminine) yields
/// `(None, true)` so compile can attach `parse.gender_conflict`.
pub fn infer_grammatical_gender(oracle_text: &str) -> (Option<GrammaticalGender>, bool) {
    let tokens = tokenize(oracle_text);
    let mut feminine = false;
    let mut masculine = false;
    let mut neuter = false;
    let mut seen_token = false;

    for pair in tokens.windows(2) {
        let a = pair[0].as_str();
        let b = pair[1].as_str();
        if a == "token" || b == "token" {
            seen_token = true;
        }
        if (a == "on" && b == "her") || (a == "her" && is_pt(b)) {
            feminine = true;
        }
        if (a == "on" && b == "him") || (a == "his" && is_pt(b)) {
            masculine = true;
        }
        if ((a == "on" && b == "it") && !seen_token) || (a == "its" && is_pt(b)) {
            neuter = true;
        }
        if a == "she" && is_source_verb(b) {
            feminine = true;
        }
        if a == "he" && is_source_verb(b) {
            masculine = true;
        }
    }

    if tokens.iter().any(|t| t == "hers") {
        feminine = true;
    }

    if feminine && masculine {
        (None, true)
    } else if feminine {
        (Some(GrammaticalGender::Feminine), false)
    } else if masculine {
        (Some(GrammaticalGender::Masculine), false)
    } else if neuter {
        (Some(GrammaticalGender::Neuter), false)
    } else {
        (None, false)
    }
}

fn is_pt(word: &str) -> bool {
    PT_KEYS.contains(&word)
}

fn is_source_verb(word: &str) -> bool {
    SOURCE_VERBS.contains(&word)
}

/// Lowercase alphabetic tokens; apostrophes stay inside a word (`can't`).
fn tokenize(s: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut cur = String::new();
    for c in s.chars() {
        if c.is_ascii_alphabetic() || c == '\'' {
            cur.push(c.to_ascii_lowercase());
        } else if !cur.is_empty() {
            tokens.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }
    tokens
}

#[cfg(test)]
#[path = "../../tests_unit/compile/gender.rs"]
mod tests;

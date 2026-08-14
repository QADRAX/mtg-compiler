//! `This land enters tapped.` / `~ enters the battlefield tapped.`

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect};

/// Parses enters-tapped replacement text.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase().trim_end_matches('.').to_string();
    let ok = lower == "this land enters tapped"
        || lower == "this creature enters tapped"
        || lower == "this permanent enters tapped"
        || lower.ends_with(" enters the battlefield tapped")
        || lower.ends_with(" enters tapped");
    if !ok {
        return None;
    }
    // Avoid matching unrelated “… enters tapped” mid-sentence abilities with costs.
    if lower.contains(':') {
        return None;
    }
    Some(PatternMatch::abilities(
        "",
        vec![Ability::ReplacementEffect {
            when: "enters".into(),
            effects: vec![Effect::EntersTapped],
                    oracle_paragraph: None,
        }],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::CardOracle;

    fn land() -> CardOracle {
        CardOracle {
            oracle_key: "X".into(),
            name: "X".into(),
            mana_cost: None,
            cmc: Some(0.0),
            type_line: Some("Land".into()),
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
        }
    }

    #[test]
    fn parses_this_land_enters_tapped() {
        let c = land();
        let ctx = PatternCtx { card: &c };
        assert!(try_parse("", "This land enters tapped.", &ctx).is_some());
    }
}

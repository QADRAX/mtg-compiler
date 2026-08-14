//! Generic When/Whenever/At-the-beginning triggers (ability-word optional).

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect};

/// Parses unmatched triggered abilities into a typed frame + best-effort effects.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let body = strip_ability_word(stripped);
    let lower = body.to_ascii_lowercase();
    let when = if lower.starts_with("whenever ") {
        when_slug(&lower["whenever ".len()..])
    } else if lower.starts_with("when ") {
        when_slug(&lower["when ".len()..])
    } else if lower.starts_with("at the beginning of ") {
        when_slug(&lower["at the beginning of ".len()..])
    } else if lower.starts_with("at the beginning ") {
        when_slug(&lower["at the beginning ".len()..])
    } else {
        return None;
    };

    let effects = payoff_effects(body);
    Some(PatternMatch::abilities(
        "",
        vec![Ability::TriggeredAbility {
            when: Some(when),
            effects,
            modal: None,
                    oracle_paragraph: None,
        }],
    ))
}

fn strip_ability_word(s: &str) -> &str {
    let Some((left, right)) = s.split_once('—') else {
        return s;
    };
    let l = left.trim();
    if l.contains(':') || l.len() > 48 {
        return s;
    }
    let lu = l.to_ascii_uppercase();
    if is_roman(&lu) || l == "∞" {
        return s;
    }
    // Avoid stripping "Choose one —" style (handled elsewhere).
    let ll = l.to_ascii_lowercase();
    if ll.starts_with("choose ") {
        return s;
    }
    right.trim()
}

fn is_roman(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| matches!(c, 'I' | 'V' | 'X'))
}

fn when_slug(after: &str) -> String {
    let stop = after
        .find(',')
        .or_else(|| after.find('.'))
        .unwrap_or(after.len().min(48));
    let chunk = after[..stop].trim();
    let mut out = String::new();
    for (i, w) in chunk.split_whitespace().take(6).enumerate() {
        if i > 0 {
            out.push('_');
        }
        for c in w.chars() {
            if c.is_ascii_alphanumeric() {
                out.push(c.to_ascii_lowercase());
            }
        }
    }
    if out.is_empty() {
        "trigger".into()
    } else {
        out
    }
}

fn payoff_effects(body: &str) -> Vec<Effect> {
    let lower = body.to_ascii_lowercase();
    let payoff = if let Some(idx) = body.find(',') {
        body[idx + 1..].trim().trim_end_matches('.')
    } else {
        body.trim().trim_end_matches('.')
    };
    let _ = lower;
    crate::compile::parse_effect_text(payoff)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::CardOracle;

    fn ctx() -> CardOracle {
        CardOracle {
            oracle_key: "Test".into(),
            name: "Test".into(),
            mana_cost: None,
            cmc: Some(1.0),
            type_line: Some("Creature".into()),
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
    fn parses_enrage() {
        let card = ctx();
        let pctx = PatternCtx { card: &card };
        let text =
            "Enrage — Whenever Red Hulk is dealt damage, put two +1/+1 counters on him.";
        let m = try_parse(text, text, &pctx).unwrap();
        assert!(matches!(
            &m.abilities[0],
            Ability::TriggeredAbility { when: Some(w), .. } if w.contains("dealt")
        ));
    }
}

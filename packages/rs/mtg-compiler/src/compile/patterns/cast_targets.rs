//! `Whenever you cast a spell that targets …`

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect};

/// Parses cast-a-spell-that-targets triggers.
pub fn try_parse(_raw: &str, stripped: &str, ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    let prefix = "whenever you cast a spell that targets ";
    if !lower.starts_with(prefix) {
        return None;
    }
    let after_prefix = &stripped[prefix.len()..];
    let (filter, payoff) = after_prefix.split_once(", ")?;
    let effects = parse_payoff(payoff, ctx.card.name.as_str()).unwrap_or_else(|| {
        crate::compile::parse_effect_text(after_prefix.trim().trim_end_matches('.'))
    });
    Some(PatternMatch::abilities(
        "",
        vec![Ability::TriggeredAbility {
            when: Some(format!("cast_spell_targets_{}", slug(filter.trim()))),
            effects,
            modal: None,
                    oracle_paragraph: None,
        }],
    ))
}

fn slug(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect::<String>()
        .trim_matches('_')
        .to_string()
}

fn parse_payoff(payoff: &str, card_name: &str) -> Option<Vec<Effect>> {
    let mut effects = Vec::new();
    let mut rem = payoff.trim().trim_end_matches('.').to_string();
    let rem_l = rem.to_ascii_lowercase();

    if rem_l.starts_with("put a +1/+1 counter on ") {
        let orig_rest = &rem["put a +1/+1 counter on ".len()..];
        let (target, next) = match orig_rest.split_once('.') {
            Some((t, n)) => (t.trim(), n.trim()),
            None => (orig_rest.trim(), ""),
        };
        let on = if target.eq_ignore_ascii_case(card_name)
            || target.eq_ignore_ascii_case("this creature")
            || target.eq_ignore_ascii_case("it")
        {
            "self"
        } else {
            target
        };
        effects.push(Effect::PutCounters {
            counter: "+1/+1".into(),
            amount: 1,
            on: on.into(),
        });
        rem = next.to_string();
    }

    let rem_l = rem.to_ascii_lowercase();
    if let Some(rest) = rem_l.strip_prefix("scry ") {
        let n: i64 = rest
            .split_whitespace()
            .next()?
            .trim_end_matches('.')
            .parse()
            .ok()?;
        effects.push(Effect::Scry { amount: n });
        rem.clear();
    }

    if effects.is_empty() {
        None
    } else {
        let _ = rem;
        Some(effects)
    }
}

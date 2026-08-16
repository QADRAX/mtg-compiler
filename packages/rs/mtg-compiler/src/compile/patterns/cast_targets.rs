//! `Whenever you cast a spell that targets …`

use crate::compile::patterns::{parse_trigger_np, PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect, ObjectFilter, ObjectRef, TriggerPred};

/// Parses cast-a-spell-that-targets triggers.
pub fn try_parse(_raw: &str, stripped: &str, ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    let prefix = "whenever you cast ";
    if !lower.starts_with(prefix) {
        return None;
    }
    let after = &stripped[prefix.len()..];
    let after_l = after.to_ascii_lowercase();
    let targets_idx = after_l.find(" that targets ")?;
    let spell_raw = after[..targets_idx].trim();
    let after_targets = &after[targets_idx + " that targets ".len()..];
    let (target_raw, payoff) = after_targets.split_once(", ")?;

    let mut effects = parse_payoff(payoff, ctx.card.name.as_str()).unwrap_or_else(|| {
        crate::compile::parse_effect_text(payoff.trim().trim_end_matches('.'))
    });
    super::triggered_generic::fix_source_name_payoff_refs(
        &mut effects,
        payoff,
        ctx.card.name.as_str(),
    );

    let target = parse_trigger_np(&target_raw.to_ascii_lowercase(), target_raw.trim())?;
    let spell = parse_spell_np(spell_raw)?;
    let when = TriggerPred::cast_spell_targeting(spell.unwrap_or_default(), target);
    Some(PatternMatch::abilities(
        "",
        vec![Ability::triggered(when, effects)],
    ))
}

/// `None` = bare “a spell”; `Some(filter)` = typed/subtype spell.
fn parse_spell_np(raw: &str) -> Option<Option<ObjectFilter>> {
    let lower = raw.trim().to_ascii_lowercase();
    if lower == "a spell" || lower == "spell" {
        return Some(None);
    }
    let rest = lower
        .strip_prefix("an ")
        .or_else(|| lower.strip_prefix("a "))
        .unwrap_or(lower.as_str());
    let kind = rest.strip_suffix(" spell")?.trim();
    if kind == "noncreature" {
        return Some(Some(ObjectFilter {
            characteristics: crate::ir::Characteristics {
                not_types: vec!["creature".into()],
                ..Default::default()
            },
            ..Default::default()
        }));
    }
    if kind == "instant or sorcery" {
        return Some(Some(ObjectFilter {
            characteristics: crate::ir::Characteristics {
                types: vec!["instant".into(), "sorcery".into()],
                ..Default::default()
            },
            ..Default::default()
        }));
    }
    let mut f = ObjectFilter::default();
    if matches!(
        kind,
        "instant" | "sorcery" | "creature" | "artifact" | "enchantment"
    ) {
        f.characteristics.types.push(kind.to_string());
    } else {
        let title = {
            let mut c = kind.chars();
            match c.next() {
                Some(ch) => ch.to_ascii_uppercase().to_string() + c.as_str(),
                None => kind.to_string(),
            }
        };
        f.characteristics.subtypes.push(title);
    }
    Some(Some(f))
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
        let on = if target.eq_ignore_ascii_case(card_name) {
            ObjectRef::Source
        } else if target.eq_ignore_ascii_case("this creature") {
            ObjectRef::source()
        } else if target.eq_ignore_ascii_case("it") {
            ObjectRef::Source
        } else {
            ObjectRef::filter_text(target)
        };
        effects.push(Effect::put_n_counters("+1/+1", on, 1));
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
        effects.push(Effect::keyword_action_amount("scry", n));
        rem.clear();
    }

    if effects.is_empty() {
        None
    } else {
        let _ = rem;
        Some(effects)
    }
}

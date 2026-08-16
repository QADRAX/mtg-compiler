//! `When this Equipment enters, attach it to target creature you control.` (+ optional follow-on)

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect, TriggerPred};

/// Parses Equipment ETB auto-attach (entire paragraph only).
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let trimmed = stripped.trim().trim_end_matches('.').trim();
    let lower = trimmed.to_ascii_lowercase();
    let (attach_to, rest) = if let Some(rest) =
        lower.strip_prefix("when this equipment enters, attach it to target creature you control")
    {
        ("target_creature_you_control", rest.trim())
    } else if let Some(rest) =
        lower.strip_prefix("when this equipment enters, attach it to target creature")
    {
        ("target_creature", rest.trim())
    } else {
        return None;
    };

    let mut effects = vec![Effect::Attach {
        to: attach_to.into(),
    }];
    if !rest.is_empty() {
        // Drop leading ". " / " "
        let follow = rest.trim_start_matches('.').trim();
        if !follow.is_empty() {
            // Recover original casing for the follow-on sentence.
            let lower_full = trimmed.to_ascii_lowercase();
            let idx = lower_full.find(follow)?;
            let orig_follow = trimmed[idx..].trim().trim_end_matches('.').trim();
            let extra = crate::compile::parse_effect_text_with_deixis(
                orig_follow,
                crate::ir::DiscourseRole::TargetedBySpell,
            );
            if extra.iter().any(|e| matches!(e, Effect::Unknown)) {
                return None;
            }
            effects.extend(extra);
        }
    }

    Some(PatternMatch::abilities(
        "",
        vec![Ability::triggered(TriggerPred::etb_this(), effects)],
    ))
}

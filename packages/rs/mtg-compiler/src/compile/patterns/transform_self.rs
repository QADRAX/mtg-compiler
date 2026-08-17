//! Transform self — activated or triggered.

use crate::compile::patterns::activated_generic;
use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect};

/// Parses `{cost}: Transform …` or narrative transform lines.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    if lower.contains(": transform ") {
        // Prefer generic activated parse for costs + Activate only…; force TransformPermanent effect.
        if let Some(Ability::ActivatedAbility {
            name,
            costs,
            activation,
            ..
        }) = activated_generic::parse_activated_line(stripped, None)
        {
            let after_colon = stripped.split_once(':')?.1.trim();
            let effect_l = after_colon.to_ascii_lowercase();
            let effect_head = effect_l
                .split(". activate only")
                .next()
                .unwrap_or(&effect_l)
                .split(" activate only")
                .next()
                .unwrap_or(&effect_l)
                .trim()
                .trim_end_matches('.');
            if effect_head.starts_with("transform ") {
                return Some(PatternMatch::abilities(
                    "",
                    vec![Ability::ActivatedAbility {
                        name,
                        costs,
                        effects: Some(vec![Effect::TransformPermanent]),
                        tags: None,
                        limits: None,
                        activation,
                        activate_reduction: None,
                        resolution: crate::ir::ResolutionKind::UsesStack,
                    }],
                ));
            }
        }
        return Some(PatternMatch::abilities("", vec![Ability::Unknown]));
    }
    if lower.starts_with("transform ")
        || lower.contains("return it to the battlefield transformed")
        || lower.contains("transform this")
    {
        return Some(PatternMatch::abilities(
            "",
            vec![Ability::TriggeredAbility {
                name: None,
                when: None,
                condition: None,
                restrictions: vec![],
                effects: vec![Effect::TransformPermanent],
                modal: None,
                limits: None,
                resolution: crate::ir::ResolutionKind::UsesStack,
            }],
        ));
    }
    None
}

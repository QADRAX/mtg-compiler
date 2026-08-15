//! Transform self — activated or triggered.

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect};

/// Parses `{cost}: Transform …` or narrative transform lines.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    if lower.contains(": transform ") {
        // Former Activate-only timing English is gone → ability Unknown.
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
            }],
        ));
    }
    None
}

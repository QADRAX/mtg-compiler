//! Transform self — activated or triggered.

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, ActivationCosts, Effect};

/// Parses `{cost}: Transform …` or narrative transform lines.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    if lower.contains(": transform ") {
        let colon = stripped.find(':')?;
        let cost = stripped[..colon].trim().to_string();
        return Some(PatternMatch::abilities(
            "",
            vec![Ability::ActivatedAbility {
                name: None,
                costs: Some(ActivationCosts::mana(cost)),
                effects: Some(vec![Effect::TransformPermanent { text: None }]),
                tags: None,
                limits: None,
                oracle_snippet: None,
                timing: Some("Activate only as a sorcery".into()),
                        oracle_paragraph: None,
        }],
        ));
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
                effects: vec![Effect::TransformPermanent {
                    text: Some(stripped.to_string()),
                }],
                modal: None,
                limits: None,
                oracle_paragraph: None,
            }],
        ));
    }
    None
}

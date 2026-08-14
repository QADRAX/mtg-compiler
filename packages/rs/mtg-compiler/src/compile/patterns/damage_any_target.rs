//! `NAME deals N damage to any target.`

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect, Target, TargetFilter};

/// Parses a one-shot damage-any-target spell ability.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    let needle = " deals ";
    let idx = lower.find(needle)?;
    let after = &stripped[idx + needle.len()..];
    let amount_end = after.find(' ')?;
    let amount: i64 = after[..amount_end].parse().ok()?;
    let rest = after[amount_end..].trim_start().to_ascii_lowercase();
    if !rest.starts_with("damage to any target") {
        return None;
    }
    Some(PatternMatch::abilities(
        "",
        vec![Ability::SpellAbility {
            effects: Some(vec![Effect::Damage {
                amount,
                targets: vec![Target::Target {
                    filter: TargetFilter::any_target(),
                }],
            }]),
            modal: None,
                    oracle_paragraph: None,
        }],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::CardOracle;

    fn shock_ctx() -> CardOracle {
        CardOracle {
            oracle_key: "Shock".into(),
            name: "Shock".into(),
            mana_cost: Some("{R}".into()),
            cmc: Some(1.0),
            type_line: Some("Instant".into()),
            oracle_text: None,
            colors: Some(vec!["R".into()]),
            color_identity: vec!["R".into()],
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
    fn parses_shock() {
        let card = shock_ctx();
        let pctx = PatternCtx { card: &card };
        let m = try_parse("", "Shock deals 2 damage to any target.", &pctx).unwrap();
        assert_eq!(m.abilities.len(), 1);
    }
}

//! `Crew N` — Vehicle keyword (CR 702.122).

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::Ability;

/// Parses `Crew N` (reminder stripped) into a valued keyword ability.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase().trim_end_matches('.').to_string();
    let rest = lower.strip_prefix("crew ")?;
    let n: i64 = rest
        .split_whitespace()
        .next()?
        .parse()
        .ok()?;
    Some(PatternMatch::abilities(
        "",
        vec![Ability::keyword(format!("crew_{n}"))],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::CardOracle;

    fn ctx() -> CardOracle {
        CardOracle {
            oracle_key: "Quinjet".into(),
            name: "Quinjet".into(),
            mana_cost: None,
            cmc: Some(0.0),
            type_line: Some("Artifact — Vehicle".into()),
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
    fn parses_crew() {
        let card = ctx();
        let pctx = PatternCtx { card: &card };
        let m = try_parse("Crew 4", "Crew 4", &pctx).unwrap();
        assert!(matches!(
            &m.abilities[0],
            Ability::KeywordAbility { keyword } if keyword == "crew_4"
        ));
    }
}

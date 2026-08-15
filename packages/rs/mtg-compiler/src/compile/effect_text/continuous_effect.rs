//! Continuous static effect peels (MSH-shaped templates).

use crate::ir::{Condition, ContinuousMod, Effect, ObjectRef};
use crate::np;

pub(super) fn try_continuous(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let _ = text;

    if lower == "enchanted creature loses all abilities and can't become untapped" {
        let on = ObjectRef::filter_text("enchanted creature");
        return Some(Effect::Continuous {
            mods: vec![
                ContinuousMod::LoseAllAbilities { on: on.clone() },
                ContinuousMod::CantBecomeUntapped { on },
            ],
            duration: None,
            condition: None,
            text: None,
        });
    }

    if lower == "creatures with flying can't attack you or block creatures you control" {
        let who = np::parse("creatures with flying");
        return Some(Effect::Continuous {
            mods: vec![
                ContinuousMod::CantAttackYou { who: who.clone() },
                ContinuousMod::CantBlockCreaturesYouControl { who },
            ],
            duration: None,
            condition: None,
            text: None,
        });
    }

    // As long as …, you may cast spells as though they had flash.
    if let Some(rest) = lower.strip_prefix("as long as ") {
        if let Some((cond, _)) = rest.split_once(", you may cast spells as though they had flash")
        {
            let cond = cond.trim();
            if !cond.is_empty() {
                return Some(Effect::Continuous {
                    mods: vec![ContinuousMod::CastAsThoughFlash],
                    duration: None,
                    condition: Some(Condition::RawCondition {
                        text: cond.to_string(),
                    }),
                    text: None,
                });
            }
        }
    }

    None
}

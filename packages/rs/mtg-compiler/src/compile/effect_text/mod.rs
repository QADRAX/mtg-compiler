//! Shared oracle-effect text → typed `Effect` list (never emits `raw_effect`).

mod becomes_effect;
mod continuous_effect;
mod copy_effect;
mod dig_payoff;
mod zone_effect;

use crate::ir::{
    Ability, ActionCombo, AsPermanent, CastCondition, Characteristics, CondPred, Condition,
    ControllerRef, CostAtom, CostCombo, Count, DiscourseRole, Duration, Effect, EffectTo, Instant,
    MatchContext, ObjectFilter, ObjectKind, ObjectRef, ObjectState, Quantity, Recipient,
    Restriction, Target, TargetFilter, TriggerPred, Zone,
};
use crate::np;
use std::cell::{Cell, RefCell};

thread_local! {
    static DEFAULT_DEIXIS: Cell<Option<DiscourseRole>> = const { Cell::new(None) };
    static SOURCE_CARD_NAME: RefCell<Option<String>> = const { RefCell::new(None) };
}

fn current_deixis() -> Option<DiscourseRole> {
    DEFAULT_DEIXIS.with(|c| c.get())
}

/// Parse effects with a default discourse role for `it` / `that creature`.
pub fn parse_effect_text_with_deixis(text: &str, role: DiscourseRole) -> Vec<Effect> {
    DEFAULT_DEIXIS.with(|c| {
        let prev = c.replace(Some(role));
        let out = parse_effect_text(text);
        c.set(prev);
        out
    })
}

/// Parse effects with the source permanent's printed name (named hosts → Source).
pub fn parse_effect_text_with_source_name(text: &str, card_name: &str) -> Vec<Effect> {
    with_source_name(card_name, || parse_effect_text(text))
}

pub(crate) fn with_source_name<T>(card_name: &str, f: impl FnOnce() -> T) -> T {
    SOURCE_CARD_NAME.with(|c| {
        let prev = c.replace(Some(card_name.to_string()));
        let out = f();
        *c.borrow_mut() = prev;
        out
    })
}

fn current_source_name() -> Option<String> {
    SOURCE_CARD_NAME.with(|c| c.borrow().clone())
}

fn source_name_matches(printed: &str) -> bool {
    current_source_name()
        .is_some_and(|card| name_matches_source(&printed.to_ascii_lowercase(), &card))
}

fn name_matches_source(subject_lower: &str, card_name: &str) -> bool {
    let card = card_name.to_ascii_lowercase();
    if subject_lower.is_empty() {
        return false;
    }
    if subject_lower == card {
        return true;
    }
    if card.starts_with(subject_lower) {
        let rest = &card[subject_lower.len()..];
        return rest.is_empty()
            || rest.starts_with(',')
            || rest.starts_with(' ')
            || rest.starts_with("//");
    }
    if let Some((a, b)) = card.split_once(" // ") {
        return name_matches_source(subject_lower, a) || name_matches_source(subject_lower, b);
    }
    false
}

fn named_source_ref() -> ObjectRef {
    ObjectRef::Filter {
        filter: ObjectFilter {
            kind: ObjectKind::Source,
            ..ObjectFilter::default()
        },
    }
}

fn printed_ref(s: &str) -> ObjectRef {
    let t = s.trim();
    let lower = t.to_ascii_lowercase();
    if matches!(lower.as_str(), "he" | "she") {
        return ObjectRef::Source;
    }
    if source_name_matches(t) {
        return named_source_ref();
    }
    ObjectRef::from_printed_deixis(s, current_deixis())
}

/// Parses one or more effect sentences into typed IR.
///
/// Unrecognized text becomes [`Effect::Clause`] (compiled opaque clause).
pub fn parse_effect_text(text: &str) -> Vec<Effect> {
    let text = text.trim().trim_end_matches('.').trim();
    if text.is_empty() {
        return vec![];
    }
    // Names with internal periods (`M.O.D.O.K. connives`) must not go through
    // sentence splitting before the whole-clause matchers run.
    let lower_full = text.to_ascii_lowercase();
    if let Some(fx) = try_connive(&lower_full, text) {
        return vec![fx];
    }
    if let Some(fx) = try_add_mana_effect(&lower_full, text) {
        return vec![fx];
    }
    // Search “…, then shuffle” must not be split on `, then ` / ` then `.
    if lower_full.starts_with("search ") {
        if let Some(fx) = zone_effect::try_search(&lower_full, text) {
            return vec![fx];
        }
    }
    if let Some(fxs) = try_may_then_you_do(text, &lower_full) {
        return fxs;
    }
    let parts = split_instructions(text);
    if parts.len() > 1 {
        return parts
            .into_iter()
            .flat_map(|p| parse_effect_text(&p))
            .collect();
    }
    try_one(text).unwrap_or_else(|| vec![clause(text)])
}

/// Splits on `. ` / ` then ` outside double quotes; also after `."` + new sentence.
pub fn split_instructions(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    let mut in_quotes = false;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' {
            if in_quotes {
                in_quotes = false;
                if sentence_after_quote(&chars, i + 1) {
                    parts.push(slice_chars(&chars, start, i + 1));
                    i += 1;
                    while i < chars.len() && chars[i] == ' ' {
                        i += 1;
                    }
                    start = i;
                    continue;
                }
            } else {
                in_quotes = true;
            }
            i += 1;
            continue;
        }
        if !in_quotes {
            if c == '.' && i + 1 < chars.len() && chars[i + 1] == ' ' {
                parts.push(slice_chars(&chars, start, i));
                i += 2;
                start = i;
                continue;
            }
            if starts_at(&chars, i, ", then ") {
                parts.push(slice_chars(&chars, start, i));
                i += ", then ".chars().count();
                start = i;
                continue;
            }
            if starts_at(&chars, i, " then ") && i > 0 && chars[i - 1] != ',' {
                parts.push(slice_chars(&chars, start, i));
                i += " then ".chars().count();
                start = i;
                continue;
            }
        }
        i += 1;
    }
    if start < chars.len() {
        parts.push(slice_chars(&chars, start, chars.len()));
    }
    let parts: Vec<String> = parts
        .into_iter()
        .map(|s| s.trim().trim_end_matches('.').trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if parts.is_empty() {
        vec![text.to_string()]
    } else {
        parts
    }
}

fn slice_chars(chars: &[char], start: usize, end: usize) -> String {
    chars[start..end].iter().collect()
}

fn starts_at(chars: &[char], i: usize, needle: &str) -> bool {
    let n: Vec<char> = needle.chars().collect();
    if i + n.len() > chars.len() {
        return false;
    }
    chars[i..i + n.len()] == n[..]
}

fn sentence_after_quote(chars: &[char], mut i: usize) -> bool {
    while i < chars.len() && chars[i] == ' ' {
        i += 1;
    }
    chars.get(i).is_some_and(|c| c.is_ascii_uppercase())
}

fn clause(_text: &str) -> Effect {
    Effect::Unknown
}

fn _detect_verb(text: &str) -> String {
    let l = text.to_ascii_lowercase();
    for (needle, verb) in [
        ("create ", "create"),
        ("destroy ", "destroy"),
        ("exile ", "exile"),
        ("counter ", "counter"),
        ("draw ", "draw"),
        ("return ", "return"),
        ("put ", "put"),
        ("search ", "search"),
        ("look ", "look"),
        ("reveal ", "reveal"),
        ("mill ", "mill"),
        ("fight", "fight"),
        ("copy ", "copy"),
        ("gain ", "gain"),
        ("gains ", "gain"),
        ("gets ", "pump"),
        ("get ", "pump"),
        ("deals ", "damage"),
        ("deal ", "damage"),
        ("attach ", "attach"),
        ("sacrifice ", "sacrifice"),
        ("discard ", "discard"),
        ("untap ", "untap"),
        ("tap ", "tap"),
        ("scry ", "scry"),
        ("surveil ", "surveil"),
        ("connive", "connive"),
        ("transform ", "transform"),
    ] {
        if l.contains(needle) {
            return verb.into();
        }
    }
    "complex".into()
}

fn try_one(text: &str) -> Option<Vec<Effect>> {
    let lower = text.to_ascii_lowercase();

    if let Some(fxs) = try_you_may_effects(&lower, text) {
        return Some(fxs);
    }

    if let Some(fx) = try_if_you_control(&lower, text) {
        return Some(vec![fx]);
    }
    if lower == "opponents_cant_cast_during_your_turn"
        || lower == "your opponents can't cast spells during your turn"
    {
        return Some(vec![Effect::OpponentsCantCast {
            during: "your_turn".into(),
        }]);
    }

    if let Some(fx) = try_draw_for(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_teamwork_instead(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_draw(&lower) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_scry_surveil(&lower) {
        return Some(vec![fx]);
    }
    if let Some(fxs) = try_and_compound(text, &lower) {
        return Some(fxs);
    }
    if let Some(fxs) = try_or_compound(text, &lower) {
        return Some(fxs);
    }
    if let Some(fx) = try_drain_opponents(&lower) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_lose_life(&lower) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_investigate(&lower) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_connive(&lower, text) {
        return Some(vec![fx]);
    }
    if lower.starts_with("create ") {
        return Some(vec![
            try_create(text).unwrap_or_else(|| Effect::create_token_opaque(text))
        ]);
    }
    if lower.starts_with("exile ") {
        // Defer to try_and_compound for "exile … and you gain …".
        if !lower.contains(" and you gain ") && !lower.contains(" and draw ") {
            let rest = text["exile ".len()..].trim().trim_end_matches('.');
            let rest_l = rest.to_ascii_lowercase();
            let (filter_s, duration) = if let Some(idx) = rest_l.find(" until ") {
                let dur = Duration::parse_english(rest[idx + 1..].trim());
                (rest[..idx].trim().to_string(), dur)
            } else {
                (rest.to_string(), None)
            };
            return Some(vec![Effect::Exile {
                filter: np::parse(&filter_s),
                duration,
            }]);
        }
    }
    if lower.starts_with("destroy ") {
        if !lower.contains(" and you gain ") && !lower.contains(" and draw ") {
            return Some(vec![Effect::Destroy {
                filter: np::parse(text["destroy ".len()..].trim()),
            }]);
        }
    }
    if lower.starts_with("counter ") {
        if let Some(fx) = zone_effect::try_counter_teamwork_instead(&lower, text) {
            return Some(vec![fx]);
        }
        if let Some(fx) = zone_effect::try_counter(&lower, text) {
            return Some(vec![fx]);
        }
    }
    if lower.starts_with("mill ") {
        if let Some(n) = number_after(lower.strip_prefix("mill ")?) {
            return Some(vec![Effect::Mill { amount: n }]);
        }
    }
    if lower.starts_with("search ") {
        if let Some(fx) = zone_effect::try_search(&lower, text) {
            return Some(vec![fx]);
        }
    }
    if lower.starts_with("return ") {
        if let Some(fx) = try_return_to_hand(&lower, text) {
            return Some(vec![fx]);
        }
        if let Some(fx) = try_return_to_battlefield(&lower, text) {
            return Some(vec![fx]);
        }
        return None;
    }
    if let Some(fx) = zone_effect::try_look(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fx) = zone_effect::try_reveal_top(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fx) = zone_effect::try_reveal(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fx) = dig_payoff::try_dig_payoff(&lower, text) {
        return Some(vec![fx]);
    }
    if lower.starts_with("look ")
        || lower.starts_with("reveal ")
        || lower.starts_with("you may reveal ")
        || lower.starts_with("you may cast a spell from among")
        || lower.starts_with("you may cast ")
        || (lower.starts_with("you may put ") && lower.contains("onto the battlefield"))
        || lower == "put the rest into your graveyard"
    {
        // Untyped dig / cast-from-among residue
        return Some(vec![zone_effect::look_reveal_keep_text(text)]);
    }
    if lower.contains(" fight")
        || lower.starts_with("fight ")
        || lower.ends_with(" fights")
        || lower.contains(" fights ")
    {
        if let Some(fx) = try_fight(&lower, text) {
            return Some(vec![fx]);
        }
        return None;
    }
    if let Some(fx) = try_put_counters(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_have_keyword(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fxs) = try_pump_and_gains(&lower, text) {
        return Some(fxs);
    }
    if let Some(fx) = try_pump(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_choose_new_targets(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_spells_cost_less(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_abilities_cost_less(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_put_rest_on_bottom(&lower) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_may_play_that_card(&lower) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_add_mana_effect(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fxs) = try_draw_and_lose_life(&lower) {
        return Some(fxs);
    }
    if let Some(fx) = try_gains_keyword_ueot(&lower, text) {
        return Some(fx);
    }
    if let Some(fx) = try_damage(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_gain_life(&lower) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_tap_untap(&lower, text) {
        return Some(vec![fx]);
    }
    if lower.starts_with("attach ") {
        return Some(vec![Effect::Attach {
            to: text["attach ".len()..].trim().to_string(),
        }]);
    }
    if lower.starts_with("transform ") {
        return Some(vec![Effect::TransformPermanent]);
    }
    if lower.starts_with("sacrifice this") || lower == "sacrifice it" {
        return Some(vec![Effect::SacrificeSelf]);
    }
    if let Some(fx) = try_sacrifice(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_discard(&lower) {
        return Some(vec![fx]);
    }
    if let Some(fx) = copy_effect::try_copy(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_gain_control(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_cant_be_blocked(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_may_sacrifice_or_discard(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_may_pay(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fx) = copy_effect::try_becomes_copy(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fx) = becomes_effect::try_becomes(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_variable_pump(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_continuous_printed(&lower, text) {
        return Some(vec![fx]);
    }

    None
}

fn try_may_then_you_do(text: &str, lower: &str) -> Option<Vec<Effect>> {
    // you may …. If/When you do, PAYOFF
    let (may_end, when, payoff_start) = if let Some(idx) = lower.find(". if you do, ") {
        (idx, false, idx + ". if you do, ".len())
    } else if let Some(idx) = lower.find(". when you do, ") {
        (idx, true, idx + ". when you do, ".len())
    } else {
        return None;
    };
    let may_text = text[..may_end].trim();
    let payoff = text[payoff_start..].trim().trim_end_matches('.');
    let may_fx = try_one(may_text)?;
    if may_fx.iter().any(|e| matches!(e, Effect::Unknown)) {
        return None;
    }
    let payoff_fx = parse_effect_text(payoff);
    if payoff_fx.is_empty() || payoff_fx.iter().any(|e| matches!(e, Effect::Unknown)) {
        return None;
    }
    let mut out = may_fx;
    out.push(if when {
        Effect::DelayedTrigger {
            when: TriggerPred::when_you_did_preceding_may(),
            effects: payoff_fx,
        }
    } else {
        Effect::Conditional {
            condition: Condition::atom(CondPred::DidPrecedingMay),
            effects: payoff_fx,
        }
    });
    Some(out)
}

fn try_may_sacrifice_or_discard(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let rest = lower.strip_prefix("you may sacrifice ")?;
    let (sac, disc) = rest.split_once(" or discard ")?;
    if sac.is_empty() || disc.is_empty() {
        return None;
    }
    // Preserve original casing for filters.
    let l = text.to_ascii_lowercase();
    let sac_orig = {
        let i = l.find("sacrifice ")? + "sacrifice ".len();
        let j = l.find(" or discard ")?;
        text[i..j].trim().to_string()
    };
    let disc_orig = {
        let i = l.find(" or discard ")? + " or discard ".len();
        text[i..].trim().trim_end_matches('.').to_string()
    };
    let sacrifice = cost_atom_with_filter(&sac_orig, |filter| CostAtom::Sacrifice { filter });
    let discard = cost_atom_with_filter(&disc_orig, |filter| CostAtom::Discard { filter });
    Some(Effect::May {
        action: Some(ActionCombo(CostCombo::or(vec![
            CostCombo::atom(sacrifice),
            CostCombo::atom(discard),
        ]))),
        effects: None,
    })
}

fn try_may_pay(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let rest = lower.strip_prefix("you may pay ")?;
    if !rest.starts_with('{') {
        return None;
    }
    let cost = text
        .trim()
        .trim_end_matches('.')
        .to_ascii_lowercase()
        .find("pay ")
        .and_then(|i| {
            let orig = text.trim().trim_end_matches('.');
            Some(orig[i + "pay ".len()..].trim().to_string())
        })
        .unwrap_or_else(|| rest.to_string());
    let action =
        super::patterns::parse_costs(&cost).unwrap_or_else(|| CostCombo::atom(CostAtom::Unknown));
    Some(Effect::May {
        action: Some(ActionCombo(action)),
        effects: None,
    })
}

fn cost_atom_with_filter(text: &str, build: impl FnOnce(ObjectFilter) -> CostAtom) -> CostAtom {
    let filter = np::parse(text);
    if filter.is_empty_match() {
        CostAtom::Unknown
    } else {
        build(filter)
    }
}

fn try_gain_control(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let rest = lower.strip_prefix("gain control of ")?;
    let (filter_l, duration) = if let Some(idx) = rest.find(" until ") {
        (&rest[..idx], &rest[idx + 1..])
    } else {
        return None;
    };
    let filter = {
        let l = text.to_ascii_lowercase();
        let i = l.find("gain control of ")? + "gain control of ".len();
        let j = l[i..].find(" until ").map(|x| i + x)?;
        text[i..j].trim().to_string()
    };
    let _ = filter_l;
    Some(Effect::GainControl {
        filter: np::parse(&filter),
        duration: Duration::parse_english(duration.trim())?,
    })
}

fn try_cant_be_blocked(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let subj = lower.strip_suffix(" can't be blocked")?;
    if subj.is_empty() || subj.contains(',') {
        return None;
    }
    let orig = text
        .trim()
        .trim_end_matches('.')
        .strip_suffix(" can't be blocked")
        .or_else(|| {
            text.trim()
                .trim_end_matches('.')
                .strip_suffix(" Can't Be Blocked")
        })
        .unwrap_or(subj)
        .trim()
        .to_string();
    Some(Effect::CantBeBlocked {
        subject: printed_ref(&orig),
    })
}

fn try_teamwork_instead(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    const PREFIX: &str = "if this spell was cast using teamwork,";
    if !lower.starts_with(PREFIX) {
        return None;
    }
    let full = text.trim().trim_end_matches('.').to_string();
    let after_prefix = {
        let idx = lower.find(',')? + 1;
        full.get(idx..)?.trim()
    };
    let (instead, rest) = if let Some(r) = after_prefix
        .strip_prefix("instead ")
        .or_else(|| after_prefix.strip_prefix("Instead "))
    {
        (true, r.trim().to_string())
    } else if let Some(r) = after_prefix
        .strip_suffix(" instead")
        .or_else(|| after_prefix.strip_suffix(" Instead"))
    {
        (true, r.trim().to_string())
    } else {
        (false, after_prefix.to_string())
    };
    let mut effects = parse_effect_text(&rest);
    // Belt-and-suspenders: exile/destroy + gain life compounds.
    if effects.len() == 1 {
        if let Some((left, right)) = rest.split_once(" and you gain ") {
            let left_fx = parse_effect_text(left.trim());
            let right_fx = parse_effect_text(&format!("you gain {right}"));
            if left_fx.len() == 1
                && right_fx.len() == 1
                && !matches!(left_fx[0], Effect::Unknown)
                && !matches!(right_fx[0], Effect::Unknown)
            {
                effects = left_fx;
                effects.extend(right_fx);
            }
        }
    }
    let emit_ok = teamwork_effects_emit_complete(&effects);
    // Opaque payoffs: keep full-sentence text and do not nest Clause leftovers.
    if !emit_ok {
        return Some(Effect::IfCast {
            when: CastCondition::additional_paid("teamwork"),
            effects: vec![],
            instead,
        });
    }
    Some(Effect::IfCast {
        when: CastCondition::additional_paid("teamwork"),
        effects,
        instead,
    })
}

fn teamwork_effects_emit_complete(effects: &[Effect]) -> bool {
    if effects.is_empty() {
        return false;
    }
    !effects.iter().any(|e| matches!(e, Effect::Unknown))
}

fn try_variable_pump(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let text = text.trim().trim_end_matches('.');
    let has_x = lower.contains(" gets +x/")
        || lower.contains(" get +x/")
        || lower.contains(" gets -x/")
        || lower.contains(" get -x/");
    if !has_x || !lower.contains(" where x is ") {
        return None;
    }
    let idx = lower.find(" gets ").or_else(|| lower.find(" get "))?;
    let verb_len = if lower[idx..].starts_with(" gets ") {
        " gets ".len()
    } else {
        " get ".len()
    };
    let after_verb = &lower[idx + verb_len..];
    let (power, toughness, rest) = parse_pump_axes(after_verb)?;
    let rest = rest.trim();
    let (ueot, rest) = if let Some(r) = rest.strip_prefix("until end of turn") {
        (true, r.trim_start_matches(',').trim())
    } else {
        (false, rest)
    };
    let where_rest = rest.strip_prefix("where x is ")?;
    let (xdef, ok) = parse_x_def_from_where(where_rest, text)?;
    let filter = text[..text.len().min(idx)]
        .trim()
        .trim_end_matches(',')
        .to_string();
    if filter.is_empty() {
        return None;
    }
    let full = text.to_string();
    if !ok {
        let _ = full;
        return Some(Effect::Unknown);
    }
    Some(Effect::Pump {
        power,
        toughness,
        on: subject_object_ref(&filter),
        x: Some(xdef),
        duration: ueot.then(Duration::until_end_of_turn),
    })
}

/// Parse `+x/+0`, `+x/+x`, `-x/-x`, etc. Returns axes + remainder after the PT token.
fn parse_pump_axes(s: &str) -> Option<(crate::ir::PumpAxis, crate::ir::PumpAxis, &str)> {
    let s = s.trim_start();
    let (p_tok, rest) = s.split_once('/')?;
    let power = parse_pump_axis_token(p_tok.trim())?;
    let rest = rest.trim_start();
    let (t_tok, rest) = if let Some(sp) = rest.find(char::is_whitespace) {
        (&rest[..sp], &rest[sp..])
    } else {
        (rest, "")
    };
    let toughness = parse_pump_axis_token(t_tok.trim())?;
    Some((power, toughness, rest))
}

fn parse_pump_axis_token(tok: &str) -> Option<crate::ir::PumpAxis> {
    use crate::ir::PumpAxis;
    let tok = tok.trim();
    if tok.eq_ignore_ascii_case("+x") {
        return Some(PumpAxis::X { sign: 1 });
    }
    if tok.eq_ignore_ascii_case("-x") {
        return Some(PumpAxis::X { sign: -1 });
    }
    let n: i64 = tok.parse().ok()?;
    Some(PumpAxis::Fixed { n })
}

/// Parse `where X is …` tail into [`XDef`].
pub(crate) fn parse_x_def_from_where(
    where_rest: &str,
    full_text: &str,
) -> Option<(crate::ir::XDef, bool)> {
    let where_lower = where_rest.trim().trim_end_matches('.').to_ascii_lowercase();
    if let Some(rest) = where_lower.strip_prefix("the greatest ") {
        if let Some((char_phrase, among_l)) = rest.split_once(" among ") {
            use crate::ir::{CharacteristicKey, XDef};
            let which = match char_phrase {
                "power" => CharacteristicKey::Power,
                "toughness" => CharacteristicKey::Toughness,
                "mana value" => CharacteristicKey::ManaValue,
                _ => return None,
            };
            let among_orig = among_phrase_from_full(full_text).unwrap_or_else(|| among_l.to_string());
            let among = np::parse(&among_orig);
            let ok = !among.is_empty_match();
            return Some((
                XDef::GreatestAmong {
                    among,
                    which,
                },
                ok,
            ));
        }
    }
    parse_x_characteristic(&where_lower, full_text)
}

fn among_phrase_from_full(full_text: &str) -> Option<String> {
    let fl = full_text.to_ascii_lowercase();
    let i = fl.find("where x is ")?;
    let after = &full_text[i + "where x is ".len()..];
    let after_l = after.to_ascii_lowercase();
    let j = after_l.find(" among ")?;
    Some(
        after[j + " among ".len()..]
            .trim()
            .trim_end_matches('.')
            .to_string(),
    )
}

pub(crate) fn split_trailing_where_x_is<'a>(s: &'a str) -> Option<(&'a str, &'a str)> {
    let lower = s.to_ascii_lowercase();
    for marker in [", where x is ", ". where x is "] {
        if let Some(idx) = lower.find(marker) {
            let head = s[..idx].trim().trim_end_matches('.');
            let tail = s[idx + marker.len()..].trim().trim_end_matches('.');
            return Some((head, tail));
        }
    }
    None
}

/// `NAME's power|toughness` — uses original `text` casing for the name when possible.
fn parse_x_characteristic(where_lower: &str, full_text: &str) -> Option<(crate::ir::XDef, bool)> {
    use crate::ir::{CharacteristicKey, XDef};
    let where_lower = where_lower.trim();
    let (which, name_end) = if where_lower.ends_with(" power") {
        (CharacteristicKey::Power, where_lower.len() - " power".len())
    } else if where_lower.ends_with(" toughness") {
        (
            CharacteristicKey::Toughness,
            where_lower.len() - " toughness".len(),
        )
    } else if where_lower.ends_with(" mana value") {
        (
            CharacteristicKey::ManaValue,
            where_lower.len() - " mana value".len(),
        )
    } else {
        return None;
    };
    let name_l = where_lower[..name_end]
        .trim()
        .trim_end_matches("'s")
        .trim_end_matches("’s")
        .trim();
    if name_l.is_empty() {
        return None;
    }
    // Recover casing from full text after "where X is " / "where x is ".
    let name = {
        let fl = full_text.to_ascii_lowercase();
        if let Some(i) = fl.find("where x is ") {
            let after = &full_text[i + "where x is ".len()..];
            let after_l = after.to_ascii_lowercase();
            let end = after_l
                .find(" power")
                .or_else(|| after_l.find(" toughness"))
                .or_else(|| after_l.find(" mana value"))
                .unwrap_or(after.len());
            after[..end]
                .trim()
                .trim_end_matches("'s")
                .trim_end_matches("’s")
                .trim()
                .to_string()
        } else {
            name_l.to_string()
        }
    };
    Some((
        XDef::Characteristic {
            of: printed_ref(&name),
            which,
        },
        true,
    ))
}

fn try_you_may_effects(lower: &str, text: &str) -> Option<Vec<Effect>> {
    let prefix = "you may ";
    let idx = lower.find(prefix)?;
    let inner_text = text[idx + prefix.len()..].trim();
    let inner_lower = inner_text.to_ascii_lowercase();
    if let Some(fx) = try_draw_for(&inner_lower, inner_text) {
        return Some(vec![Effect::May {
            action: None,
            effects: Some(vec![fx]),
        }]);
    }
    None
}

fn try_draw_for(lower: &str, _text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    if lower == "draw a card for each card you've discarded this turn" {
        return Some(Effect::DrawCards {
            amount: 1,
            quantity: Some(Quantity::ForEach {
                count: Count::DiscardedThisTurn,
            }),
            who: None,
        });
    }
    if lower == "draw a card for each artifact you control" {
        return Some(Effect::DrawCards {
            amount: 1,
            quantity: Some(Quantity::ForEach {
                count: Count::Objects {
                    filter: ObjectFilter {
                        characteristics: Characteristics {
                            types: vec!["artifact".into()],
                            ..Default::default()
                        },
                        context: MatchContext {
                            controller: Some(ControllerRef::You),
                            ..Default::default()
                        },
                        ..Default::default()
                    },
                },
            }),
            who: None,
        });
    }
    None
}

fn try_continuous_printed(lower: &str, text: &str) -> Option<Effect> {
    continuous_effect::try_continuous(lower, text)
}

fn try_discard(lower: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    if lower == "each opponent discards a card" {
        return Some(Effect::Discard {
            amount: 1,
            your_hand: false,
            who: Some(Recipient::EachOpponent),
        });
    }
    if lower == "discard your hand" {
        return Some(Effect::Discard {
            amount: 0,
            your_hand: true,
            who: None,
        });
    }
    if lower == "discard a card" {
        return Some(Effect::Discard {
            amount: 1,
            your_hand: false,
            who: None,
        });
    }
    if let Some(rest) = lower.strip_prefix("discard ") {
        if let Some(n_part) = rest.strip_suffix(" cards") {
            let n = number_after(n_part)?;
            if n > 0 {
                return Some(Effect::Discard {
                    amount: n,
                    your_hand: false,
                    who: None,
                });
            }
        }
    }
    None
}

fn try_sacrifice(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    // each player/opponent sacrifices … [of their choice]
    for who in ["each player", "each opponent"] {
        let prefix = format!("{who} sacrifices ");
        if let Some(rest) = lower.strip_prefix(&prefix) {
            if rest.is_empty() || rest.contains(',') || rest.len() > 64 {
                return None;
            }
            let filter = text
                .get(prefix.len()..)
                .map(|s| s.trim().trim_end_matches('.').to_string())
                .unwrap_or_else(|| rest.trim().to_string());
            return Some(Effect::Sacrifice {
                filter: np::parse(&filter),
                who: Recipient::parse_who(who),
            });
        }
    }
    let rest = lower.strip_prefix("sacrifice ")?;
    if rest.starts_with("this") || rest == "it" {
        return None;
    }
    if rest.contains(" unless") || rest.contains(',') || rest.contains(" if ") {
        return None;
    }
    // Keep filters short (article + type / simple noun phrase).
    if rest.len() > 48 {
        return None;
    }
    Some(Effect::Sacrifice {
        filter: np::parse(text["sacrifice ".len()..].trim().trim_end_matches('.')),
        who: None,
    })
}

fn try_return_to_battlefield(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let text = text.trim().trim_end_matches('.');
    let rest = lower.strip_prefix("return ")?;
    let has_end_step_clause = rest.contains("at the beginning of the next end step");
    let tapped = rest.contains(" tapped ");
    // `that card to the battlefield … under its/their owner's control`
    if !rest.contains("to the battlefield") || !rest.contains("owner's control") {
        return None;
    }
    let what = if rest.starts_with("that card ") {
        "that card"
    } else if rest.starts_with("it ") {
        "it"
    } else {
        return None;
    };
    // Preserve printed casing for `what` from original when possible.
    let what = {
        let wlen = what.len();
        text.get("return ".len()..text.len().min("return ".len() + wlen))
            .map(|s| s.to_string())
            .unwrap_or_else(|| what.to_string())
    };
    let return_effect = Effect::ReturnToBattlefield {
        what: printed_ref(&what),
        tapped,
    };
    Some(if has_end_step_clause {
        Effect::DelayedTrigger {
            when: TriggerPred::at(Instant::next_end_step()),
            effects: vec![return_effect],
        }
    } else {
        return_effect
    })
}

fn try_return_to_hand(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    const GY: &str = " from your graveyard to your hand";
    if let Some(head) = lower.strip_prefix("return ")?.strip_suffix(GY) {
        if head.is_empty() || head.contains(',') {
            return None;
        }
        let filter = text
            .get("return ".len()..)
            .and_then(|s| {
                let l = s.to_ascii_lowercase();
                let idx = l.find(GY)?;
                Some(s[..idx].trim().to_string())
            })
            .unwrap_or_else(|| head.to_string());
        return Some(Effect::ReturnToHand {
            what: subject_object_ref(&filter),
            from: Zone::Graveyard,
        });
    }
    // `return … to its owner's hand` / `to their owner's hand`
    for suffix in [" to its owner's hand", " to their owner's hand"] {
        if let Some(head) = lower.strip_prefix("return ")?.strip_suffix(suffix) {
            if head.is_empty() || head.len() > 80 {
                return None;
            }
            let filter = text
                .get("return ".len()..)
                .and_then(|s| {
                    let l = s.to_ascii_lowercase();
                    let idx = l.find(suffix)?;
                    Some(s[..idx].trim().to_string())
                })
                .unwrap_or_else(|| head.to_string());
            return Some(Effect::ReturnToHand {
                what: if filter.eq_ignore_ascii_case("that card") {
                    ObjectRef::SameAs {
                        role: DiscourseRole::EventSubject,
                        filter: crate::ir::ObjectMatch {
                            kind: crate::ir::ObjectKind::Card,
                            ..Default::default()
                        },
                    }
                } else {
                    subject_object_ref(&filter)
                },
                from: Zone::Battlefield,
            });
        }
    }
    None
}

fn try_gains_keyword_ueot(lower: &str, text: &str) -> Option<Vec<Effect>> {
    let lower = lower.trim().trim_end_matches('.');
    if !lower.contains(" until end of turn") {
        return None;
    }
    let (idx, needle) = if let Some(i) = lower.find(" also gains ") {
        (i, " also gains ")
    } else if let Some(i) = lower.find(" also gain ") {
        (i, " also gain ")
    } else if let Some(i) = lower.find(" gains ") {
        (i, " gains ")
    } else if let Some(i) = lower.find(" gain ") {
        (i, " gain ")
    } else {
        return None;
    };
    let subject = text[..text.len().min(idx)].trim();
    let after_orig = text.get(idx + needle.len()..)?.trim();
    let after = &lower[idx + needle.len()..];
    let to = match subject.to_ascii_lowercase().as_str() {
        "enchanted creature" => EffectTo::EnchantedCreature,
        "equipped creature" => EffectTo::EquippedCreature,
        "target creature" => EffectTo::Filter {
            filter: np::parse("target creature"),
        },
        s if printed_ref(s).is_anaphor_ref() => EffectTo::Ref {
            what: printed_ref(subject),
        },
        _ if !subject.is_empty() && subject.len() <= 40 => EffectTo::Filter {
            filter: np::parse(subject),
        },
        _ => return None,
    };

    // Quoted granted ability: NAME gains "{T}: …" until end of turn
    if after_orig.starts_with('"') {
        let end = after_orig[1..].find('"')? + 1;
        let inner = after_orig[1..end].to_string();
        let rest = after_orig[end + 1..].trim();
        if !rest.eq_ignore_ascii_case("until end of turn") {
            return None;
        }
        if let Some(ab) = super::patterns::parse_activated_line(&inner, None) {
            let closed = match &ab {
                Ability::ActivatedAbility {
                    effects: Some(eff), ..
                } if !eff.is_empty() && !eff.iter().any(|e| matches!(e, Effect::Unknown)) => true,
                _ => false,
            };
            return Some(if closed {
                vec![Effect::GrantAbility {
                    to,
                    abilities: vec![ab],
                    duration: Some(Duration::until_end_of_turn()),
                }]
            } else {
                vec![Effect::Unknown]
            });
        }
        return Some(vec![Effect::Unknown]);
    }

    let kw_part = after.strip_suffix(" until end of turn")?;
    let keywords = split_keyword_list(kw_part)?;
    Some(
        keywords
            .into_iter()
            .map(|keyword| Effect::GrantKeyword {
                keyword,
                to: to.clone(),
            })
            .collect(),
    )
}

fn split_keyword_list(kw_part: &str) -> Option<Vec<String>> {
    let kw_part = kw_part.trim();
    if kw_part.is_empty() || kw_part.contains('"') || kw_part.contains(':') || kw_part.contains('{')
    {
        return None;
    }
    let mut keywords = Vec::new();
    for chunk in kw_part.split(',') {
        let chunk = chunk.trim();
        if chunk.is_empty() {
            continue;
        }
        let chunk = chunk.strip_prefix("and ").unwrap_or(chunk).trim();
        if chunk.contains(" and ") {
            for p in chunk.split(" and ") {
                let p = p.trim();
                if !p.is_empty() {
                    keywords.push(p.replace(' ', "_"));
                }
            }
        } else if !chunk.is_empty() {
            keywords.push(chunk.replace(' ', "_"));
        }
    }
    if keywords.is_empty() || keywords.len() > 6 {
        return None;
    }
    Some(keywords)
}

fn try_create(text: &str) -> Option<Effect> {
    let text = text.trim().trim_end_matches('.').trim();
    let lower = text.to_ascii_lowercase();
    let after = lower.strip_prefix("create ")?;
    let orig_after = text.get(text.len() - after.len()..)?;
    let orig_after = orig_after.trim();
    let (qty_word, rest_orig) = split_first(orig_after)?;
    let amount = number_after(qty_word)?;
    let rest_orig = rest_orig.trim();
    if let Some(fx) = try_create_custom(text, amount, rest_orig) {
        return Some(fx);
    }
    try_create_predefined(text, amount, rest_orig)
}

fn split_first(s: &str) -> Option<(&str, &str)> {
    let s = s.trim();
    let idx = s.find(char::is_whitespace)?;
    Some((&s[..idx], s[idx..].trim()))
}

fn try_create_custom(_full: &str, amount: i64, rest: &str) -> Option<Effect> {
    let (power, toughness, after_pt) = parse_pt(rest)?;
    let after_pt = after_pt.trim();
    let (color_word, after_color) = split_first(after_pt)?;
    let colors = if color_word.eq_ignore_ascii_case("colorless") {
        vec![]
    } else {
        vec![color_letter(color_word)?]
    };
    let after_color = after_color.trim();
    let after_color_l = after_color.to_ascii_lowercase();
    let (body_orig, with_orig) = match after_color_l.find(" with ") {
        Some(i) => (
            after_color[..i].trim(),
            Some(after_color[i + " with ".len()..].trim()),
        ),
        None => (after_color, None),
    };
    let body_l = body_orig.to_ascii_lowercase();
    let (body_orig, token_name) = if let Some(i) = body_l.rfind(" named ") {
        (
            body_orig[..i].trim(),
            Some(body_orig[i + " named ".len()..].trim()),
        )
    } else {
        (body_orig, None)
    };
    let body_l = body_orig.to_ascii_lowercase();
    let before_token = body_l
        .strip_suffix(" creature token")
        .or_else(|| body_l.strip_suffix(" creature tokens"))?;
    let before_token_orig = body_orig.get(..before_token.len())?.trim();
    let mut types = vec!["creature".into()];
    let mut subtypes = Vec::new();
    for word in before_token_orig.split_whitespace() {
        if word.eq_ignore_ascii_case("artifact") {
            types.insert(0, "artifact".into());
        } else if word.chars().next().is_some_and(char::is_uppercase) {
            subtypes.push(word.to_string());
        } else {
            return None;
        }
    }
    if subtypes.is_empty() {
        return None;
    }
    let name = token_name
        .filter(|name| !name.is_empty())
        .unwrap_or(&subtypes[0])
        .to_string();
    let mut keywords = Vec::new();
    let mut abilities = Vec::new();
    if let Some(w) = with_orig {
        for part in split_with_list(w) {
            let trimmed = part.trim();
            if trimmed.is_empty() {
                return None;
            }
            if trimmed.starts_with('"') || is_must_attack_grant(trimmed) {
                if !is_must_attack_grant(trimmed) {
                    return None;
                }
                let oracle = trimmed
                    .trim_matches('"')
                    .trim()
                    .trim_end_matches('.')
                    .trim();
                debug_assert!(!oracle.is_empty());
                abilities.push(Ability::StaticAbility {
                    name: None,
                    layer: None,
                    condition: None,
                    restrictions: vec![Restriction::MustAttack],
                    effects: vec![],
                    resolution: crate::ir::ResolutionKind::StaticContinuous,
                });
            } else if super::keywords_702::is_keyword(trimmed) {
                let slug = trimmed.to_ascii_lowercase().replace(' ', "_");
                keywords.push(slug.clone());
                abilities.push(Ability::keyword(slug));
            } else {
                return None;
            }
        }
    }
    Some(Effect::CreateToken {
        quantity: Some(Quantity::Fixed { amount }),
        token_blueprint: Some(Box::new(AsPermanent::token(
            ObjectState {
                name,
                supertypes: vec![],
                types,
                subtypes,
                power: Some(power.to_string()),
                toughness: Some(toughness.to_string()),
                loyalty: None,
                defense: None,
                colors: Some(colors),
                keywords,
                grammatical_gender: None,
            },
            abilities,
        ))),
    })
}

fn split_with_list(w: &str) -> Vec<String> {
    let chars: Vec<char> = w.chars().collect();
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    let mut in_quotes = false;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' {
            in_quotes = !in_quotes;
            i += 1;
            continue;
        }
        if !in_quotes {
            if c == ',' {
                parts.push(chars[start..i].iter().collect());
                i += 1;
                while i < chars.len() && chars[i] == ' ' {
                    i += 1;
                }
                start = i;
                continue;
            }
            if starts_at(&chars, i, " and ") {
                parts.push(chars[start..i].iter().collect());
                i += " and ".chars().count();
                start = i;
                continue;
            }
        }
        i += 1;
    }
    if start < chars.len() {
        parts.push(chars[start..].iter().collect());
    }
    parts
}

fn is_must_attack_grant(s: &str) -> bool {
    s.trim()
        .trim_matches('"')
        .trim()
        .trim_end_matches('.')
        .trim()
        .eq_ignore_ascii_case("this token attacks each combat if able")
}

fn try_create_predefined(_full: &str, amount: i64, rest: &str) -> Option<Effect> {
    let (name, after_name) = split_first(rest)?;
    let slug = super::predefined_tokens::is_predefined(name)?;
    let after = after_name.trim().to_ascii_lowercase();
    let (body, for_each) = match after.split_once(" for each ") {
        Some((b, f)) => (b.trim(), Some(f.trim())),
        None => (after.as_str(), None),
    };
    if body != "token" && body != "tokens" {
        return None;
    }
    let quantity = if let Some(fe) = for_each {
        let fe = fe
            .strip_suffix(" you control")
            .or_else(|| fe.strip_suffix(" you control."))?;
        let subtype = fe.trim();
        if subtype.is_empty() {
            return None;
        }
        // Preserve original subtype casing from `rest`.
        let orig_fe = rest
            .to_ascii_lowercase()
            .find(" for each ")
            .and_then(|i| rest.get(i + " for each ".len()..))
            .unwrap_or(subtype);
        let orig_sub = orig_fe
            .trim()
            .strip_suffix(" you control")
            .unwrap_or(orig_fe)
            .trim()
            .trim_end_matches('.')
            .to_string();
        Quantity::ForEach {
            count: Count::Objects {
                filter: ObjectFilter {
                    characteristics: crate::ir::Characteristics {
                        types: vec!["creature".into()],
                        subtypes: vec![orig_sub],
                        ..Default::default()
                    },
                    context: crate::ir::MatchContext {
                        controller: Some(crate::ir::ControllerRef::You),
                        ..Default::default()
                    },
                    ..ObjectFilter::default()
                },
            },
        }
    } else {
        Quantity::Fixed { amount }
    };
    Some(Effect::CreateToken {
        quantity: Some(quantity),
        token_blueprint: Some(Box::new(AsPermanent::predefined_token(slug))),
    })
}

fn color_letter(word: &str) -> Option<String> {
    match word.to_ascii_lowercase().as_str() {
        "white" => Some("W".into()),
        "blue" => Some("U".into()),
        "black" => Some("B".into()),
        "red" => Some("R".into()),
        "green" => Some("G".into()),
        _ => None,
    }
}

fn looks_like_token_np(s: &str) -> bool {
    let l = s.trim().trim_end_matches('.').to_ascii_lowercase();
    let Some(body) = l.strip_prefix("a ").or_else(|| l.strip_prefix("an ")) else {
        return false;
    };
    body.ends_with(" token") || body.ends_with(" tokens")
}

/// Exclusive `A or B` when both arms type (ellipsis shares `create` onto a token NP).
fn try_or_compound(text: &str, lower: &str) -> Option<Vec<Effect>> {
    let idx = lower.find(" or ")?;
    if lower[idx + 4..].contains(" or ") {
        return None;
    }
    let left = text[..idx].trim();
    let right = text[idx + 4..].trim();
    if left.is_empty() || right.is_empty() {
        return None;
    }
    let left_fx = try_one(left)?;
    if left_fx.iter().any(|e| matches!(e, Effect::Unknown)) {
        return None;
    }
    let right_fx = match try_one(right) {
        Some(fx) if fx.iter().all(|e| !matches!(e, Effect::Unknown)) => fx,
        _ => {
            let all_create = left_fx
                .iter()
                .all(|e| matches!(e, Effect::CreateToken { .. }));
            if !all_create || !looks_like_token_np(right) {
                return None;
            }
            try_one(&format!("create {right}"))?
        }
    };
    if right_fx.iter().any(|e| matches!(e, Effect::Unknown)) {
        return None;
    }
    Some(vec![Effect::ChooseOne {
        arms: vec![left_fx, right_fx],
    }])
}

fn try_and_compound(text: &str, lower: &str) -> Option<Vec<Effect>> {
    // Dual counters: put a +1/+1 counter and an indestructible counter on NAME
    if let Some(fxs) = try_put_two_counters(lower, text) {
        return Some(fxs);
    }
    // Simple two-part compounds: put… and draw… / scry N and put… / put… and create…
    for needle in [
        " and draw ",
        " and put a ",
        " and put two ",
        " and put three ",
        " and create ",
        " and you gain ",
    ] {
        if let Some(idx) = lower.find(needle) {
            // Do not tear apart teamwork wrappers.
            if lower[..idx].contains("teamwork") {
                continue;
            }
            // Prefer DrainOpponents for "each opponent loses N life and you gain N life".
            if needle == " and you gain " && lower[..idx].contains("loses ") {
                continue;
            }
            if lower[idx + needle.len()..].contains(" and ") {
                return None;
            }
            let left = text[..idx].trim();
            let right = text[idx + " and ".len()..].trim();
            let mut left_fx = try_one(left)?;
            let right_fx = try_one(right)?;
            if left_fx.iter().any(|e| matches!(e, Effect::Unknown))
                || right_fx.iter().any(|e| matches!(e, Effect::Unknown))
            {
                return None;
            }
            left_fx.extend(right_fx);
            return Some(left_fx);
        }
    }
    None
}

fn try_put_two_counters(lower: &str, text: &str) -> Option<Vec<Effect>> {
    if !lower.starts_with("put ") || !lower.contains(" counter and ") {
        return None;
    }
    let after_put = lower
        .strip_prefix("put a ")
        .or_else(|| lower.strip_prefix("put an "))?;
    let and_needle = if after_put.contains(" counter and an ") {
        " counter and an "
    } else if after_put.contains(" counter and a ") {
        " counter and a "
    } else {
        return None;
    };
    let (c1_phrase, rest) = after_put.split_once(and_needle)?;
    let (c2_phrase, on_chunk) = rest.split_once(" counter on ")?;
    let c1 = parse_counter_name(c1_phrase)?;
    let c2 = parse_counter_name(c2_phrase)?;
    let on_orig = {
        let l = text.to_ascii_lowercase();
        let Some(idx) = l.rfind(" counter on ") else {
            return None;
        };
        text[idx + " counter on ".len()..]
            .trim()
            .trim_end_matches('.')
            .to_string()
    };
    let on = parse_object_ref_on(on_chunk.trim().trim_end_matches('.'), &on_orig)?;
    Some(vec![
        Effect::put_n_counters(c1, on.clone(), 1),
        Effect::put_n_counters(c2, on, 1),
    ])
}

fn try_drain_opponents(lower: &str) -> Option<Effect> {
    // each opponent loses N life and you gain N life
    let rest = lower.strip_prefix("each opponent loses ")?;
    let (n_str, rest) = rest.split_once(" life and you gain ")?;
    let amount: i64 = parse_small_amount(n_str.trim())?;
    let gain = rest.strip_suffix(" life")?.trim();
    let gain_n: i64 = parse_small_amount(gain)?;
    if amount != gain_n {
        return None;
    }
    Some(Effect::DrainOpponents { amount })
}

fn try_lose_life(lower: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    for who in ["each opponent", "target opponent", "target player"] {
        let prefix = format!("{who} loses ");
        let Some(rest) = lower.strip_prefix(&prefix) else {
            continue;
        };
        let n = rest.strip_suffix(" life")?.trim();
        if n.contains(" and ") {
            return None;
        }
        let amount = parse_small_amount(n)?;
        return Some(Effect::LoseLife {
            amount,
            who: Recipient::parse_who(who)?,
        });
    }
    None
}

fn try_investigate(lower: &str) -> Option<Effect> {
    match lower.trim().trim_end_matches('.') {
        "investigate" => Some(Effect::keyword_action_amount("investigate", 1)),
        "investigate twice" => Some(Effect::keyword_action_amount("investigate", 2)),
        _ => None,
    }
}

fn try_connive(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    if lower == "you may have it connive" {
        return Some(Effect::connive(
            Some(ObjectRef::same_as_pronoun(
                current_deixis().unwrap_or(DiscourseRole::EventSubject),
            )),
            true,
        ));
    }
    if lower == "you may connive" {
        return Some(Effect::connive(None, true));
    }
    if lower == "connive" || lower == "it connives" {
        return Some(Effect::connive(
            Some(ObjectRef::same_as_pronoun(
                current_deixis().unwrap_or(DiscourseRole::EventSubject),
            )),
            false,
        ));
    }
    if let Some(subj) = lower.strip_suffix(" connives") {
        let subj = subj.trim();
        if subj.is_empty() || subj.contains(',') || subj == "it" {
            return None;
        }
        let orig = text
            .trim()
            .trim_end_matches('.')
            .strip_suffix(" connives")
            .or_else(|| text.trim().trim_end_matches('.').strip_suffix(" Connives"))
            .unwrap_or(subj)
            .trim()
            .to_string();
        let subject = subject_object_ref(&orig);
        if matches!(&subject, ObjectRef::Filter { filter } if filter.is_empty_match()) {
            // Named hosts stay empty until `fix_connive_source_name_refs`.
            if !orig.chars().next().is_some_and(|c| c.is_uppercase()) {
                return None;
            }
        }
        return Some(Effect::connive(Some(subject), false));
    }
    None
}

fn parse_small_amount(s: &str) -> Option<i64> {
    match s {
        "one" | "a" | "an" => Some(1),
        "two" => Some(2),
        "three" => Some(3),
        _ => s.parse().ok(),
    }
}

fn try_draw(lower: &str) -> Option<Effect> {
    let lower = lower.strip_prefix("you ").unwrap_or(lower);
    if let Some(fx) = try_draw_with_who(lower) {
        return Some(fx);
    }
    if lower == "draw a card" || lower.starts_with("draw a card.") {
        return Some(Effect::DrawCards {
            amount: 1,
            quantity: None,
            who: None,
        });
    }
    if lower == "draw two cards" {
        return Some(Effect::DrawCards {
            amount: 2,
            quantity: None,
            who: None,
        });
    }
    if lower == "draw three cards" {
        return Some(Effect::DrawCards {
            amount: 3,
            quantity: None,
            who: None,
        });
    }
    if lower == "draw four cards" {
        return Some(Effect::DrawCards {
            amount: 4,
            quantity: None,
            who: None,
        });
    }
    if lower == "draw x cards" {
        return Some(Effect::DrawCards {
            amount: -1,
            quantity: None,
            who: None,
        });
    }
    let rest = lower.strip_prefix("draw ")?;
    if rest.contains(" then ") || rest.contains(" and ") && rest.contains("lose") {
        return None;
    }
    let n = rest.strip_suffix(" cards")?.trim();
    let amount = match n {
        "two" => 2,
        "three" => 3,
        "four" => 4,
        "x" => -1,
        _ => n.parse().ok()?,
    };
    Some(Effect::DrawCards {
        amount,
        quantity: None,
        who: None,
    })
}

fn try_draw_with_who(lower: &str) -> Option<Effect> {
    for who in ["target player", "target opponent", "each opponent", "each player"] {
        let prefix = format!("{who} draws ");
        let Some(rest) = lower.strip_prefix(&prefix) else {
            continue;
        };
        let rest = rest.trim().trim_end_matches('.');
        let amount = if rest == "a card" {
            1
        } else {
            let n = rest.strip_suffix(" cards")?.trim();
            match n {
                "two" => 2,
                "three" => 3,
                "four" => 4,
                "x" => -1,
                _ => n.parse().ok()?,
            }
        };
        return Some(Effect::DrawCards {
            amount,
            quantity: None,
            who: Recipient::parse_who(who),
        });
    }
    None
}

fn try_if_you_control(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let rest = lower.strip_prefix("if you control ")?;
    let (filter_lower, payoff_lower) = rest.split_once(", ")?;
    if filter_lower.is_empty() || payoff_lower.is_empty() {
        return None;
    }
    let comma = text.find(',')?;
    let filter_text = text.get("if you control ".len()..comma)?.trim();
    let payoff_text = text.get(comma + 1..)?.trim();
    let filter = np::parse(&format!("{filter_text} you control"));
    if filter.is_empty_match() {
        return None;
    }
    let effects = parse_effect_text(payoff_text);
    if effects.is_empty()
        || effects
            .iter()
            .any(|effect| matches!(effect, Effect::Unknown))
    {
        return None;
    }
    Some(Effect::Conditional {
        condition: Condition::atom(CondPred::Controls { filter }),
        effects,
    })
}

fn try_scry_surveil(lower: &str) -> Option<Effect> {
    if let Some(rest) = lower.strip_prefix("scry ") {
        let mut parts = rest.split_whitespace();
        let n = parts.next()?.trim_end_matches('.').parse().ok()?;
        // Reject compound payloads ("scry 1 and put …").
        if parts.next().is_some() {
            return None;
        }
        return Some(Effect::keyword_action_amount("scry", n));
    }
    if let Some(rest) = lower.strip_prefix("surveil ") {
        let mut parts = rest.split_whitespace();
        let n = parts.next()?.trim_end_matches('.').parse().ok()?;
        if parts.next().is_some() {
            return None;
        }
        return Some(Effect::keyword_action_amount("surveil", n));
    }
    None
}

fn try_put_counters(lower: &str, text: &str) -> Option<Effect> {
    if !lower.starts_with("put ") || !lower.contains("counter") {
        return None;
    }
    if lower.contains(" and ") {
        return None;
    }
    let amount = if lower.starts_with("put a ") || lower.starts_with("put an ") {
        1
    } else if lower.starts_with("put two ") {
        2
    } else if lower.starts_with("put three ") {
        3
    } else {
        return None;
    };
    let after_put = lower
        .strip_prefix("put a ")
        .or_else(|| lower.strip_prefix("put an "))
        .or_else(|| lower.strip_prefix("put two "))
        .or_else(|| lower.strip_prefix("put three "))?;
    let (counter_phrase, rest) = after_put.split_once(" on ")?;
    let counter = parse_counter_name(counter_phrase)?;
    let (on_chunk, for_each) = match rest.split_once(" for each ") {
        Some((on, fe)) => (on.trim(), Some(fe.trim())),
        None => (rest.trim(), None),
    };
    let on_orig = {
        let l = text.to_ascii_lowercase();
        let Some(idx) = l.find(" on ") else {
            return None;
        };
        let after = text[idx + 4..].trim();
        let end = after
            .find(" for each ")
            .unwrap_or_else(|| after.find('.').unwrap_or(after.len()));
        after[..end].trim().trim_end_matches('.').to_string()
    };
    let on = parse_object_ref_on(on_chunk, &on_orig)?;
    let quantity = if let Some(fe) = for_each {
        let fe = fe.trim().trim_end_matches('.');
        let (cnt_phrase, on_fe) = fe.split_once(" on ")?;
        let counted = parse_counter_name(cnt_phrase)?;
        let on_ref = parse_object_ref_on(on_fe, on_fe)?;
        Quantity::ForEach {
            count: Count::Counters {
                counter: counted,
                on: on_ref,
            },
        }
    } else {
        Quantity::Fixed { amount }
    };
    Some(Effect::PutCounters {
        counter,
        on,
        quantity,
    })
}

fn parse_counter_name(phrase: &str) -> Option<String> {
    let p = phrase
        .trim()
        .trim_end_matches(" counters")
        .trim_end_matches(" counter")
        .trim();
    if p.is_empty() {
        return None;
    }
    if p == "+1/+1" {
        return Some("+1/+1".into());
    }
    Some(p.to_string())
}

fn parse_object_ref_on(chunk_lower: &str, chunk_orig: &str) -> Option<ObjectRef> {
    let c = chunk_lower.trim().trim_end_matches('.');
    match c {
        "him" | "her" => Some(ObjectRef::Source),
        // Token anaphora (`on it` after create) — CreatedByEffect, creature tip.
        // Power-up / named-host parse sets SOURCE_CARD_NAME so `on it` is the source.
        "it" => {
            if current_source_name().is_some() {
                Some(ObjectRef::Source)
            } else {
                Some(ObjectRef::created_by_effect())
            }
        }
        "this" | "this creature" | "this permanent" | "this artifact" | "this enchantment"
        | "this land" => Some(ObjectRef::source()),
        "them" => Some(ObjectRef::filter_text(
            chunk_orig.trim().trim_end_matches('.'),
        )),
        "target creature" => Some(ObjectRef::target_creature()),
        "target creature you control" => Some(ObjectRef::target_creature_you_control()),
        _ if c.starts_with("up to ") && c.contains(" target ") => {
            let orig = chunk_orig.trim().trim_end_matches('.');
            Some(ObjectRef::Target {
                filter: np::parse(orig),
            })
        }
        _ => {
            // Short proper-name / nickname recipients (`on Abomination`),
            // or quantified filters (`each other Hero you control`).
            let orig = chunk_orig.trim().trim_end_matches('.');
            if orig.is_empty() || orig.len() > 64 || orig.contains(" and ") {
                return None;
            }
            let lower = orig.to_ascii_lowercase();
            if source_name_matches(orig) {
                Some(named_source_ref())
            } else if lower.starts_with("each ") || lower.starts_with("all ") {
                let filter = np::parse(orig);
                if filter.is_empty_match() {
                    None
                } else {
                    Some(ObjectRef::Filter { filter })
                }
            } else if orig
                .chars()
                .next()
                .is_some_and(|ch| ch.is_uppercase() || ch == '"')
            {
                Some(ObjectRef::filter_text(orig))
            } else {
                None
            }
        }
    }
}

/// True when the NP itself is a target phrase (`target …`, `another target …`,
/// `up to N target …`), not when “target” appears later as nested
/// `target player` / `target opponent`.
fn is_target_np(lower: &str) -> bool {
    let s = lower.strip_prefix("another ").unwrap_or(lower);
    let s = s.strip_prefix("each of ").unwrap_or(s);
    let s = if let Some(rest) = s.strip_prefix("up to ") {
        rest.split_once(' ').map(|(_, r)| r).unwrap_or(rest)
    } else {
        s
    };
    s.starts_with("target ")
}

fn subject_object_ref(printed: &str) -> ObjectRef {
    let printed = printed.trim().trim_end_matches('.');
    let lower = printed.to_ascii_lowercase();
    if is_target_np(&lower) {
        ObjectRef::Target {
            filter: np::parse(printed),
        }
    } else if lower == "self" {
        ObjectRef::Source
    } else if lower.starts_with("each other ")
        || lower.starts_with("each ")
        || lower.starts_with("all ")
        || lower.starts_with("creatures ")
        || lower.starts_with("heroes ")
        || lower.starts_with("villains ")
    {
        ObjectRef::Filter {
            filter: np::parse(printed),
        }
    } else {
        printed_ref(printed)
    }
}

fn try_pump(lower: &str, text: &str) -> Option<Effect> {
    // target creature gets +N/+M …
    let idx = lower
        .find(" gets +")
        .or_else(|| lower.find(" get +"))
        .or_else(|| lower.find(" gets -"))
        .or_else(|| lower.find(" get -"))?;
    let after = &lower[idx..];
    let after = after
        .strip_prefix(" gets ")
        .or_else(|| after.strip_prefix(" get "))?;
    let (power, toughness, rest) = parse_pt(after)?;
    let rest = rest
        .trim()
        .trim_start_matches(',')
        .trim()
        .strip_prefix("until end of turn")
        .unwrap_or(rest.trim())
        .trim()
        .trim_start_matches(',')
        .trim();
    // Refuse compound payloads ("… and gains hexproof", etc.) — keep as Clause.
    if !rest.is_empty() {
        return None;
    }
    let filter = text[..text.len().min(idx)]
        .trim()
        .trim_end_matches(',')
        .to_string();
    let filter = if filter.is_empty() {
        "self".into()
    } else {
        filter
    };
    // Conditional pumps stay Clause (`If that card is a Hero card, NAME gets …`).
    let fl = filter.to_ascii_lowercase();
    if fl.starts_with("if ") || fl.contains(", if ") {
        return None;
    }
    Some(Effect::pump_fixed(
        power,
        toughness,
        subject_object_ref(&filter),
        lower.contains("until end of turn"),
    ))
}

fn try_pump_and_gains(lower: &str, text: &str) -> Option<Vec<Effect>> {
    // SUBJECT gets/get +N/+M and gains/gain KEYWORD until end of turn
    let gain_needle = if lower.contains(" and gains ") {
        " and gains "
    } else if lower.contains(" and gain ") {
        " and gain "
    } else {
        return None;
    };
    if !lower.contains(" until end of turn") {
        return None;
    }
    let idx = lower
        .find(" gets +")
        .or_else(|| lower.find(" gets -"))
        .or_else(|| lower.find(" get +"))
        .or_else(|| lower.find(" get -"))?;
    let after = lower[idx..]
        .strip_prefix(" gets ")
        .or_else(|| lower[idx..].strip_prefix(" get "))?;
    let (power, toughness, _rest) = parse_pt(after)?;
    let after_gain = lower[idx + lower[idx..].find(gain_needle)? + gain_needle.len()..].trim();
    let kw_part = after_gain.strip_suffix(" until end of turn")?.trim();
    if kw_part.is_empty() || kw_part.contains(',') || kw_part.contains('"') {
        return None;
    }
    let filter = text[..text.len().min(idx)]
        .trim()
        .trim_end_matches(',')
        .to_string();
    if filter.is_empty() {
        return None;
    }
    let keyword = kw_part.replace(' ', "_");
    Some(vec![
        Effect::pump_fixed(power, toughness, subject_object_ref(&filter), true),
        {
            let what = printed_ref(&filter);
            Effect::GrantKeyword {
                keyword,
                to: if what.is_anaphor_ref() {
                    EffectTo::Ref { what }
                } else {
                    EffectTo::Filter {
                        filter: np::parse(&filter),
                    }
                },
            }
        },
    ])
}

fn try_have_keyword(lower: &str, text: &str) -> Option<Effect> {
    // Continuous: SUBJECT have/has KEYWORD (no UEOT)
    if lower.contains(" until end of turn")
        || lower.contains(" gains ")
        || lower.contains(" gain ")
        || lower.contains(" and ")
    {
        return None;
    }
    let (idx, verb_len) = if let Some(i) = lower.find(" have ") {
        (i, " have ".len())
    } else if let Some(i) = lower.find(" has ") {
        (i, " has ".len())
    } else {
        return None;
    };
    let kw = lower[idx + verb_len..].trim().trim_end_matches('.');
    if kw.is_empty() || kw.contains(',') || kw.contains('"') {
        return None;
    }
    let keyword = match kw {
        "first strike" | "double strike" | "indestructible" | "hexproof" | "lifelink"
        | "deathtouch" | "menace" | "trample" | "vigilance" | "flying" | "haste" | "reach"
        | "defender" | "flash" | "prowess" => kw.replace(' ', "_"),
        other if !other.contains(' ') && other.len() <= 24 => other.replace(' ', "_"),
        _ => return None,
    };
    let subject = text[..text.len().min(idx)]
        .trim()
        .trim_end_matches(',')
        .to_string();
    if subject.is_empty() {
        return None;
    }
    Some(Effect::GrantKeyword {
        keyword,
        to: {
            let what = printed_ref(&subject);
            if what.is_anaphor_ref() {
                EffectTo::Ref { what }
            } else {
                EffectTo::Filter {
                    filter: np::parse(&subject),
                }
            }
        },
    })
}

fn try_put_rest_on_bottom(lower: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    if lower == "put the rest on the bottom of your library in any order" {
        return Some(Effect::PutRestOnBottom { random: false });
    }
    if lower == "put the rest on the bottom of your library in a random order" {
        return Some(Effect::PutRestOnBottom { random: true });
    }
    None
}

fn try_may_play_that_card(lower: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    if lower == "until the end of your next turn, you may play that card" {
        return Some(Effect::MayPlay {
            what: ObjectRef::that_card(),
            duration: Some(Duration::until_your_next_turn()),
        });
    }
    if lower == "you may play that card until the end of your next turn" {
        return Some(Effect::MayPlay {
            what: ObjectRef::that_card(),
            duration: Some(Duration::until_your_next_turn()),
        });
    }
    if lower == "you may play that card this turn" {
        return Some(Effect::MayPlay {
            what: ObjectRef::that_card(),
            duration: Some(Duration::until_end_of_turn()),
        });
    }
    None
}

fn try_add_mana_effect(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    if !lower.starts_with("add ") {
        return None;
    }
    let (mana_lower, xdef) = if let Some((head, where_rest)) = split_trailing_where_x_is(lower) {
        let (xdef, ok) = parse_x_def_from_where(where_rest, text)?;
        if !ok {
            return Some(Effect::Unknown);
        }
        (head, Some(xdef))
    } else if lower.contains(" where ") {
        return None;
    } else {
        (lower, None)
    };
    // Split optional spend restriction clause (same or next sentence).
    let spend_markers = [". spend this mana only to ", " spend this mana only to "];
    let cant_markers = [
        ". this mana can't be spent to ",
        " this mana can't be spent to ",
    ];
    let mut mana_lower = mana_lower;
    let mut spend = None;
    let mut cant = None;
    for marker in spend_markers {
        if let Some(idx) = mana_lower.find(marker) {
            mana_lower = mana_lower[..idx].trim();
            let l = text.to_ascii_lowercase();
            if let Some(i) = l.find(marker) {
                spend = Some(crate::compile::spend_restriction::parse_spend_restriction(
                    text[i + marker.len()..].trim().trim_end_matches('.'),
                ));
            }
            break;
        }
    }
    for marker in cant_markers {
        if let Some(idx) = mana_lower.find(marker) {
            mana_lower = mana_lower[..idx].trim();
            let l = text.to_ascii_lowercase();
            if let Some(i) = l.find(marker) {
                cant = Some(crate::compile::spend_restriction::parse_spend_restriction(
                    text[i + marker.len()..].trim().trim_end_matches('.'),
                ));
            }
            break;
        }
    }
    let mana = match mana_lower {
        "add one mana of any color" | "add mana of any color" => "any".into(),
        "add two mana of any one color" => "2 any_one".into(),
        "add x mana of any one color" => "X any_one".into(),
        other if other.starts_with("add {") => other["add ".len()..].trim().to_string(),
        _ => return None,
    };
    Some(Effect::AddMana {
        mana,
        x: xdef,
        spend_only: spend,
        cant_spend_to: cant,
    })
}

fn try_draw_and_lose_life(lower: &str) -> Option<Vec<Effect>> {
    // you draw a card and lose N life
    let rest = lower
        .trim()
        .trim_end_matches('.')
        .strip_prefix("you draw a card and lose ")?;
    let n = rest.strip_suffix(" life")?.trim();
    let amount: i64 = parse_small_amount(n)?;
    Some(vec![
        Effect::draw_cards(1),
        Effect::LoseLife {
            amount,
            who: Recipient::You,
        },
    ])
}

fn try_choose_new_targets(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let optional = lower.starts_with("you may ");
    let rest = lower
        .strip_prefix("you may choose new targets for ")
        .or_else(|| lower.strip_prefix("choose new targets for "))?;
    let for_what = text
        .trim()
        .trim_end_matches('.')
        .to_ascii_lowercase()
        .find(" for ")
        .and_then(|i| {
            let orig = text.trim().trim_end_matches('.');
            Some(orig[i + " for ".len()..].trim().to_string())
        })
        .unwrap_or_else(|| rest.to_string());
    Some(Effect::ChooseNewTargets {
        optional,
        for_what: Some(for_what),
    })
}

fn try_spells_cost_less(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let this_turn = lower.ends_with(" this turn");
    let core = lower.strip_suffix(" this turn").unwrap_or(lower).trim();
    let (spells_l, amount) = core.split_once(" cost ")?;
    let amount = amount.strip_suffix(" less to cast")?.trim();
    if !amount.starts_with('{') {
        return None;
    }
    if !spells_l.contains("spell") {
        return None;
    }
    let spells = {
        let l = text.to_ascii_lowercase();
        let Some(idx) = l.find(" cost ") else {
            return None;
        };
        text[..idx].trim().to_string()
    };
    Some(Effect::SpellsCostLess {
        spells,
        amount: amount.to_string(),
        this_turn,
    })
}

fn try_abilities_cost_less(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    if !lower.ends_with(" less to activate") {
        return None;
    }
    let core = lower.strip_suffix(" less to activate")?;
    let (left, amount) = core.rsplit_once(" cost ")?;
    let amount = amount.trim();
    if !amount.starts_with('{') {
        return None;
    }
    let abilities_idx = left.find(" abilities of ")?;
    let tag_part = left[..abilities_idx].trim();
    let ability_tags = match tag_part {
        "power-up" | "power up" => vec!["power_up".into()],
        _ => return None,
    };
    let after_of = &left[abilities_idx + " abilities of ".len()..];
    let other = after_of.starts_with("other ");
    let sources = sources_from_abilities_cost_less(text)?;
    if sources.is_empty_match() {
        return Some(Effect::Unknown);
    }
    Some(Effect::AbilitiesCostLess {
        amount: amount.to_string(),
        sources,
        ability_tags,
        other,
    })
}

fn sources_from_abilities_cost_less(text: &str) -> Option<crate::ir::ObjectFilter> {
    let fl = text.to_ascii_lowercase();
    let i = fl.find(" abilities of ")?;
    let after = &text[i + " abilities of ".len()..];
    let after_l = after.to_ascii_lowercase();
    let j = after_l.find(" cost ")?;
    let mut phrase = after[..j].trim();
    if phrase.to_ascii_lowercase().starts_with("other ") {
        phrase = phrase["other ".len()..].trim();
    }
    let among = crate::np::parse(phrase);
    if among.is_empty_match() {
        return None;
    }
    Some(among)
}

fn try_damage(lower: &str, text: &str) -> Option<Effect> {
    // deals N damage to … / deals damage equal to his|its|their power to …
    let idx = lower.find(" deals ")?;
    let dealer = parse_damage_dealer(&text[..idx]);
    let after = &lower[idx + " deals ".len()..];
    let any_other = lower.contains("to any other target");
    let any = lower.contains("to any target") || any_other;

    if let Some(rest) = after.strip_prefix("damage equal to ") {
        let which = if rest.starts_with("his power")
            || rest.starts_with("its power")
            || rest.starts_with("their power")
        {
            crate::ir::CharacteristicKey::Power
        } else if rest.starts_with("his toughness")
            || rest.starts_with("its toughness")
            || rest.starts_with("their toughness")
        {
            crate::ir::CharacteristicKey::Toughness
        } else {
            return None;
        };
        if !any {
            return None;
        }
        let of = dealer.clone().unwrap_or(ObjectRef::Source);
        let filter = if any_other {
            TargetFilter::any_other_target()
        } else {
            TargetFilter::any_target()
        };
        return Some(Effect::Damage {
            amount: 0,
            x: Some(crate::ir::XDef::Characteristic { of, which }),
            targets: vec![Target::Target { filter }],
            recipients: vec![],
            dealer,
        });
    }

    let amount = if after.starts_with("x damage") {
        if let Some((head, where_rest)) = split_trailing_where_x_is(lower) {
            if !head.contains("x damage") {
                return None;
            }
            let (xdef, ok) = parse_x_def_from_where(where_rest, text)?;
            if !ok {
                return Some(Effect::Unknown);
            }
            if any {
                let filter = if any_other {
                    TargetFilter::any_other_target()
                } else {
                    TargetFilter::any_target()
                };
                return Some(Effect::Damage {
                    amount: 0,
                    x: Some(xdef),
                    targets: vec![Target::Target { filter }],
                    recipients: vec![],
                    dealer,
                });
            }
            if let Some(damage_to_idx) = head.find(" damage to ") {
                let who_text = head[damage_to_idx + " damage to ".len()..].trim();
                if let Some(recipient) = Recipient::parse_who(who_text) {
                    return Some(Effect::Damage {
                        amount: 0,
                        x: Some(xdef),
                        targets: vec![],
                        recipients: vec![recipient],
                        dealer,
                    });
                }
            }
            return None;
        }
        -1
    } else {
        let n = after.split_whitespace().next()?;
        n.parse().ok()?
    };
    if !after.contains("damage") {
        return None;
    }
    if any {
        let filter = if any_other {
            TargetFilter::any_other_target()
        } else {
            TargetFilter::any_target()
        };
        return Some(Effect::Damage {
            amount,
            x: None,
            targets: vec![Target::Target { filter }],
            recipients: vec![],
            dealer,
        });
    }
    if let Some(idx) = lower.find(" to each ") {
        let orig_after = text.get(idx + " to each ".len()..).unwrap_or("");
        let chunks = split_and_each(orig_after);
        let mut recipients = Vec::new();
        let mut ok = true;
        for chunk in &chunks {
            if let Some(filter) = parse_each_filter(chunk) {
                recipients.push(Recipient::Each { filter });
            } else {
                ok = false;
                break;
            }
        }
        if ok && !recipients.is_empty() {
            return Some(Effect::Damage {
                amount,
                x: None,
                targets: vec![],
                recipients,
                dealer,
            });
        }
    }
    if let Some(recipient) = after
        .find(" damage to ")
        .and_then(|idx| Recipient::parse_who(&after[idx + " damage to ".len()..]))
    {
        return Some(Effect::Damage {
            amount,
            x: None,
            targets: vec![],
            recipients: vec![recipient],
            dealer,
        });
    }
    if let Some((targets, recipients)) =
        parse_damage_to_target(after, text.get(idx + " deals ".len()..).unwrap_or(after))
    {
        return Some(Effect::Damage {
            amount,
            x: None,
            targets,
            recipients,
            dealer,
        });
    }
    None
}

fn parse_damage_to_target(
    after_lower: &str,
    after_orig: &str,
) -> Option<(Vec<Target>, Vec<Recipient>)> {
    let needle = " damage to ";
    let idx = after_lower.find(needle)?;
    let target_lower = after_lower[idx + needle.len()..]
        .trim()
        .trim_end_matches('.');
    let target_orig = after_orig
        .get(idx + needle.len()..)
        .unwrap_or(target_lower)
        .trim()
        .trim_end_matches('.');
    if target_lower.starts_with("target ")
        || target_lower.starts_with("up to ")
        || target_lower.starts_with("another ")
    {
        let np = np::parse(target_orig);
        return Some((
            vec![Target::Target {
                filter: TargetFilter {
                    np,
                    ..TargetFilter::default()
                },
            }],
            vec![],
        ));
    }
    None
}

fn parse_damage_dealer(dealer_text: &str) -> Option<ObjectRef> {
    let d = dealer_text.trim();
    if d.is_empty() || d.eq_ignore_ascii_case("it") {
        return None;
    }
    let lower = d.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "this creature" | "this permanent" | "this card" | "this saga"
    ) {
        return Some(ObjectRef::Source);
    }
    Some(printed_ref(d))
}

fn parse_each_filter(chunk: &str) -> Option<ObjectFilter> {
    let chunk = chunk.trim().trim_end_matches('.').trim();
    let lower = chunk.to_ascii_lowercase();
    if lower == "opponent" || lower == "opponents" {
        return Some(ObjectFilter {
            context: crate::ir::MatchContext {
                players: Some("opponents".into()),
                ..Default::default()
            },
            ..ObjectFilter::default()
        });
    }
    if let Some(rest) = lower.strip_prefix("non-") {
        let (_sub, ty) = rest.split_once(' ')?;
        if ty != "creature" {
            return None;
        }
        let orig_sub = chunk.get(4..)?.split_whitespace().next()?;
        return Some(ObjectFilter {
            characteristics: crate::ir::Characteristics {
                types: vec!["creature".into()],
                not_subtypes: vec![orig_sub.to_string()],
                ..Default::default()
            },
            ..ObjectFilter::default()
        });
    }
    None
}

fn split_and_each(s: &str) -> Vec<&str> {
    let lower = s.to_ascii_lowercase();
    let needle = " and each ";
    let mut out = Vec::new();
    let mut start = 0;
    while let Some(rel) = lower.get(start..).and_then(|t| t.find(needle)) {
        let abs = start + rel;
        out.push(s[start..abs].trim());
        start = abs + needle.len();
    }
    out.push(s[start..].trim().trim_end_matches('.').trim());
    out
}

fn try_gain_life(lower: &str) -> Option<Effect> {
    // you gain N life
    let rest = lower.strip_prefix("you gain ")?;
    let n = rest.strip_suffix(" life")?.trim();
    let amount: i64 = match n {
        "one" => 1,
        "two" => 2,
        "three" => 3,
        _ => n.parse().ok()?,
    };
    Some(Effect::GainLife { amount })
}

fn try_fight(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let text = text.trim().trim_end_matches('.');
    // `fight TARGET` / `Fight TARGET`
    if let Some(rest) = lower.strip_prefix("fight ") {
        let filter = text
            .get("fight ".len()..)
            .unwrap_or(rest)
            .trim()
            .to_string();
        if filter.is_empty() || filter.len() > 80 {
            return None;
        }
        return Some(Effect::Fight {
            subject: None,
            filter: np::parse(&filter),
        });
    }
    // `SUBJECT fights TARGET`
    let idx = lower.find(" fights ")?;
    let subj_l = lower[..idx].trim();
    if subj_l.is_empty() || subj_l.contains(',') {
        return None;
    }
    let filter_l = lower[idx + " fights ".len()..].trim();
    if filter_l.is_empty() || filter_l.len() > 80 {
        return None;
    }
    let subject = {
        let s = text[..idx].trim();
        let sl = s.to_ascii_lowercase();
        if s.is_empty() {
            None
        } else if matches!(
            sl.as_str(),
            "it" | "this" | "this creature" | "this permanent"
        ) {
            Some(ObjectRef::Source)
        } else {
            Some(subject_object_ref(s))
        }
    };
    let filter = text[idx + " fights ".len()..].trim().to_string();
    Some(Effect::Fight {
        subject,
        filter: np::parse(&filter),
    })
}

fn try_tap_untap(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    if let Some(rest) = lower.strip_prefix("tap ") {
        if rest.contains(" and ") || rest.contains(',') {
            return None;
        }
        let filter = text
            .get(4..)
            .unwrap_or(rest)
            .trim()
            .trim_end_matches('.')
            .to_string();
        if filter.is_empty() || filter.len() > 48 {
            return None;
        }
        return Some(Effect::Tap {
            filter: np::parse(&filter),
        });
    }
    if let Some(rest) = lower.strip_prefix("untap ") {
        if rest.contains(" and ") || rest.contains(',') {
            return None;
        }
        let filter = text
            .get(6..)
            .unwrap_or(rest)
            .trim()
            .trim_end_matches('.')
            .to_string();
        if filter.is_empty() || filter.len() > 48 {
            return None;
        }
        return Some(Effect::Untap {
            what: subject_object_ref(&filter),
        });
    }
    None
}

fn parse_pt(s: &str) -> Option<(i64, i64, &str)> {
    let s = s.trim();
    let bytes = s.as_bytes();
    let mut i = 0;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        i += 1;
    }
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i >= bytes.len() || bytes[i] != b'/' {
        return None;
    }
    i += 1;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        i += 1;
    }
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    let (a, b) = s[..i].split_once('/')?;
    Some((a.parse().ok()?, b.parse().ok()?, s[i..].trim()))
}

fn number_after(s: &str) -> Option<i64> {
    let tok = s.split_whitespace().next()?.trim_end_matches('.');
    match tok {
        "one" | "a" | "an" => Some(1),
        "two" => Some(2),
        "three" => Some(3),
        "four" => Some(4),
        "x" => Some(-1),
        _ => tok.parse().ok(),
    }
}

#[cfg(test)]
#[path = "../../../tests_unit/compile/effect_text.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../tests_unit/compile/patterns/e12_abilities_cost_less.rs"]
mod e12_abilities_cost_less_tests;

#[path = "../../../tests_unit/compile/patterns/e12_draw_for_each.rs"]
mod e12_draw_for_each_tests;

#[path = "../../../tests_unit/compile/patterns/e12_armor_wars.rs"]
mod e12_armor_wars_tests;

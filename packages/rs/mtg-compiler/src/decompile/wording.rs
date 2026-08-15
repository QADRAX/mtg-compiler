//! Typed GameLine → oracle wording (no recoverable English required).

use crate::ir::{
    Ability, AsPermanent, Count, Effect, ObjectRef, Quantity, Restriction, TriggerEvent,
};

/// Source permanent types for `this enchantment` / `this creature` phrasing.
#[derive(Debug, Clone, Copy, Default)]
pub struct EmitCtx<'a> {
    pub source_types: &'a [String],
}

/// True when this ability can be reconstructed without `oracleParagraph` / effect `text`.
pub fn can_emit_ability(a: &Ability, ctx: &EmitCtx<'_>) -> bool {
    emit_ability(a, ctx).is_some()
}

/// Emit one ability paragraph from typed IR.
pub fn emit_ability(a: &Ability, ctx: &EmitCtx<'_>) -> Option<String> {
    match a {
        Ability::TriggeredAbility {
            when: Some(when),
            effects,
            condition: None,
            restrictions,
            modal: None,
            ..
        } if restrictions.is_empty() => emit_triggered(when, effects, ctx),
        Ability::SpellAbility {
            effects: Some(fx),
            modal: None,
            ..
        } => emit_effects_sentence(fx, ctx),
        Ability::StaticAbility {
            restrictions,
            effects,
            condition: None,
            ..
        } if effects.is_empty() && restrictions.as_slice() == [Restriction::MustAttack] => {
            Some(must_attack_quote().to_string())
        }
        _ => None,
    }
}

fn emit_triggered(when: &TriggerEvent, effects: &[Effect], ctx: &EmitCtx<'_>) -> Option<String> {
    let prefix = emit_trigger_event(when)?;
    let body = join_triggered_effects(effects, ctx)?;
    Some(format!("{prefix}{body}"))
}

fn emit_trigger_event(when: &TriggerEvent) -> Option<String> {
    if when.event == "begin_combat" && when.player.as_deref() == Some("you") {
        if when.filter.is_some() || when.text.is_some() {
            return None;
        }
        return Some("At the beginning of combat on your turn, ".into());
    }
    None
}

fn join_triggered_effects(effects: &[Effect], ctx: &EmitCtx<'_>) -> Option<String> {
    let parts: Vec<String> = effects
        .iter()
        .map(|e| emit_effect(e, ctx))
        .collect::<Option<Vec<_>>>()?;
    join_effect_parts(&parts)
}

fn join_effect_parts(parts: &[String]) -> Option<String> {
    match parts {
        [] => None,
        [one] => Some(ensure_sentence_period(one)),
        [first, second] => Some(format!(
            "{}, then {}.",
            first.trim_end_matches('.'),
            lowercase_first(second.trim_end_matches('.'))
        )),
        [first, mids @ .., last] => {
            let mut out = first.clone();
            for mid in mids {
                out.push(' ');
                out.push_str(&capitalize_first(mid.trim_end_matches('.')));
            }
            out.push_str(", then ");
            out.push_str(&lowercase_first(last.trim_end_matches('.')));
            out.push('.');
            Some(out)
        }
    }
}

fn emit_effects_sentence(fx: &[Effect], ctx: &EmitCtx<'_>) -> Option<String> {
    let parts: Vec<String> = fx
        .iter()
        .map(|e| emit_effect(e, ctx))
        .collect::<Option<Vec<_>>>()?;
    join_effect_parts(&parts).map(|s| capitalize_first(&s))
}

fn emit_effect(e: &Effect, ctx: &EmitCtx<'_>) -> Option<String> {
    match e {
        Effect::CreateToken {
            text: None,
            quantity,
            token_blueprint: Some(bp),
        } => emit_create_token(quantity.as_ref(), bp),
        Effect::CreateToken {
            text: Some(text), ..
        } => Some(text.trim().trim_end_matches('.').to_string()),
        Effect::PutCounters {
            counter,
            on,
            quantity,
        } => emit_put_counters(counter, on, quantity, ctx),
        Effect::DrawCards { amount } => Some(if *amount == 1 {
            "Draw a card".into()
        } else {
            format!("Draw {amount} cards")
        }),
        Effect::GainLife { amount } => Some(format!("You gain {amount} life")),
        Effect::Scry { amount } => Some(format!("Scry {amount}")),
        Effect::Surveil { amount } => Some(format!("Surveil {amount}")),
        Effect::Clause { text, .. } => Some(text.trim().trim_end_matches('.').to_string()),
        _ => None,
    }
}

fn emit_create_token(quantity: Option<&Quantity>, bp: &AsPermanent) -> Option<String> {
    if bp.predefined.is_some() {
        // Predefined tokens not in this Alien oleada emitter set.
        return None;
    }
    let state = bp.state.as_ref()?;
    let amount = match quantity {
        Some(Quantity::Fixed { amount }) => *amount,
        _ => return None,
    };
    if amount != 1 {
        return None;
    }
    let power = state.power.as_deref()?;
    let toughness = state.toughness.as_deref()?;
    let color = state.colors.as_ref()?.first().and_then(|c| color_word(c))?;
    let subtype = state.subtypes.first()?;
    if !state.types.iter().any(|t| t == "creature") {
        return None;
    }

    let mut with_parts: Vec<String> = Vec::new();
    for a in &bp.abilities {
        match a {
            Ability::KeywordAbility { keyword } => {
                with_parts.push(keyword.replace('_', " "));
            }
            Ability::StaticAbility {
                restrictions,
                effects,
                condition: None,
                ..
            } if effects.is_empty() && restrictions.as_slice() == [Restriction::MustAttack] => {
                with_parts.push(format!("\"{}\"", must_attack_quote()));
            }
            _ => return None,
        }
    }

    let mut s = format!("create a {power}/{toughness} {color} {subtype} creature token");
    if !with_parts.is_empty() {
        s.push_str(" with ");
        s.push_str(&join_with_list(&with_parts));
    }
    Some(s)
}

fn emit_put_counters(
    counter: &str,
    on: &ObjectRef,
    quantity: &Quantity,
    ctx: &EmitCtx<'_>,
) -> Option<String> {
    let article_counter = counter_phrase(counter);
    let on_phrase = emit_object_ref(on, ctx)?;
    match quantity {
        Quantity::Fixed { amount: 1 } => {
            Some(format!("Put {article_counter} on {on_phrase}"))
        }
        Quantity::ForEach {
            count:
                Count::Counters {
                    counter: counted,
                    on: counted_on,
                },
        } => {
            let counted_on_phrase = emit_object_ref(counted_on, ctx)?;
            Some(format!(
                "Put {article_counter} on {on_phrase} for each {counted} counter on {counted_on_phrase}"
            ))
        }
        _ => None,
    }
}

fn emit_object_ref(r: &ObjectRef, ctx: &EmitCtx<'_>) -> Option<String> {
    match r {
        ObjectRef::It => Some("it".into()),
        ObjectRef::This => {
            let noun = if ctx.source_types.iter().any(|t| t == "enchantment") {
                "enchantment"
            } else if ctx.source_types.iter().any(|t| t == "creature") {
                "creature"
            } else if let Some(t) = ctx.source_types.first() {
                t.as_str()
            } else {
                "permanent"
            };
            Some(format!("this {noun}"))
        }
        ObjectRef::You => Some("you".into()),
        _ => None,
    }
}

fn must_attack_quote() -> &'static str {
    "This token attacks each combat if able."
}

fn counter_phrase(counter: &str) -> String {
    let article = if starts_with_vowel_sound(counter) {
        "an"
    } else {
        "a"
    };
    format!("{article} {counter} counter")
}

fn starts_with_vowel_sound(s: &str) -> bool {
    matches!(
        s.chars().next().map(|c| c.to_ascii_lowercase()),
        Some('a' | 'e' | 'i' | 'o' | 'u')
    )
}

fn color_word(c: &str) -> Option<&'static str> {
    match c {
        "W" => Some("white"),
        "U" => Some("blue"),
        "B" => Some("black"),
        "R" => Some("red"),
        "G" => Some("green"),
        _ => None,
    }
}

fn join_with_list(parts: &[String]) -> String {
    match parts {
        [] => String::new(),
        [one] => one.clone(),
        [a, b] => format!("{a} and {b}"),
        _ => {
            let (last, rest) = parts.split_last().unwrap();
            format!("{} and {last}", rest.join(", "))
        }
    }
}

fn ensure_sentence_period(s: &str) -> String {
    let t = s.trim();
    if t.ends_with('.') {
        t.to_string()
    } else {
        format!("{t}.")
    }
}

fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_ascii_uppercase().to_string() + chars.as_str(),
        None => String::new(),
    }
}

fn lowercase_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_ascii_lowercase().to_string() + chars.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
#[path = "../../tests_unit/decompile/wording.rs"]
mod tests;


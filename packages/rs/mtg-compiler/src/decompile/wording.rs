//! Typed GameLine → oracle wording (no recoverable English required).

use crate::ir::{
    Ability, ActivationCosts, AsPermanent, Count, Effect, EffectTo, Mode, Modal, ObjectRef,
    Quantity, Restriction, TriggerEvent,
};

/// Source permanent types for `this enchantment` / `this creature` phrasing.
#[derive(Debug, Clone, Copy, Default)]
pub struct EmitCtx<'a> {
    pub source_types: &'a [String],
    pub source_supertypes: &'a [String],
}

/// True when this ability can be reconstructed without `oracleParagraph` / effect `text`.
pub fn can_emit_ability(a: &Ability, ctx: &EmitCtx<'_>) -> bool {
    match a {
        Ability::KeywordAbility { keyword } => emit_keyword_slug(keyword).is_some(),
        Ability::KeywordLine { text } => !text.trim().is_empty(),
        _ => emit_ability(a, ctx).is_some(),
    }
}

/// Emit a list of abilities as oracle paragraphs (coalesces adjacent keywords).
pub fn emit_ability_list(abilities: &[Ability], ctx: &EmitCtx<'_>) -> Option<String> {
    let mut paras = Vec::new();
    let mut i = 0;
    while i < abilities.len() {
        if let Ability::KeywordAbility { .. } = &abilities[i] {
            let mut slugs = Vec::new();
            while i < abilities.len() {
                if let Ability::KeywordAbility { keyword } = &abilities[i] {
                    slugs.push(keyword.as_str());
                    i += 1;
                } else {
                    break;
                }
            }
            paras.push(emit_keyword_line(&slugs)?);
            continue;
        }
        if let Some(p) = emit_ability(&abilities[i], ctx) {
            paras.push(p);
        } else {
            return None;
        }
        i += 1;
    }
    if paras.is_empty() {
        None
    } else {
        Some(paras.join("\n"))
    }
}

/// Emit one ability paragraph from typed IR.
pub fn emit_ability(a: &Ability, ctx: &EmitCtx<'_>) -> Option<String> {
    match a {
        Ability::KeywordAbility { keyword } => emit_keyword_slug(keyword),
        Ability::KeywordLine { text } => {
            let t = text.trim();
            if t.is_empty() {
                None
            } else {
                Some(t.to_string())
            }
        }
        Ability::TriggeredAbility {
            name,
            when: Some(when),
            effects,
            condition: None,
            restrictions,
            modal: None,
            ..
        } if restrictions.is_empty()
            || restrictions.as_slice() == [Restriction::OncePerTurn] =>
        {
            let mut body = emit_triggered(when, effects, ctx)?;
            if restrictions.as_slice() == [Restriction::OncePerTurn] {
                body = format!(
                    "{} This ability triggers only once each turn.",
                    body.trim_end_matches('.')
                );
            }
            Some(with_ability_name(name, body))
        }
        Ability::TriggeredAbility {
            name,
            when: Some(when),
            effects,
            condition: None,
            restrictions,
            modal: Some(modal),
            ..
        } if effects.is_empty() && restrictions.is_empty() => {
            let body = emit_triggered_modal(when, modal, ctx)?;
            Some(with_ability_name(name, body))
        }
        Ability::SpellAbility {
            effects: Some(fx),
            modal: None,
            ..
        } => emit_effects_sentence(fx, ctx),
        Ability::SpellAbility {
            effects: None,
            modal: Some(modal),
            ..
        } => emit_spell_modal(modal, ctx),
        Ability::ActivatedAbility {
            name,
            costs: Some(costs),
            effects: Some(fx),
            limits: None,
            tags,
            timing: None,
            ..
        } if tags.as_ref().map(|t| t.is_empty()).unwrap_or(true) => {
            let body = emit_effects_sentence(fx, ctx)?;
            let prefix = activation_prefix(costs);
            let mut s = with_ability_name(name, format!("{prefix}{body}"));
            if is_basic_land(ctx) && name.is_none() {
                // Basic lands print intrinsic mana as reminder text.
                s = format!("({s})");
            }
            Some(s)
        }
        Ability::StaticAbility {
            restrictions,
            effects,
            condition: None,
            ..
        } if effects.is_empty() && restrictions.as_slice() == [Restriction::MustAttack] => {
            Some(must_attack_quote().to_string())
        }
        Ability::StaticAbility {
            restrictions,
            effects,
            condition: None,
            ..
        } if restrictions.is_empty() && !effects.is_empty() => {
            emit_static_grants(effects, ctx)
        }
        _ => None,
    }
}

fn is_basic_land(ctx: &EmitCtx<'_>) -> bool {
    ctx.source_supertypes
        .iter()
        .any(|s| s.eq_ignore_ascii_case("Basic"))
        && ctx.source_types.iter().any(|t| t == "land")
}

fn with_ability_name(name: &Option<String>, body: String) -> String {
    match name {
        Some(n) if !n.is_empty() => format!("{n} — {body}"),
        _ => body,
    }
}

fn activation_prefix(costs: &ActivationCosts) -> String {
    let mut parts = Vec::new();
    if let Some(m) = &costs.mana_cost {
        parts.push(m.clone());
    }
    if costs.tap == Some(true) {
        parts.push("{T}".into());
    }
    if let Some(extra) = &costs.extra {
        parts.extend(extra.iter().cloned());
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!("{}: ", parts.join(", "))
    }
}

/// Emit CR title for a keyword slug (`flying` → `Flying`, `ward_2` → `Ward {2}`).
pub fn emit_keyword_slug(slug: &str) -> Option<String> {
    let s = slug.trim().to_ascii_lowercase();
    if let Some((base, n)) = s.rsplit_once('_') {
        if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) {
            return match base {
                "ward" => Some(format!("Ward {{{n}}}")),
                "crew" => Some(format!("Crew {n}")),
                "cycling" => Some(format!("Cycling {{{n}}}")),
                _ => {
                    let title = keyword_title(base)?;
                    Some(format!("{title} {n}"))
                }
            };
        }
    }
    keyword_title(&s)
}

fn keyword_title(slug: &str) -> Option<String> {
    let words: Vec<&str> = slug.split('_').filter(|w| !w.is_empty()).collect();
    if words.is_empty() {
        return None;
    }
    // Known multi-word CR titles.
    let joined = words.join(" ");
    Some(capitalize_first(&joined))
}

fn emit_keyword_line(slugs: &[&str]) -> Option<String> {
    if slugs.is_empty() {
        return None;
    }
    let mut parts = Vec::new();
    for (i, slug) in slugs.iter().enumerate() {
        let t = emit_keyword_slug(slug)?;
        if i == 0 {
            parts.push(t);
        } else {
            parts.push(lowercase_first(&t));
        }
    }
    Some(parts.join(", "))
}

fn emit_triggered(when: &TriggerEvent, effects: &[Effect], ctx: &EmitCtx<'_>) -> Option<String> {
    let prefix = emit_trigger_event(when, ctx)?;
    let body = join_triggered_effects(effects, ctx)?;
    Some(format!("{prefix}{body}"))
}

fn emit_triggered_modal(when: &TriggerEvent, modal: &Modal, ctx: &EmitCtx<'_>) -> Option<String> {
    let prefix = emit_trigger_event(when, ctx)?;
    let choose = emit_choose(&modal.choose)?;
    let bullets = emit_modes(&modal.modes, ctx)?;
    Some(format!("{prefix}{choose}\n{bullets}"))
}

fn emit_spell_modal(modal: &Modal, ctx: &EmitCtx<'_>) -> Option<String> {
    let choose = emit_choose(&modal.choose)?;
    let bullets = emit_modes(&modal.modes, ctx)?;
    Some(format!("{choose}\n{bullets}"))
}

fn emit_choose(choose: &str) -> Option<String> {
    match choose {
        "one" => Some("Choose one —".into()),
        "one_not_chosen_this_turn" => {
            Some("Choose one that hasn't been chosen this turn —".into())
        }
        "two" => Some("Choose two —".into()),
        _ => None,
    }
}

fn emit_modes(modes: &[Mode], ctx: &EmitCtx<'_>) -> Option<String> {
    let mut lines = Vec::new();
    for m in modes {
        let body = emit_effects_sentence(&m.effects, ctx)?;
        let line = match &m.name {
            Some(n) if !n.is_empty() => format!("• {n} — {body}"),
            _ => format!("• {body}"),
        };
        lines.push(line);
    }
    if lines.is_empty() {
        None
    } else {
        Some(lines.join("\n"))
    }
}

fn emit_trigger_event(when: &TriggerEvent, ctx: &EmitCtx<'_>) -> Option<String> {
    if when.filter.is_some() {
        return None;
    }
    if when.event == "begin_combat" && when.player.as_deref() == Some("you") {
        if when.text.is_some() {
            return None;
        }
        return Some("At the beginning of combat on your turn, ".into());
    }
    if when.event == "etb" && when.text.is_none() {
        let noun = source_noun(ctx);
        return Some(format!("When this {noun} enters, "));
    }
    if when.event == "landfall" && when.text.is_none() {
        return Some("Whenever a land you control enters, ".into());
    }
    if when.event == "cast_noncreature_spell" && when.text.is_none() {
        return Some("Whenever you cast a noncreature spell, ".into());
    }
    None
}

fn source_noun(ctx: &EmitCtx<'_>) -> &'static str {
    if ctx.source_types.iter().any(|t| t == "enchantment") {
        "enchantment"
    } else if ctx.source_types.iter().any(|t| t == "creature") {
        "creature"
    } else if ctx.source_types.iter().any(|t| t == "artifact") {
        "artifact"
    } else if ctx.source_types.iter().any(|t| t == "land") {
        "land"
    } else {
        "permanent"
    }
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
    // Spell/activated bodies are usually separate sentences, not "then".
    join_effect_sentences(&parts)
}

fn join_effect_sentences(parts: &[String]) -> Option<String> {
    match parts {
        [] => None,
        [one] => Some(ensure_sentence_period(&capitalize_first(one))),
        many => {
            let joined = many
                .iter()
                .map(|p| ensure_sentence_period(&capitalize_first(p)))
                .collect::<Vec<_>>()
                .join(" ");
            Some(joined)
        }
    }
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
        Effect::DrawCards { amount } => Some(match *amount {
            1 => "draw a card".into(),
            2 => "draw two cards".into(),
            n => format!("draw {n} cards"),
        }),
        Effect::GainLife { amount } => Some(format!("you gain {amount} life")),
        Effect::Scry { amount } => Some(format!("scry {amount}")),
        Effect::Surveil { amount } => Some(format!("surveil {amount}")),
        Effect::AddMana { mana, spend_only } => emit_add_mana(mana, spend_only.as_deref()),
        Effect::Mill { amount } => Some(if *amount == 1 {
            "mill a card".into()
        } else {
            format!("mill {amount} cards")
        }),
        Effect::Destroy { filter } => Some(format!("destroy {filter}")),
        Effect::Exile { filter } => Some(format!("exile {filter}")),
        Effect::Pump {
            power,
            toughness,
            filter,
            until_end_of_turn,
        } => {
            let pt = format_pt(*power, *toughness);
            let verb = get_verb(filter);
            let mut s = format!("{filter} {verb} {pt}");
            if *until_end_of_turn {
                s.push_str(" until end of turn");
            }
            Some(s)
        }
        Effect::GrantKeyword { keyword, to } => {
            let subject = emit_effect_to(to)?;
            let kw = emit_keyword_slug(keyword)
                .map(|s| lowercase_first(&s))
                .unwrap_or_else(|| keyword.replace('_', " "));
            Some(format!("{subject} gains {kw} until end of turn"))
        }
        Effect::ModifyPt {
            power,
            toughness,
            to,
        } => {
            let subject = emit_effect_to(to)?;
            let pt = format_pt(*power, *toughness);
            let verb = get_verb(&subject);
            Some(format!("{subject} {verb} {pt}"))
        }
        Effect::CantAttackOrBlock { to } => {
            let subject = emit_effect_to(to)?;
            Some(format!("{subject} can't attack or block"))
        }
        Effect::SacrificeSelf => {
            let noun = source_noun(ctx);
            Some(format!("sacrifice this {noun}"))
        }
        Effect::Discard {
            your_hand: true,
            ..
        } => Some("discard your hand".into()),
        Effect::Discard {
            amount: 1,
            your_hand: false,
        } => Some("discard a card".into()),
        Effect::Discard {
            amount: n,
            your_hand: false,
        } => Some(match *n {
            2 => "discard two cards".into(),
            3 => "discard three cards".into(),
            n => format!("discard {n} cards"),
        }),
        Effect::Sacrifice { filter } => Some(format!("sacrifice {filter}")),
        Effect::ReturnToHand { filter, from } => {
            Some(format!("return {filter} from your {from} to your hand"))
        }
        // Clause retains recoverable English — never treat as typed emit.
        Effect::Clause { .. } => None,
        _ => None,
    }
}

fn format_pt(power: i64, toughness: i64) -> String {
    let neg = power < 0 || toughness < 0;
    format!("{}/{}", format_pt_half(power, neg), format_pt_half(toughness, neg))
}

fn format_pt_half(n: i64, neg_context: bool) -> String {
    if n > 0 {
        format!("+{n}")
    } else if n < 0 {
        n.to_string()
    } else if neg_context {
        "-0".into()
    } else {
        "+0".into()
    }
}

fn get_verb(subject: &str) -> &'static str {
    let s = subject.to_ascii_lowercase();
    // Plural subjects: "creatures you control", "Heroes you control", "Other Merfolk…"
    if s.starts_with("creatures ")
        || s.starts_with("heroes ")
        || s.starts_with("other ")
        || s.contains("creatures you control")
        || s.contains("heroes you control")
        || s.contains("merfolk you control")
    {
        "get"
    } else {
        "gets"
    }
}

fn emit_effect_to(to: &EffectTo) -> Option<String> {
    match to {
        EffectTo::EnchantedCreature => Some("enchanted creature".into()),
        EffectTo::EquippedCreature => Some("equipped creature".into()),
        EffectTo::Filter { you_and_other } => Some(you_and_other.clone()),
    }
}

fn emit_static_grants(effects: &[Effect], ctx: &EmitCtx<'_>) -> Option<String> {
    // Pacifism / Bonesplitter style: one subject, multiple grant fragments.
    if let [Effect::CantAttackOrBlock { to }] = effects {
        let subject = emit_effect_to(to)?;
        return Some(capitalize_first(&format!(
            "{subject} can't attack or block."
        )));
    }
    // Enchanted/equipped creature gets +N/+M [and has keywords…]
    let (subject, rest) = match effects.first() {
        Some(Effect::ModifyPt { to, power, toughness }) => {
            let subject = emit_effect_to(to)?;
            let pt = format_pt(*power, *toughness);
            let verb = get_verb(&subject);
            (subject, format!("{verb} {pt}"))
        }
        Some(Effect::GrantKeyword { to, keyword }) if effects.len() == 1 => {
            let subject = emit_effect_to(to)?;
            let kw = emit_keyword_slug(keyword)
                .map(|s| lowercase_first(&s))
                .unwrap_or_else(|| keyword.replace('_', " "));
            return Some(capitalize_first(&format!("{subject} has {kw}.")));
        }
        _ => {
            return emit_effects_sentence(effects, ctx);
        }
    };
    let mut body = rest;
    for e in effects.iter().skip(1) {
        match e {
            Effect::GrantKeyword { keyword, to: t2 } => {
                let _ = emit_effect_to(t2)?;
                let kw = emit_keyword_slug(keyword)
                    .map(|s| lowercase_first(&s))
                    .unwrap_or_else(|| keyword.replace('_', " "));
                if body.contains(" has ") {
                    body.push_str(" and ");
                    body.push_str(&kw);
                } else {
                    body.push_str(" and has ");
                    body.push_str(&kw);
                }
            }
            Effect::ModifyPt { .. } => return None,
            _ => {
                let frag = emit_effect(e, ctx)?;
                body.push_str(" and ");
                body.push_str(&lowercase_first(&frag));
            }
        }
    }
    Some(capitalize_first(&format!("{subject} {body}.")))
}

fn emit_add_mana(mana: &str, spend_only: Option<&str>) -> Option<String> {
    // Reject mana blobs that still embed activation timing / leftover sentence text.
    if mana.contains("Activate") || mana.contains(". ") || mana.contains('\n') {
        return None;
    }
    let core = if mana == "any" {
        "Add one mana of any color".to_string()
    } else if mana == "2 any_one" {
        "Add two mana of any one color".to_string()
    } else if mana == "X any_one" {
        "Add X mana of any one color".to_string()
    } else if mana.starts_with('{')
        && mana.ends_with('}')
        && mana
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "{}WUBRGCor/ ".contains(c))
    {
        format!("Add {mana}")
    } else {
        return None;
    };
    match spend_only {
        Some(s) => Some(format!("{core}. Spend this mana only to {s}")),
        None => Some(core),
    }
}

fn emit_create_token(quantity: Option<&Quantity>, bp: &AsPermanent) -> Option<String> {
    let amount = match quantity {
        Some(Quantity::Fixed { amount }) => *amount,
        _ => return None,
    };
    if amount < 1 {
        return None;
    }

    if let Some(pre) = bp.predefined.as_deref() {
        let label = match pre.to_ascii_lowercase().as_str() {
            "treasure" => "Treasure",
            "food" => "Food",
            other => return Some(format!("create a {} token", capitalize_first(other))),
        };
        return Some(match amount {
            1 => format!("create a {label} token"),
            n => format!("create {n} {label} tokens"),
        });
    }

    let state = bp.state.as_ref()?;
    let power = state.power.as_deref()?;
    let toughness = state.toughness.as_deref()?;
    let color = color_phrase(state.colors.as_deref())?;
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

    let qty = match amount {
        1 => "a".to_string(),
        2 => "two".to_string(),
        3 => "three".to_string(),
        n => n.to_string(),
    };
    let token_word = if amount == 1 { "token" } else { "tokens" };
    let mut s = format!(
        "create {qty} {power}/{toughness} {color} {subtype} creature {token_word}"
    );
    if !with_parts.is_empty() {
        s.push_str(" with ");
        s.push_str(&join_with_list(&with_parts));
    }
    Some(s)
}

fn color_phrase(colors: Option<&[String]>) -> Option<String> {
    match colors {
        None | Some([]) => Some("colorless".into()),
        Some([c]) => color_word(c).map(str::to_string),
        Some(_) => None, // multi-color: later oleada
    }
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
        Quantity::Fixed { amount: n } if *n > 1 => {
            Some(format!("Put {n} {counter} counters on {on_phrase}"))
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
        ObjectRef::This => Some(format!("this {}", source_noun(ctx))),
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

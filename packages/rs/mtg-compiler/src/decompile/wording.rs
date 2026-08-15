//! Typed GameLine → oracle wording (no recoverable English required).

use crate::ir::{
    Ability, ActivationCosts, AsPermanent, Count, Effect, EffectTo, Mode, Modal, ObjectFilter,
    ObjectRef, Quantity, Restriction, Target, TriggerEvent,
};

/// Source permanent types for `this enchantment` / `this creature` phrasing.
#[derive(Debug, Clone, Copy, Default)]
pub struct EmitCtx<'a> {
    pub source_types: &'a [String],
    pub source_supertypes: &'a [String],
    pub source_subtypes: &'a [String],
    pub source_name: Option<&'a str>,
}

/// True when this ability can be reconstructed without `oracleParagraph` / effect `text`.
pub fn can_emit_ability(a: &Ability, ctx: &EmitCtx<'_>) -> bool {
    match a {
        Ability::KeywordAbility { keyword } => emit_keyword_slug(keyword).is_some(),
        Ability::KeywordAbilities { keywords } => keywords
            .iter()
            .all(|k| emit_keyword_slug(k).is_some()),
        Ability::KeywordLine { text } => !text.trim().is_empty(),
        _ => emit_ability(a, ctx).is_some(),
    }
}

/// Emit a list of abilities as oracle paragraphs (coalesces adjacent keywords).
pub fn emit_ability_list(abilities: &[Ability], ctx: &EmitCtx<'_>) -> Option<String> {
    let mut paras = Vec::new();
    for a in abilities {
        if let Ability::KeywordAbilities { keywords } = a {
            let slugs: Vec<&str> = keywords.iter().map(|s| s.as_str()).collect();
            paras.push(emit_keyword_line(&slugs)?);
            continue;
        }
        if let Ability::KeywordAbility { keyword } = a {
            paras.push(emit_keyword_slug(keyword)?);
            continue;
        }
        if let Some(p) = emit_ability(a, ctx) {
            paras.push(p);
        } else {
            return None;
        }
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
        Ability::KeywordAbilities { keywords } => {
            let slugs: Vec<&str> = keywords.iter().map(|s| s.as_str()).collect();
            emit_keyword_line(&slugs)
        }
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
            if when.event == "etb"
                && when.text.is_none()
                && matches!(effects.as_slice(), [Effect::Connive { subject: None }])
            {
                let noun = source_noun(ctx);
                let body = format!("When this {noun} enters, it connives.");
                return Some(with_ability_name(name, body));
            }
            let mut body = emit_triggered(when, effects, ctx)?;
            if restrictions.as_slice() == [Restriction::OncePerTurn] {
                body = format!(
                    "{}. This ability triggers only once each turn.",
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
        } => emit_spell_effects(fx, ctx),
        Ability::SpellAbility {
            effects: None,
            modal: Some(modal),
            ..
        } => emit_spell_modal(modal, ctx),
        Ability::ActivatedAbility {
            name,
            costs: Some(costs),
            effects: Some(fx),
            limits,
            tags,
            timing,
            ..
        } if can_emit_activated(limits.as_ref(), tags.as_ref())
            && timing_ok(timing.as_deref()) =>
        {
            if tags
                .as_ref()
                .is_some_and(|t| t.iter().any(|x| x == "equip"))
            {
                return emit_equip(costs);
            }
            let body = emit_effects_sentence(fx, ctx)?;
            let prefix = activation_prefix(costs);
            let power_up = is_power_up(limits.as_ref(), tags.as_ref());
            let display_name = if power_up && name.is_none() {
                Some("Power-up".into())
            } else {
                name.clone()
            };
            let mut s = with_ability_name(&display_name, format!("{prefix}{body}"));
            if let Some(t) = timing {
                let t = t.trim().trim_end_matches('.');
                s = format!("{}. {t}.", s.trim_end_matches('.'));
            }
            if is_basic_land(ctx) && display_name.is_none() {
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
            name,
            restrictions,
            effects,
            condition: None,
            ..
        } if restrictions.is_empty() && !effects.is_empty() => {
            if let [Effect::Enchant { filter }] = effects.as_slice() {
                // Oracle enchant lines omit the trailing period.
                return Some(with_ability_name(name, format!("Enchant {filter}")));
            }
            let body = emit_static_grants(effects, ctx)?;
            Some(with_ability_name(name, body))
        }
        Ability::ReplacementEffect {
            when,
            effects,
            ..
        } if when == "enters" && effects.as_slice() == [Effect::EntersTapped] => {
            let noun = source_noun(ctx);
            Some(format!("This {noun} enters tapped."))
        }
        Ability::ReplacementEffect {
            when,
            effects,
            ..
        } if when == "enters" => emit_enters_with_counters(effects, ctx),
        Ability::StaticAbility {
            name,
            restrictions,
            effects,
            condition: Some(cond),
            ..
        } if restrictions.is_empty() && !effects.is_empty() => {
            let body = emit_static_grants(effects, ctx)?;
            let cond_text = emit_condition(cond, ctx)?;
            let mid = mid_sentence_clause(body.trim_end_matches('.'));
            Some(with_ability_name(
                name,
                format!("As long as {cond_text}, {mid}."),
            ))
        }
        Ability::SagaChapter { chapter, effects, .. } => {
            let roman = saga_roman(*chapter)?;
            let body = emit_effects_sentence(effects, ctx)?;
            Some(format!("{roman} — {body}"))
        }
        _ => None,
    }
}

fn can_emit_activated(limits: Option<&crate::ir::AbilityLimits>, tags: Option<&Vec<String>>) -> bool {
    let tags_ok = match tags {
        None => true,
        Some(t) if t.is_empty() => true,
        Some(t) if t.iter().all(|x| x == "equip" || x == "power_up") => true,
        _ => false,
    };
    if !tags_ok {
        return false;
    }
    match limits {
        None => true,
        Some(l) => {
            // Power-up once limits are implicit (reminder stripped); no extra emit text.
            l.once_per_turn.is_none()
                && (l.power_up == Some(true) || l.power_up.is_none())
                && (l.once.is_none() || l.power_up == Some(true))
        }
    }
}

fn is_power_up(limits: Option<&crate::ir::AbilityLimits>, tags: Option<&Vec<String>>) -> bool {
    limits.and_then(|l| l.power_up) == Some(true)
        || tags.is_some_and(|t| t.iter().any(|x| x == "power_up"))
}

fn timing_ok(timing: Option<&str>) -> bool {
    match timing {
        None => true,
        Some(t) => {
            let l = t.to_ascii_lowercase();
            l == "activate only as a sorcery"
                || l == "activate only during your turn"
                || l.starts_with("activate only if ")
        }
    }
}

fn emit_equip(costs: &ActivationCosts) -> Option<String> {
    let cost = costs.mana_cost.as_deref()?;
    if costs.tap == Some(true) || costs.extra.as_ref().is_some_and(|e| !e.is_empty()) {
        return None;
    }
    // Oracle Equip lines omit the trailing period.
    Some(format!("Equip {cost}"))
}

fn saga_roman(chapter: i64) -> Option<&'static str> {
    Some(match chapter {
        1 => "I",
        2 => "II",
        3 => "III",
        4 => "IV",
        5 => "V",
        6 => "VI",
        7 => "VII",
        8 => "VIII",
        9 => "IX",
        10 => "X",
        _ => return None,
    })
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
                "landcycling" => Some(format!("Landcycling {{{n}}}")),
                "basic_landcycling" => Some(format!("Basic landcycling {{{n}}}")),
                "typecycling" => Some(format!("Typecycling {{{n}}}")),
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

pub fn emit_keyword_line(slugs: &[&str]) -> Option<String> {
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
    // Mid-sentence after a trigger: "…, choose one —" not "…, Choose one —".
    Some(format!("{prefix}{}\n{bullets}", lowercase_first(&choose)))
}

fn emit_spell_modal(modal: &Modal, ctx: &EmitCtx<'_>) -> Option<String> {
    let choose = emit_choose(&modal.choose)?;
    let bullets = emit_modes(&modal.modes, ctx)?;
    Some(format!("{choose}\n{bullets}"))
}

fn emit_choose(choose: &str) -> Option<String> {
    match choose {
        "one" => Some("Choose one —".into()),
        "one_or_both" => Some("Choose one or both —".into()),
        "one_or_both_if_teamwork" => Some(
            "Choose one. If this spell was cast using teamwork, choose both instead.".into(),
        ),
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
    // Named catalog only — never emit raw `when.text` as a full when-clause.
    if when.event == "raw" {
        return None;
    }
    if when.event == "begin_combat" && when.player.as_deref() == Some("you") {
        if when.text.is_some() {
            return None;
        }
        return Some("At the beginning of combat on your turn, ".into());
    }
    // Self-name events store the printed subject in `text` (operand, not raw when).
    if when.event.ends_with("_named") {
        let n = when.text.as_deref()?;
        return Some(match when.event.as_str() {
            "etb_named" => format!("When {n} enters, "),
            "dies_named" => format!("When {n} dies, "),
            "attacks_named" => format!("Whenever {n} attacks, "),
            "attacks_alone_named" => format!("Whenever {n} attacks alone, "),
            "combat_damage_to_player_named" => {
                format!("Whenever {n} deals combat damage to a player, ")
            }
            "dealt_damage_named" => format!("Whenever {n} is dealt damage, "),
            "etb_or_attacks_named" => format!("Whenever {n} enters or attacks, "),
            "tapped_teamwork_named" => {
                format!("Whenever {n} becomes tapped to pay a teamwork cost, ")
            }
            _ => return None,
        });
    }
    if when.text.is_some() {
        return None;
    }
    let noun = source_noun(ctx);
    Some(match when.event.as_str() {
        "etb" => format!("When this {noun} enters, "),
        "dies" => "When this creature dies, ".into(),
        "landfall" => "Whenever a land you control enters, ".into(),
        "cast_noncreature_spell" => "Whenever you cast a noncreature spell, ".into(),
        "attacks_alone" => "Whenever a creature you control attacks alone, ".into(),
        "etb_other_villain" => "Whenever another Villain you control enters, ".into(),
        "etb_villain" => "Whenever a Villain you control enters, ".into(),
        "you_attack" => "Whenever you attack, ".into(),
        "you_gain_life" => "Whenever you gain life, ".into(),
        "you_draw_a_card" => "Whenever you draw a card, ".into(),
        "your_end_step" => "At the beginning of your end step, ".into(),
        "your_first_main" => "At the beginning of your first main phase, ".into(),
        "equipped_attacks" => "Whenever equipped creature attacks, ".into(),
        "equipped_attacks_alone" => "Whenever equipped creature attacks alone, ".into(),
        "equipped_becomes_tapped" => "Whenever equipped creature becomes tapped, ".into(),
        "enchanted_attacks_or_blocks" => {
            "Whenever enchanted creature attacks or blocks, ".into()
        }
        "cast_spell_targeting_creature_you_control" => {
            "Whenever you cast a spell that targets a creature you control, ".into()
        }
        "etb_other_creature" => "Whenever another creature you control enters, ".into(),
        "etb_creature_you_control" => "Whenever a creature you control enters, ".into(),
        "etb_artifact_you_control" => "Whenever an artifact you control enters, ".into(),
        "etb_other_artifact" => "Whenever another artifact you control enters, ".into(),
        "dies_villain" => "Whenever a Villain you control dies, ".into(),
        "you_discard_a_card" => "Whenever you discard a card, ".into(),
        "cast_villain_spell" => "Whenever you cast a Villain spell, ".into(),
        "draw_second_card" => "Whenever you draw your second card each turn, ".into(),
        "etb_other_nontoken_hero" => {
            "Whenever another nontoken Hero you control enters, ".into()
        }
        "merfolk_attack_player" => {
            "Whenever one or more Merfolk you control attack a player, ".into()
        }
        "creature_tapped_during_your_turn" => {
            "Whenever a creature you control becomes tapped during your turn, ".into()
        }
        "etb_equipment_you_control" => "Whenever an Equipment you control enters, ".into(),
        "dies_attacking_creature_you_control" => {
            "Whenever an attacking creature you control dies, ".into()
        }
        "equipped_creature_you_control_attacks" => {
            "Whenever an equipped creature you control attacks, ".into()
        }
        "put_p1p1_on_other_creature" => {
            "Whenever you put a +1/+1 counter on another creature, ".into()
        }
        "put_p1p1_on_a_creature" => {
            "Whenever you put a +1/+1 counter on a creature, ".into()
        }
        "ability_targets_player_or_permanent" => {
            "Whenever a player or permanent becomes the target of an ability you control, ".into()
        }
        "heroes_deal_damage_to_player" => {
            "Whenever one or more Heroes you control deal damage to a player, ".into()
        }
        "other_nonland_returned_to_hand" => {
            "Whenever another nonland permanent you control is returned to its owner's hand, ".into()
        }
        _ => return None,
    })
}

fn source_noun(ctx: &EmitCtx<'_>) -> &'static str {
    let sub = |name: &str| {
        ctx.source_subtypes
            .iter()
            .any(|s| s.eq_ignore_ascii_case(name))
    };
    if sub("Equipment") {
        "Equipment"
    } else if sub("Aura") {
        "Aura"
    } else if sub("Vehicle") {
        "Vehicle"
    } else if ctx.source_types.iter().any(|t| t == "enchantment") {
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
    let parts = emit_effect_parts(effects, ctx)?;
    if looks_like_then_chain(effects) {
        join_effect_parts(&parts)
    } else if looks_like_and_chain(effects) {
        join_effect_and(&parts)
    } else if looks_like_sentence_chain(effects) {
        join_trigger_sentences(&parts)
    } else {
        join_effect_parts(&parts)
    }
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
    let parts = emit_effect_parts(fx, ctx)?;
    // Create-then-pump (and similar) preserve oracle "then" joining.
    if looks_like_then_chain(fx) {
        let joined = join_effect_parts(&parts)?;
        Some(capitalize_first(&joined))
    } else if looks_like_and_chain(fx) {
        let joined = join_effect_and(&parts)?;
        Some(capitalize_first(&joined))
    } else if looks_like_sentence_chain(fx) {
        join_trigger_sentences(&parts).map(|s| capitalize_first(&s))
    } else {
        // Spell/activated bodies are usually separate sentences, not "then".
        join_effect_sentences(&parts)
    }
}

fn looks_like_and_chain(fx: &[Effect]) -> bool {
    matches!(
        fx,
        [Effect::PutCounters { .. }, Effect::DrawCards { .. }]
            | [Effect::Scry { .. }, Effect::PutCounters { .. }]
            | [Effect::DrawCards { .. }, Effect::PutCounters { .. }]
            | [Effect::CreateToken { .. }, Effect::PutCounters { .. }]
    )
}

fn looks_like_sentence_chain(fx: &[Effect]) -> bool {
    matches!(
        fx,
        [Effect::PutCounters { .. }, Effect::Damage { .. }]
            | [Effect::PutCounters { .. }, Effect::Fight { .. }]
            | [Effect::PutCounters { .. }, Effect::Scry { .. }]
            | [Effect::DrainOpponents { .. }, Effect::PutCounters { .. }]
            | [Effect::LoseLife { .. }, Effect::PutCounters { .. }]
            | [Effect::Attach { .. }, Effect::GrantKeyword { .. }]
            | [Effect::Attach { .. }, Effect::Untap { .. }]
            | [Effect::CounterSpell { .. }, Effect::CounterSpell { .. }]
    )
}

fn join_effect_and(parts: &[String]) -> Option<String> {
    match parts {
        [a, b] => Some(format!(
            "{} and {}.",
            a.trim_end_matches('.'),
            lowercase_first(b.trim_end_matches('.'))
        )),
        _ => join_effect_parts(parts),
    }
}

fn join_trigger_sentences(parts: &[String]) -> Option<String> {
    match parts {
        [] => None,
        [one] => Some(ensure_sentence_period(one)),
        many => {
            let mut out = String::new();
            for (i, p) in many.iter().enumerate() {
                if i > 0 {
                    out.push(' ');
                }
                let piece = if i == 0 {
                    p.trim_end_matches('.').to_string()
                } else {
                    capitalize_first(p.trim_end_matches('.'))
                };
                out.push_str(&piece);
                out.push('.');
            }
            Some(out)
        }
    }
}

fn emit_effect_parts(effects: &[Effect], ctx: &EmitCtx<'_>) -> Option<Vec<String>> {
    let mut parts = Vec::new();
    let mut i = 0;
    while i < effects.len() {
        if let Effect::GrantKeyword { to, .. } = &effects[i] {
            let mut kws = Vec::new();
            let subject_to = to.clone();
            while i < effects.len() {
                match &effects[i] {
                    Effect::GrantKeyword { keyword, to: t2 } if t2 == &subject_to => {
                        let kw = emit_keyword_slug(keyword)
                            .map(|s| lowercase_first(&s))
                            .unwrap_or_else(|| keyword.replace('_', " "));
                        kws.push(kw);
                        i += 1;
                    }
                    _ => break,
                }
            }
            let subject = emit_effect_to(&subject_to)?;
            parts.push(format!(
                "{subject} gains {} until end of turn",
                join_with_list(&kws)
            ));
            continue;
        }
        parts.push(emit_effect(&effects[i], ctx)?);
        i += 1;
    }
    Some(parts)
}

fn looks_like_then_chain(fx: &[Effect]) -> bool {
    matches!(
        fx,
        [
            Effect::CreateToken { .. },
            Effect::Pump { .. }
                | Effect::ModifyPt { .. }
                | Effect::GrantKeyword { .. }
        ]
    )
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
            -1 => "draw X cards".into(),
            n if n > 0 => format!("draw {n} cards"),
            _ => return None,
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
        Effect::GrantAbility {
            text,
            to,
            until_end_of_turn,
        } => {
            let subject = emit_effect_to(to)?;
            let body = format!("{subject} gains \"{text}\"");
            if *until_end_of_turn {
                Some(format!("{body} until end of turn"))
            } else {
                Some(body)
            }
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
        Effect::ReturnToHand { filter, from } => match from.as_str() {
            "graveyard" => Some(format!("return {filter} from your graveyard to your hand")),
            "battlefield" => Some(format!("return {filter} to its owner's hand")),
            _ => None,
        },
        Effect::Tap { filter } => Some(format!("tap {filter}")),
        Effect::Untap { filter } => Some(format!("untap {filter}")),
        Effect::Fight { subject, filter } => {
            let filter = filter.trim();
            if filter.is_empty() {
                return None;
            }
            match subject.as_deref() {
                Some(s) if !s.is_empty() => Some(format!("{s} fights {filter}")),
                _ => Some(format!("fight {filter}")),
            }
        }
        Effect::EntersTapped => {
            let noun = source_noun(ctx);
            Some(format!("this {noun} enters tapped"))
        }
        Effect::Enchant { filter } => Some(format!("Enchant {filter}")),
        Effect::Connive { subject } => {
            let s = subject.as_deref().unwrap_or("it");
            Some(format!("{s} connives"))
        }
        Effect::Investigate { amount: 1 } => Some("investigate".into()),
        Effect::Investigate { amount: 2 } => Some("investigate twice".into()),
        Effect::Investigate { amount: n } if *n > 2 => Some(format!("investigate {n} times")),
        Effect::DrainOpponents { amount } => Some(format!(
            "each opponent loses {amount} life and you gain {amount} life"
        )),
        Effect::LoseLife { amount, who } => Some(format!("{who} loses {amount} life")),
        Effect::CounterSpell { text } => {
            let t = text.trim().trim_end_matches('.');
            if t.is_empty() {
                None
            } else {
                Some(t.to_string())
            }
        }
        Effect::TransformPermanent { text: None } => {
            let name = short_source_name(ctx)?;
            Some(format!("Transform {name}"))
        }
        Effect::TransformPermanent { text: Some(t) } => {
            let t = t.trim().trim_end_matches('.');
            if t.is_empty() {
                None
            } else {
                Some(t.to_string())
            }
        }
        Effect::Attach { to } => match to.as_str() {
            "target_creature_you_control" => {
                Some("attach it to target creature you control".into())
            }
            "target_creature" => Some("attach it to target creature".into()),
            _ => None,
        },
        Effect::Damage {
            amount,
            targets,
            recipients,
            dealer,
        } if targets.is_empty() && !recipients.is_empty() => {
            emit_damage_recipients(*amount, recipients, dealer.as_deref())
        }
        // Spell any-target damage is handled via `emit_spell_effects`.
        Effect::Damage { .. } => None,
        // Clause retains recoverable English — never treat as typed emit.
        Effect::Clause { .. } => None,
        _ => None,
    }
}

fn emit_damage_recipients(
    amount: i64,
    recipients: &[crate::ir::Recipient],
    dealer: Option<&str>,
) -> Option<String> {
    use crate::ir::Recipient;
    let mut parts = Vec::new();
    for r in recipients {
        let Recipient::Each { filter } = r;
        parts.push(emit_each_filter(filter)?);
    }
    let who = join_with_list(&parts);
    let d = dealer.unwrap_or("it");
    Some(format!("{d} deals {amount} damage to {who}"))
}

fn emit_each_filter(f: &crate::ir::ObjectFilter) -> Option<String> {
    if let Some(t) = &f.text {
        return Some(format!("each {t}"));
    }
    if f.players.as_deref() == Some("opponent") || f.players.as_deref() == Some("opponents") {
        return Some("each opponent".into());
    }
    // `each non-Villain creature`
    if f.types.as_slice() == ["creature"] && f.not_subtypes.len() == 1 && f.subtypes.is_empty() {
        return Some(format!("each non-{} creature", f.not_subtypes[0]));
    }
    if f.types.as_slice() == ["creature"]
        && f.subtypes.is_empty()
        && f.not_subtypes.is_empty()
        && f.controller.is_none()
    {
        return Some("each creature".into());
    }
    None
}

fn emit_spell_effects(fx: &[Effect], ctx: &EmitCtx<'_>) -> Option<String> {
    if let [Effect::Damage {
        amount,
        targets,
        recipients,
        ..
    }] = fx
    {
        if recipients.is_empty() {
            if let [Target::Target { filter }] = targets.as_slice() {
                if filter.any_target == Some(true) {
                    let name = ctx.source_name?;
                    return Some(format!("{name} deals {amount} damage to any target."));
                }
            }
        }
    }
    emit_effects_sentence(fx, ctx)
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
    // Enchanted/equipped creature gets +N/+M [, has keywords…] [, and is …]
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
            let verb = if subject.to_ascii_lowercase().starts_with("you")
                || subject.contains(" and ")
            {
                "have"
            } else {
                "has"
            };
            return Some(capitalize_first(&format!("{subject} {verb} {kw}.")));
        }
        _ => {
            return emit_effects_sentence(effects, ctx);
        }
    };
    let mut body = rest;
    let mut has_keywords = false;
    let has_type_clause = effects.iter().any(|e| {
        matches!(e, Effect::Clause { text, .. } if text.to_ascii_lowercase().starts_with("is a"))
    });
    for e in effects.iter().skip(1) {
        match e {
            Effect::GrantKeyword { keyword, to: t2 } => {
                let _ = emit_effect_to(t2)?;
                let kw = emit_keyword_slug(keyword)
                    .map(|s| lowercase_first(&s))
                    .unwrap_or_else(|| keyword.replace('_', " "));
                if has_keywords {
                    body.push_str(" and ");
                    body.push_str(&kw);
                } else if has_type_clause {
                    // Three-clause aura style: "gets +2/+2, has …, and is …"
                    body.push_str(", has ");
                    body.push_str(&kw);
                    has_keywords = true;
                } else {
                    body.push_str(" and has ");
                    body.push_str(&kw);
                    has_keywords = true;
                }
            }
            Effect::Clause { text, .. } => {
                let t = text.trim().trim_end_matches('.');
                body.push_str(", and ");
                body.push_str(&lowercase_first(t));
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
    } else if mana == "any_combination_4" {
        "Add four mana in any combination of colors".to_string()
    } else if let Some(rest) = mana.strip_prefix("any_combination_") {
        let n: i64 = rest.parse().ok()?;
        let word = match n {
            2 => "two".into(),
            3 => "three".into(),
            4 => "four".into(),
            n => n.to_string(),
        };
        format!("Add {word} mana in any combination of colors")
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

/// `Improvise` / similar payment-method keyword lines from Costs.
pub fn emit_payment_method(method: &str) -> Option<String> {
    match method {
        "improvise" => Some("Improvise".into()),
        "convoke" => Some("Convoke".into()),
        "delve" => Some("Delve".into()),
        _ => None,
    }
}

/// `This spell costs {N} less to cast if …`
pub fn emit_cost_reduction(red: &crate::ir::CostReduction) -> String {
    match &red.condition {
        Some(cond) => format!(
            "This spell costs {} less to cast if {}.",
            red.amount,
            cond.trim().trim_end_matches('.')
        ),
        None => format!("This spell costs {} less to cast.", red.amount),
    }
}

fn mid_sentence_clause(s: &str) -> String {
    let t = s.trim();
    let first = t.split_whitespace().next().unwrap_or("");
    match first.to_ascii_lowercase().as_str() {
        "you" | "this" | "it" | "he" | "she" | "they" | "enchanted" | "equipped"
        | "target" | "each" | "all" | "another" | "a" | "an" | "the" => lowercase_first(t),
        _ => t.to_string(),
    }
}

fn emit_enters_with_counters(effects: &[Effect], ctx: &EmitCtx<'_>) -> Option<String> {
    let [Effect::PutCounters {
        counter,
        on: ObjectRef::This,
        quantity: Quantity::Fixed { amount: 1 },
    }] = effects
    else {
        return None;
    };
    let subject = short_source_name(ctx)?;
    let article = if starts_with_vowel_sound(counter) {
        "an"
    } else {
        "a"
    };
    // Cap America–style: "Captain America enters with a shield counter on him."
    Some(format!(
        "{subject} enters with {article} {counter} counter on him."
    ))
}

fn short_source_name(ctx: &EmitCtx<'_>) -> Option<String> {
    let name = ctx.source_name?;
    Some(
        name.split("//")
            .next()?
            .split(',')
            .next()?
            .trim()
            .to_string(),
    )
}

fn emit_condition(cond: &crate::ir::Condition, ctx: &EmitCtx<'_>) -> Option<String> {
    use crate::ir::Condition;
    match cond {
        Condition::HasCounter { counter, on } if on == "self" => {
            let subject = short_source_name(ctx)?;
            Some(format!(
                "{subject} has a {counter} counter on him"
            ))
        }
        Condition::RawCondition { text } => {
            let t = text
                .trim()
                .trim_start_matches("As long as ")
                .trim_start_matches("as long as ")
                .trim_end_matches('.')
                .to_string();
            if t.is_empty() {
                None
            } else {
                Some(t)
            }
        }
        _ => None,
    }
}

fn emit_for_each_objects(f: &ObjectFilter) -> Option<String> {
    if let Some(t) = &f.text {
        return Some(format!("for each {t}"));
    }
    if f.subtypes.len() == 1 && f.types.as_slice() == ["creature"] {
        let ctrl = match f.controller.as_deref() {
            Some("you") | None => " you control",
            _ => return None,
        };
        return Some(format!("for each {}{ctrl}", f.subtypes[0]));
    }
    if f.subtypes.len() == 1 && f.types.is_empty() {
        let ctrl = match f.controller.as_deref() {
            Some("you") | None => " you control",
            _ => return None,
        };
        return Some(format!("for each {}{ctrl}", f.subtypes[0]));
    }
    None
}

fn emit_create_token(quantity: Option<&Quantity>, bp: &AsPermanent) -> Option<String> {
    if let Some(Quantity::ForEach {
        count: Count::Objects { filter },
    }) = quantity
    {
        let fe = emit_for_each_objects(filter)?;
        if let Some(pre) = bp.predefined.as_deref() {
            let label = match pre.to_ascii_lowercase().as_str() {
                "treasure" => "Treasure",
                "food" => "Food",
                other => return Some(format!("create a {} token {fe}", capitalize_first(other))),
            };
            return Some(format!("create a {label} token {fe}"));
        }
        return None;
    }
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
            Some(format!("put {article_counter} on {on_phrase}"))
        }
        Quantity::Fixed { amount: 2 } => {
            Some(format!("put two {counter} counters on {on_phrase}"))
        }
        Quantity::Fixed { amount: 3 } => {
            Some(format!("put three {counter} counters on {on_phrase}"))
        }
        Quantity::Fixed { amount: n } if *n > 1 => {
            Some(format!("put {n} {counter} counters on {on_phrase}"))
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
                "put {article_counter} on {on_phrase} for each {counted} counter on {counted_on_phrase}"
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
        ObjectRef::Filter {
            filter: ObjectFilter { text: Some(t), .. },
        } => Some(t.clone()),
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
    // Quoted create abilities often end with `."` — do not add a second period.
    if t.ends_with('.') || t.ends_with('"') {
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

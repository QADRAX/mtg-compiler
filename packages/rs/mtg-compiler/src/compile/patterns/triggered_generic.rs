//! Generic When/Whenever/At-the-beginning triggers (ability-word optional).

use crate::compile::ability_word::split_ability_word;
use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::Effect;
use crate::ir::{
    Ability, AbilityOrSpellFilter, EffectTo, Event, EventExpr, EventSubject, Instant, ObjectFilter,
    ObjectKind, ObjectRef, PlayerSubject, Restriction, TapReason, TriggerPred, TriggerTiming,
};

/// Parses unmatched triggered abilities into a typed frame + best-effort effects.
pub fn try_parse(_raw: &str, stripped: &str, ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let (ability_name, body_src) = split_ability_word(stripped);
    let (body, once_restriction) = strip_once_per_turn(body_src);
    let lower = body.to_ascii_lowercase();

    let (timing, after_lower, after_orig) = if lower.starts_with("whenever ") {
        (
            TriggerTiming::Whenever,
            &lower["whenever ".len()..],
            &body["whenever ".len()..],
        )
    } else if lower.starts_with("when ") {
        (
            TriggerTiming::When,
            &lower["when ".len()..],
            &body["when ".len()..],
        )
    } else if lower.starts_with("at the beginning of ") {
        (
            TriggerTiming::At,
            &lower["at the beginning of ".len()..],
            &body["at the beginning of ".len()..],
        )
    } else if lower.starts_with("at the beginning ") {
        (
            TriggerTiming::At,
            &lower["at the beginning ".len()..],
            &body["at the beginning ".len()..],
        )
    } else {
        return None;
    };

    // Keep existing special-case: combat on your turn before generic classify
    let when = if timing == TriggerTiming::At && after_lower.starts_with("combat on your turn") {
        TriggerPred::begin_combat_you()
    } else {
        classify_trigger(after_lower, after_orig, &ctx.card.name).unwrap_or(TriggerPred {
            timing,
            event: EventExpr::Unknown,
        })
    };

    let mut effects = payoff_effects(&body, &ctx.card.name);
    if effects.is_empty() {
        effects.push(Effect::Unknown);
    }
    let restrictions = match once_restriction {
        Some(r) => vec![r],
        None => vec![],
    };
    Some(PatternMatch::abilities(
        "",
        vec![Ability::TriggeredAbility {
            name: ability_name,
            when: Some(when),
            condition: None,
            restrictions,
            effects,
            modal: None,
            limits: None,
            resolution: crate::ir::ResolutionKind::UsesStack,
        }],
    ))
}

/// Classifies a when/whenever/at chunk into a typed trigger, or `None` if unknown.
fn classify_trigger(lower_after: &str, orig_after: &str, card_name: &str) -> Option<TriggerPred> {
    let stop = lower_after
        .find(',')
        .or_else(|| lower_after.find('.'))
        .unwrap_or(lower_after.len());
    let chunk = lower_after[..stop].trim();
    let orig_chunk = orig_after[..orig_after.len().min(stop)].trim();

    if let Some(when) = self_named_trigger(chunk, orig_chunk, card_name) {
        return Some(when);
    }
    if let Some(ev) = parametric_trigger(chunk, orig_chunk) {
        return Some(ev);
    }
    if let Some(ev) = named_trigger(chunk) {
        return Some(ev);
    }
    None
}

/// Type/subtype/controller-parametric board & spell triggers.
fn parametric_trigger(chunk: &str, orig_chunk: &str) -> Option<TriggerPred> {
    // a player draws / you draw a second card each turn
    if chunk == "a player draws their second card each turn" {
        return Some(TriggerPred::whenever(Event::Draws {
            who: PlayerSubject::AnyPlayer,
            ordinal: Some(2),
        }));
    }
    if chunk == "you draw your second card each turn" {
        return Some(TriggerPred::whenever(Event::Draws {
            who: PlayerSubject::You,
            ordinal: Some(2),
        }));
    }

    // you put a +1/+1 counter on …
    if let Some(rest) = chunk.strip_prefix("you put a ") {
        if let Some((counter, on)) = rest.split_once(" counter on ") {
            let filter = parse_trigger_np(on, orig_after_suffix(orig_chunk, " counter on "))?;
            return Some(TriggerPred::put_counter(counter.trim(), filter));
        }
    }

    // you cast a … spell
    if let Some(rest) = chunk.strip_prefix("you cast a ") {
        if let Some(kind) = rest.strip_suffix(" spell") {
            if kind == "noncreature" {
                return Some(cast_noncreature());
            }
            let filter = kind_word_to_filter(kind, orig_kind_word(orig_chunk, kind))?;
            return Some(TriggerPred::whenever(Event::Casts {
                who: PlayerSubject::You,
                spell: filter,
                targets: None,
            }));
        }
    }

    // … is dealt damage
    if let Some(subj) = chunk.strip_suffix(" is dealt damage") {
        let filter = parse_trigger_np(subj, orig_subject(orig_chunk, " is dealt damage"))?;
        return Some(TriggerPred::whenever(Event::IsDealtDamage {
            who: EventSubject::filter(filter),
        }));
    }

    // … deal damage to a player
    if let Some(subj) = chunk.strip_suffix(" deal damage to a player") {
        let filter = parse_trigger_np(subj, orig_subject(orig_chunk, " deal damage to a player"))?;
        return Some(TriggerPred::whenever(Event::DealsDamage {
            who: EventSubject::filter(filter),
            combat: false,
            to: Some(EventSubject::Player {
                player: PlayerSubject::AnyPlayer,
            }),
        }));
    }

    // … attack a player
    if let Some(subj) = chunk.strip_suffix(" attack a player") {
        let filter = parse_trigger_np(subj, orig_subject(orig_chunk, " attack a player"))?;
        return Some(TriggerPred::whenever(Event::Attacks {
            who: EventSubject::filter(filter),
            alone: false,
            defending: Some(EventSubject::Player {
                player: PlayerSubject::AnyPlayer,
            }),
        }));
    }

    // … attacks (board subject; not “attacks alone”)
    if let Some(subj) = chunk.strip_suffix(" attacks") {
        if !subj.ends_with(" alone") && !subj.starts_with("this ") && subj != "equipped creature" {
            let filter = parse_trigger_np(subj, orig_subject(orig_chunk, " attacks"))?;
            return Some(TriggerPred::filtered_attacks(filter, false));
        }
    }

    // … enters / dies (not self “this …”)
    for (suf, dies) in [(" enters", false), (" dies", true)] {
        if let Some(subj) = chunk.strip_suffix(suf) {
            if subj.starts_with("this ") {
                continue;
            }
            let filter = parse_trigger_np(subj, orig_subject(orig_chunk, suf))?;
            return Some(if dies {
                TriggerPred::filtered_dies(filter)
            } else {
                TriggerPred::filtered_enters(filter)
            });
        }
    }

    // you cast … that targets …
    if let Some(rest) = chunk.strip_prefix("you cast ") {
        if let Some((spell_l, target_l)) = rest.split_once(" that targets ") {
            let spell = parse_cast_spell_filter(spell_l, orig_chunk)?;
            let target =
                parse_trigger_np(target_l, orig_after_suffix(orig_chunk, " that targets "))?;
            return Some(TriggerPred::cast_spell_targeting(
                spell.unwrap_or_default(),
                target,
            ));
        }
    }

    None
}

fn cast_noncreature() -> TriggerPred {
    TriggerPred::whenever(Event::Casts {
        who: PlayerSubject::You,
        spell: ObjectFilter {
            characteristics: crate::ir::Characteristics {
                not_types: vec!["creature".into()],
                ..Default::default()
            },
            ..Default::default()
        },
        targets: None,
    })
}

fn equipped_creature_filter() -> ObjectFilter {
    ObjectFilter {
        characteristics: crate::ir::Characteristics {
            types: vec!["creature".into()],
            ..Default::default()
        },
        context: crate::ir::MatchContext {
            status: vec!["equipped".into()],
            ..Default::default()
        },
        ..Default::default()
    }
}

fn enchanted_creature_filter() -> ObjectFilter {
    ObjectFilter {
        characteristics: crate::ir::Characteristics {
            types: vec!["creature".into()],
            ..Default::default()
        },
        context: crate::ir::MatchContext {
            status: vec!["enchanted".into()],
            ..Default::default()
        },
        ..Default::default()
    }
}

fn creature_you_control() -> ObjectFilter {
    ObjectFilter {
        characteristics: crate::ir::Characteristics {
            types: vec!["creature".into()],
            ..Default::default()
        },
        context: crate::ir::MatchContext {
            controller: Some(crate::ir::ControllerRef::You),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn parse_cast_spell_filter(spell_l: &str, orig_chunk: &str) -> Option<Option<ObjectFilter>> {
    let spell_l = spell_l.trim();
    if spell_l == "a spell" || spell_l == "spell" {
        return Some(None);
    }
    let rest = spell_l
        .strip_prefix("an ")
        .or_else(|| spell_l.strip_prefix("a "))
        .unwrap_or(spell_l);
    let kind = rest.strip_suffix(" spell")?.trim();
    if kind == "noncreature" {
        return Some(Some(ObjectFilter {
            characteristics: crate::ir::Characteristics {
                not_types: vec!["creature".into()],
                ..Default::default()
            },
            ..Default::default()
        }));
    }
    if kind == "instant or sorcery" {
        return Some(Some(ObjectFilter {
            characteristics: crate::ir::Characteristics {
                types: vec!["instant".into(), "sorcery".into()],
                ..Default::default()
            },
            ..Default::default()
        }));
    }
    let orig_kind = orig_kind_word(orig_chunk, kind);
    Some(Some(kind_word_to_filter(kind, orig_kind)?))
}

fn orig_subject<'a>(orig_chunk: &'a str, suffix_lower: &str) -> &'a str {
    let l = orig_chunk.to_ascii_lowercase();
    if let Some(idx) = l.rfind(suffix_lower) {
        orig_chunk[..idx].trim()
    } else {
        orig_chunk
    }
}

fn orig_after_suffix<'a>(orig_chunk: &'a str, marker: &str) -> &'a str {
    let l = orig_chunk.to_ascii_lowercase();
    if let Some(idx) = l.find(marker) {
        orig_chunk[idx + marker.len()..].trim()
    } else {
        orig_chunk
    }
}

fn orig_kind_word(orig_chunk: &str, kind_lower: &str) -> String {
    let l = orig_chunk.to_ascii_lowercase();
    if let Some(idx) = l.find("you cast a ") {
        let after = &orig_chunk[idx + "you cast a ".len()..];
        let al = after.to_ascii_lowercase();
        if let Some(end) = al.find(" spell") {
            return after[..end].trim().to_string();
        }
    }
    kind_lower.to_string()
}

fn kind_word_to_filter(kind_lower: &str, orig_kind: String) -> Option<ObjectFilter> {
    let mut f = ObjectFilter::default();
    if is_card_type(kind_lower) {
        f.characteristics.types.push(kind_lower.to_string());
    } else {
        // Prefer printed casing for subtypes (Villain, Hero, …).
        let printed = if orig_kind.is_empty() {
            title_case_word(kind_lower)
        } else {
            orig_kind
        };
        f.characteristics.subtypes.push(printed);
    }
    Some(f)
}

pub(crate) fn parse_trigger_np(lower: &str, orig: &str) -> Option<ObjectFilter> {
    let mut s = lower.trim();
    let mut o = orig.trim();
    let mut f = ObjectFilter::default();

    if let Some(r) = s.strip_prefix("another ") {
        f.context.another = true;
        s = r;
        o = o
            .strip_prefix("another ")
            .or_else(|| o.strip_prefix("Another "))
            .unwrap_or(o)
            .trim();
    }
    if let Some(r) = s.strip_prefix("nontoken ") {
        f.context.nontoken = true;
        s = r;
        o = o
            .strip_prefix("nontoken ")
            .or_else(|| o.strip_prefix("Nontoken "))
            .unwrap_or(o)
            .trim();
    }
    if let Some(r) = s.strip_prefix("one or more ") {
        f.selection.quantity = Some(crate::ir::QuantitySpec::OneOrMore);
        s = r;
        o = o
            .strip_prefix("one or more ")
            .or_else(|| o.strip_prefix("One or more "))
            .unwrap_or(o)
            .trim();
    } else if let Some(r) = s.strip_prefix("an ") {
        s = r;
        o = o
            .strip_prefix("an ")
            .or_else(|| o.strip_prefix("An "))
            .unwrap_or(o)
            .trim();
    } else if let Some(r) = s.strip_prefix("a ") {
        s = r;
        o = o
            .strip_prefix("a ")
            .or_else(|| o.strip_prefix("A "))
            .unwrap_or(o)
            .trim();
    }

    for st in ["attacking", "equipped"] {
        let pref = format!("{st} ");
        if let Some(r) = s.strip_prefix(&pref) {
            f.context.status.push(st.to_string());
            s = r;
            let olen = pref.len();
            if o.len() >= olen {
                o = o[olen..].trim();
            }
        }
    }

    // Trailing `with flying` / `with deathtouch` (after optional you control).
    if let Some((head, withs)) = s.rsplit_once(" with ") {
        let kws: Vec<String> = withs
            .split(" and ")
            .map(|k| k.trim().replace(' ', "_"))
            .filter(|k| !k.is_empty() && !k.contains(','))
            .collect();
        if kws.is_empty() || kws.len() > 4 {
            return None;
        }
        f.characteristics.keywords = kws;
        s = head.trim();
        if let Some((oh, _)) = o.to_ascii_lowercase().rsplit_once(" with ") {
            let end = oh.len().min(o.len());
            o = o[..end].trim();
        }
    }

    if let Some(r) = s.strip_suffix(" you control") {
        f.context.controller = Some(crate::ir::ControllerRef::You);
        s = r.trim();
        o = o
            .strip_suffix(" you control")
            .or_else(|| o.strip_suffix(" You control"))
            .unwrap_or(o)
            .trim();
    }

    if s.is_empty() {
        return None;
    }

    if s.contains(',') {
        return None;
    }

    // `artifact or land` / `instant or sorcery` (OR of card types)
    if s.contains(" or ") {
        let parts: Vec<&str> = s.split(" or ").map(str::trim).collect();
        if parts.len() == 2 && parts.iter().all(|p| is_card_type(p)) {
            f.characteristics.types = parts.iter().map(|p| (*p).to_string()).collect();
            return Some(f);
        }
        return None;
    }

    if s == "nonland permanent" || s == "nonland permanents" {
        f.characteristics.types.push("permanent".into());
        f.characteristics.not_types.push("land".into());
        return Some(f);
    }

    let (canon, printed) = normalize_head(s, o)?;
    if is_card_type(&canon) {
        f.characteristics.types.push(canon);
    } else {
        f.characteristics.subtypes.push(printed);
    }
    Some(f)
}

fn normalize_head(lower: &str, orig: &str) -> Option<(String, String)> {
    let lower = lower.trim();
    let orig = orig.trim();
    // Plural → singular canon for IR; emit re-pluralizes via quantity.
    let (canon, is_type) = match lower {
        "creatures" | "creature" => ("creature".into(), true),
        "artifacts" | "artifact" => ("artifact".into(), true),
        "enchantments" | "enchantment" => ("enchantment".into(), true),
        "lands" | "land" => ("land".into(), true),
        "permanents" | "permanent" => ("permanent".into(), true),
        "vehicles" | "vehicle" => ("vehicle".into(), true),
        "heroes" | "hero" => ("Hero".into(), false),
        "villains" | "villain" => ("Villain".into(), false),
        "merfolk" => ("Merfolk".into(), false),
        other if is_card_type(other) => (other.to_string(), true),
        other => {
            let printed = if !orig.is_empty() && orig.split_whitespace().count() == 1 {
                if orig.chars().next().is_some_and(|c| c.is_uppercase()) {
                    orig.to_string()
                } else {
                    title_case_word(other)
                }
            } else {
                title_case_word(other)
            };
            (printed, false)
        }
    };
    if is_type {
        Some((canon.clone(), canon))
    } else {
        Some((canon.clone(), canon))
    }
}

fn title_case_word(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_ascii_uppercase().to_string() + c.as_str(),
        None => String::new(),
    }
}

fn is_card_type(s: &str) -> bool {
    matches!(
        s,
        "creature"
            | "artifact"
            | "enchantment"
            | "land"
            | "planeswalker"
            | "battle"
            | "permanent"
            | "vehicle"
            | "instant"
            | "sorcery"
    )
}

fn named_trigger(chunk: &str) -> Option<TriggerPred> {
    // P0 — self ETB / dies
    if matches!(
        chunk,
        "this creature enters"
            | "this artifact enters"
            | "this enchantment enters"
            | "this aura enters"
            | "this vehicle enters"
            | "this land enters"
            | "this equipment enters"
            | "this permanent enters"
    ) {
        return Some(TriggerPred::etb_this());
    }
    if chunk == "this creature dies" {
        return Some(TriggerPred::when(Event::Dies {
            who: EventSubject::source(),
        }));
    }

    // P0 — common board events
    if chunk == "a creature you control attacks alone" {
        return Some(TriggerPred::filtered_attacks(creature_you_control(), true));
    }
    if chunk == "you cast a noncreature spell" {
        return Some(cast_noncreature());
    }

    // P1 — you / phase
    if chunk == "you attack" {
        return Some(TriggerPred::whenever(Event::Attacks {
            who: EventSubject::you(),
            alone: false,
            defending: None,
        }));
    }
    if chunk == "you gain life" {
        return Some(TriggerPred::whenever(Event::GainsLife {
            who: PlayerSubject::You,
        }));
    }
    if chunk == "you draw a card" {
        return Some(TriggerPred::whenever(Event::Draws {
            who: PlayerSubject::You,
            ordinal: None,
        }));
    }
    if chunk == "your end step" {
        return Some(TriggerPred::at(Instant::your_end_step()));
    }
    if chunk == "your first main phase" {
        return Some(TriggerPred::at(Instant::your_precombat_main()));
    }

    // P1 — attached / cast targeting
    if chunk == "equipped creature attacks" {
        return Some(TriggerPred::filtered_attacks(
            equipped_creature_filter(),
            false,
        ));
    }
    if chunk == "equipped creature attacks alone" {
        return Some(TriggerPred::filtered_attacks(
            equipped_creature_filter(),
            true,
        ));
    }
    if chunk == "equipped creature becomes tapped" {
        return Some(TriggerPred::whenever(Event::BecomesTapped {
            who: EventSubject::filter(equipped_creature_filter()),
            reason: None,
        }));
    }
    if chunk == "enchanted creature attacks or blocks" {
        let f = enchanted_creature_filter();
        return Some(TriggerPred {
            timing: TriggerTiming::Whenever,
            event: EventExpr::Or {
                events: vec![
                    EventExpr::atom(Event::Attacks {
                        who: EventSubject::filter(f.clone()),
                        alone: false,
                        defending: None,
                    }),
                    EventExpr::atom(Event::Blocks {
                        who: EventSubject::filter(f),
                    }),
                ],
            },
        });
    }

    // Stable non-parametric leftovers
    if chunk == "you discard a card" {
        return Some(TriggerPred::whenever(Event::Discards {
            who: PlayerSubject::You,
        }));
    }
    if chunk == "a creature you control becomes tapped during your turn" {
        return Some(TriggerPred::whenever(Event::BecomesTapped {
            who: EventSubject::filter(creature_you_control()),
            reason: None,
        }));
    }
    if chunk == "one or more creatures you control become tapped" {
        let mut f = creature_you_control();
        f.selection.quantity = Some(crate::ir::QuantitySpec::OneOrMore);
        return Some(TriggerPred::whenever(Event::BecomesTapped {
            who: EventSubject::filter(f),
            reason: None,
        }));
    }
    if chunk == "a player or permanent becomes the target of an ability you control" {
        return Some(TriggerPred::whenever(Event::BecomesTarget {
            who: EventSubject::filter(ObjectFilter {
                kind: ObjectKind::AnyTarget,
                ..Default::default()
            }),
            of: Some(AbilityOrSpellFilter::AbilityYouControl),
        }));
    }
    if chunk == "another nonland permanent you control is returned to its owner's hand" {
        return Some(TriggerPred::whenever(Event::ReturnsToHand {
            who: EventSubject::filter(ObjectFilter {
                characteristics: crate::ir::Characteristics {
                    types: vec!["permanent".into()],
                    not_types: vec!["land".into()],
                    ..Default::default()
                },
                context: crate::ir::MatchContext {
                    controller: Some(crate::ir::ControllerRef::You),
                    another: true,
                    ..Default::default()
                },
                ..Default::default()
            }),
        }));
    }

    None
}

/// `{CardName} enters/attacks/dies…` → Source event subject.
fn self_named_trigger(chunk_lower: &str, chunk_orig: &str, card_name: &str) -> Option<TriggerPred> {
    let prefix = "a player casts a spell that targets ";
    if let Some(subj_l) = chunk_lower.strip_prefix(prefix) {
        let subj_l = subj_l.trim();
        if name_matches_subject(subj_l, card_name) {
            let _orig = chunk_orig.get(prefix.len()..).unwrap_or(subj_l).trim();
            return Some(TriggerPred::whenever(Event::Casts {
                who: PlayerSubject::AnyPlayer,
                spell: ObjectFilter::default(),
                targets: Some(ObjectFilter {
                    kind: ObjectKind::Source,
                    ..Default::default()
                }),
            }));
        }
    }
    let suffixes: &[(&str, &str)] = &[
        (
            " becomes tapped to pay a teamwork cost",
            "tapped_teamwork_named",
        ),
        (" enters or attacks", "etb_or_attacks_named"),
        (" attacks alone", "attacks_alone_named"),
        (
            " deals combat damage to a player",
            "combat_damage_to_player_named",
        ),
        (" is dealt damage", "dealt_damage_named"),
        (" enters", "etb_named"),
        (" enter", "etb_named"),
        (" attacks", "attacks_named"),
        (" dies", "dies_named"),
    ];
    for (suf, ev) in suffixes {
        if let Some(subj_l) = chunk_lower.strip_suffix(suf) {
            let subj_l = subj_l.trim();
            if name_matches_subject(subj_l, card_name) {
                let suf_chars = suf.chars().count();
                let orig_chars: Vec<char> = chunk_orig.chars().collect();
                if orig_chars.len() >= suf_chars {
                    return Some(named_source_event(ev));
                }
            }
        }
    }
    None
}

fn named_source_event(ev: &str) -> TriggerPred {
    let who = EventSubject::source();
    match ev {
        "etb_named" => TriggerPred::when(Event::Enters { who }),
        "dies_named" => TriggerPred::when(Event::Dies { who }),
        "attacks_named" => TriggerPred::whenever(Event::Attacks {
            who,
            alone: false,
            defending: None,
        }),
        "attacks_alone_named" => TriggerPred::whenever(Event::Attacks {
            who,
            alone: true,
            defending: None,
        }),
        "combat_damage_to_player_named" => TriggerPred::whenever(Event::DealsDamage {
            who,
            combat: true,
            to: Some(EventSubject::Player {
                player: PlayerSubject::AnyPlayer,
            }),
        }),
        "dealt_damage_named" => TriggerPred::whenever(Event::IsDealtDamage { who }),
        "etb_or_attacks_named" => TriggerPred {
            timing: TriggerTiming::Whenever,
            event: EventExpr::Or {
                events: vec![
                    EventExpr::atom(Event::Enters {
                        who: EventSubject::source(),
                    }),
                    EventExpr::atom(Event::Attacks {
                        who: EventSubject::source(),
                        alone: false,
                        defending: None,
                    }),
                ],
            },
        },
        "tapped_teamwork_named" => TriggerPred::whenever(Event::BecomesTapped {
            who,
            reason: Some(TapReason::TeamworkCost),
        }),
        _ => TriggerPred::whenever(Event::Unknown),
    }
}

fn name_matches_subject(subject_lower: &str, card_name: &str) -> bool {
    let card = card_name.to_ascii_lowercase();
    if subject_lower.is_empty() {
        return false;
    }
    if subject_lower == card {
        return true;
    }
    // "Bullseye" ↔ "Bullseye, Death Dealer"; "Thor" ↔ "Thor, God of Thunder"
    if card.starts_with(subject_lower) {
        let rest = &card[subject_lower.len()..];
        return rest.is_empty()
            || rest.starts_with(',')
            || rest.starts_with(' ')
            || rest.starts_with("//");
    }
    // DFC front: "Bruce Banner // The Incredible Hulk" — match either face short name
    if let Some((a, b)) = card.split_once(" // ") {
        return name_matches_subject(subject_lower, a) || name_matches_subject(subject_lower, b);
    }
    false
}

fn strip_once_per_turn(s: &str) -> (String, Option<Restriction>) {
    let lower = s.to_ascii_lowercase();
    for (phrase, r) in [
        (
            "this ability triggers only once each turn",
            Restriction::OncePerTurn,
        ),
        (
            "do this only once each turn",
            Restriction::DoThisOnlyOncePerTurn,
        ),
    ] {
        if let Some(idx) = lower.rfind(phrase) {
            let head = s[..idx].trim().trim_end_matches('.').trim().to_string();
            return (head, Some(r));
        }
    }
    (s.to_string(), None)
}

fn payoff_effects(body: &str, card_name: &str) -> Vec<Effect> {
    let payoff = if let Some(idx) = body.find(',') {
        body[idx + 1..].trim().trim_end_matches('.')
    } else {
        body.trim().trim_end_matches('.')
    };
    let mut effects = crate::compile::parse_effect_text_with_deixis(
        payoff,
        crate::ir::DiscourseRole::EventSubject,
    );
    fix_source_name_payoff_refs(&mut effects, payoff, card_name);
    effects
}

pub(crate) fn fix_source_name_payoff_refs(
    effects: &mut [Effect],
    payoff: &str,
    card_name: &str,
) {
    if let Some(subject) = x_characteristic_subject(payoff) {
        if name_matches_subject(&subject.to_ascii_lowercase(), card_name) {
            apply_source_x_refs(effects);
        }
    }
    if let Some(recipient) = put_counter_recipient(payoff) {
        let r = recipient.to_ascii_lowercase();
        if matches!(r.as_str(), "her" | "him" | "it") || name_matches_subject(&r, card_name) {
            apply_source_refs(effects);
            return;
        }
    }
    if let Some(dealer) = damage_dealer_subject(payoff) {
        if name_matches_subject(&dealer.to_ascii_lowercase(), card_name) {
            apply_source_refs(effects);
            return;
        }
    }
    if fix_connive_source_name_refs(effects, payoff, card_name) {
        return;
    }
    let Some(subject) = pump_or_grant_subject(payoff) else {
        return;
    };
    if name_matches_subject(&subject.to_ascii_lowercase(), card_name) {
        apply_source_refs(effects);
    }
}

/// Remap `CardName connives` → [`ObjectRef::Source`] (periods in names like M.O.D.O.K. OK).
pub(crate) fn fix_connive_source_name_refs(
    effects: &mut [Effect],
    payoff: &str,
    card_name: &str,
) -> bool {
    let Some(subject) = connive_subject(payoff) else {
        return false;
    };
    if !name_matches_subject(&subject.to_ascii_lowercase(), card_name) {
        return false;
    }
    apply_source_refs(effects);
    true
}

fn apply_source_x_refs(effects: &mut [Effect]) {
    for effect in effects {
        let Effect::Pump {
            x: Some(crate::ir::XDef::Characteristic { of, .. }),
            ..
        } = effect
        else {
            continue;
        };
        if is_empty_object_ref(of) {
            *of = ObjectRef::Source;
        }
    }
}

fn x_characteristic_subject(payoff: &str) -> Option<String> {
    let lower = payoff.to_ascii_lowercase();
    let idx = lower.find("where x is ")? + "where x is ".len();
    let tail = payoff.get(idx..)?.trim().trim_end_matches('.');
    let tail_lower = tail.to_ascii_lowercase();
    let suffix = [" power", " toughness", " mana value"]
        .into_iter()
        .find(|suffix| tail_lower.ends_with(suffix))?;
    Some(
        tail[..tail.len() - suffix.len()]
            .trim()
            .trim_end_matches("'s")
            .trim_end_matches("’s")
            .trim()
            .to_string(),
    )
}

pub(crate) fn apply_source_refs(effects: &mut [Effect]) {
    for effect in effects.iter_mut() {
        match effect {
            Effect::Damage {
                dealer: Some(dealer),
                ..
            } if is_source_remap_ref(dealer) => {
                *dealer = ObjectRef::Source;
            }
            Effect::PutCounters { on, .. } if is_source_remap_ref(on) => {
                *on = ObjectRef::Source;
            }
            Effect::Pump { on, .. } if is_source_remap_ref(on) => {
                *on = ObjectRef::Source;
            }
            Effect::GrantKeyword { to, .. } if is_source_remap_to(to) => {
                *to = EffectTo::Ref {
                    what: ObjectRef::Source,
                };
            }
            Effect::KeywordAction {
                subject: Some(subj),
                ..
            } if is_source_remap_ref(subj) => {
                *subj = ObjectRef::Source;
            }
            Effect::Conditional {
                effects: nested, ..
            }
            | Effect::DelayedTrigger {
                effects: nested, ..
            }
            | Effect::IfCast {
                effects: nested, ..
            } => apply_source_refs(nested),
            _ => {}
        }
    }
}

pub(crate) fn apply_empty_damage_dealer_source_refs(effects: &mut [Effect]) {
    for effect in effects.iter_mut() {
        match effect {
            Effect::Damage {
                dealer: Some(dealer),
                ..
            } if is_empty_object_ref(dealer) => {
                *dealer = ObjectRef::Source;
            }
            Effect::Conditional {
                effects: nested, ..
            }
            | Effect::DelayedTrigger {
                effects: nested, ..
            }
            | Effect::IfCast {
                effects: nested, ..
            } => apply_empty_damage_dealer_source_refs(nested),
            _ => {}
        }
    }
}

fn connive_subject(payoff: &str) -> Option<String> {
    // Do not split on '.' — legendary names like `M.O.D.O.K.` contain periods.
    let first = payoff.trim().trim_end_matches('.').trim();
    let lower = first.to_ascii_lowercase();
    let subj = lower.strip_suffix(" connives")?;
    let subj = subj.trim();
    if subj.is_empty() || subj == "it" {
        return None;
    }
    let orig = first
        .strip_suffix(" connives")
        .or_else(|| first.strip_suffix(" Connives"))?
        .trim();
    Some(orig.to_string())
}

fn damage_dealer_subject(payoff: &str) -> Option<String> {
    let lower = payoff.to_ascii_lowercase();
    let idx = lower.find(" deals ")?;
    let prefix = payoff.get(..idx)?.trim();
    Some(prefix.rsplit([',', '.']).next()?.trim().to_string())
}

fn put_counter_recipient(payoff: &str) -> Option<String> {
    let first = payoff.split('.').next()?.trim();
    let lower = first.to_ascii_lowercase();
    if !lower.starts_with("put ") || !lower.contains(" counter on ") {
        return None;
    }
    let idx = lower.rfind(" on ")?;
    let mut recipient = first.get(idx + " on ".len()..)?.trim().to_string();
    let recipient_lower = recipient.to_ascii_lowercase();
    if let Some(and_at) = recipient_lower.find(" and ") {
        recipient.truncate(and_at);
        recipient = recipient.trim().to_string();
    }
    Some(recipient)
}

fn is_empty_object_ref(on: &ObjectRef) -> bool {
    matches!(on, ObjectRef::Filter { filter } if filter.is_empty_match())
}

fn is_source_remap_ref(on: &ObjectRef) -> bool {
    is_empty_object_ref(on)
        || matches!(
            on,
            ObjectRef::SameAs {
                role: crate::ir::DiscourseRole::CreatedByEffect,
                ..
            }
        )
}

fn is_empty_effect_to_filter(to: &EffectTo) -> bool {
    matches!(to, EffectTo::Filter { filter } if filter.is_empty_match())
}

fn is_source_remap_to(to: &EffectTo) -> bool {
    is_empty_effect_to_filter(to)
        || matches!(
            to,
            EffectTo::Ref {
                what: ObjectRef::SameAs {
                    role: crate::ir::DiscourseRole::CreatedByEffect,
                    ..
                },
            }
        )
}

fn pump_or_grant_subject(payoff: &str) -> Option<String> {
    let first = payoff.split('.').next()?.trim();
    let lower = first.to_ascii_lowercase();
    let idx = lower
        .find(" gets +")
        .or_else(|| lower.find(" gets -"))
        .or_else(|| lower.find(" get +"))
        .or_else(|| lower.find(" get -"))
        .or_else(|| lower.find(" and gains "))
        .or_else(|| lower.find(" and gain "))
        .or_else(|| lower.find(" gains "))
        .or_else(|| lower.find(" gain "))?;
    Some(first[..idx].trim().to_string())
}

#[cfg(test)]
#[path = "../../../tests_unit/compile/patterns/triggered_generic.rs"]
mod tests;

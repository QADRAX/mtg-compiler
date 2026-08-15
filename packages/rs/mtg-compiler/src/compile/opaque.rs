//! Post-pass: mark tagged-but-untyped effect payloads.

use crate::ir::{Ability, Diagnostic, Effect, PlayLine, Target, TargetFilter};

/// Walks a play line and emits `parse.opaque_effect` for untyped payloads.
pub fn collect_opaque(play_line: &PlayLine, oracle_key: &str) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let root = match play_line {
        PlayLine::Cast {
            as_permanent: Some(_),
            ..
        }
        | PlayLine::PlayLand { .. } => "playLines[0].asPermanent.abilities",
        PlayLine::Cast {
            as_spell: Some(_), ..
        } => "playLines[0].asSpell.abilities",
        PlayLine::Cast { .. } => "playLines[0]",
    };
    for (i, ab) in play_line.ability_slice().iter().enumerate() {
        walk_ability(ab, oracle_key, &format!("{root}[{i}]"), &mut out);
    }
    out
}

fn walk_ability(ab: &Ability, oracle_key: &str, path: &str, out: &mut Vec<Diagnostic>) {
    let (effects, modal, paragraph, once_ok) = match ab {
        Ability::SpellAbility {
            effects,
            modal,
            oracle_paragraph,
            ..
        } => (
            effects.as_deref().unwrap_or(&[]),
            modal.as_ref(),
            oracle_paragraph.as_deref(),
            true,
        ),
        Ability::ActivatedAbility {
            effects,
            oracle_paragraph,
            ..
        } => (
            effects.as_deref().unwrap_or(&[]),
            None,
            oracle_paragraph.as_deref(),
            true,
        ),
        Ability::TriggeredAbility {
            effects,
            modal,
            restrictions,
            oracle_paragraph,
            ..
        } => {
            let once_ok = restrictions
                .iter()
                .any(|r| matches!(r, crate::ir::Restriction::OncePerTurn))
                || !paragraph_has_once_per_turn(oracle_paragraph.as_deref());
            (
                effects.as_slice(),
                modal.as_ref(),
                oracle_paragraph.as_deref(),
                once_ok,
            )
        }
        Ability::StaticAbility {
            effects,
            oracle_paragraph,
            ..
        }
        | Ability::ReplacementEffect {
            effects,
            oracle_paragraph,
            ..
        }
        | Ability::SagaChapter {
            effects,
            oracle_paragraph,
            ..
        } => (effects.as_slice(), None, oracle_paragraph.as_deref(), true),
        Ability::KeywordAbility { .. }
        | Ability::KeywordAbilities { .. }
        | Ability::KeywordLine { .. }
        | Ability::RawClause { .. } => return,
    };
    if !once_ok {
        out.push(Diagnostic::opaque_effect(
            oracle_key,
            path,
            "This ability triggers only once each turn",
        ));
    }
    for (ei, e) in effects.iter().enumerate() {
        check_effect(e, oracle_key, &format!("{path}.effects[{ei}]"), out);
    }
    if let Some(modal) = modal {
        for (mi, mode) in modal.modes.iter().enumerate() {
            for (ei, e) in mode.effects.iter().enumerate() {
                check_effect(
                    e,
                    oracle_key,
                    &format!("{path}.modal.modes[{mi}].effects[{ei}]"),
                    out,
                );
            }
        }
    }
    let _ = paragraph;
}

fn paragraph_has_once_per_turn(p: Option<&str>) -> bool {
    p.map(|s| s.to_ascii_lowercase().contains("triggers only once each turn"))
        .unwrap_or(false)
}

fn check_effect(e: &Effect, oracle_key: &str, path: &str, out: &mut Vec<Diagnostic>) {
    match e {
        Effect::CreateToken {
            token_blueprint: Some(bp),
            text,
            ..
        } => {
            if bp.abilities.iter().any(|a| match a {
                Ability::KeywordAbility { keyword } => {
                    !super::keywords_702::is_keyword(keyword)
                }
                _ => false,
            }) {
                out.push(Diagnostic::opaque_effect(
                    oracle_key,
                    path,
                    text.as_deref().unwrap_or("create_token"),
                ));
            }
            for (ai, a) in bp.abilities.iter().enumerate() {
                walk_ability(
                    a,
                    oracle_key,
                    &format!("{path}.tokenBlueprint.abilities[{ai}]"),
                    out,
                );
            }
        }
        Effect::CreateToken {
            token_blueprint: None,
            text,
            ..
        } => out.push(Diagnostic::opaque_effect(
            oracle_key,
            path,
            text.as_deref().unwrap_or("create_token"),
        )),
        Effect::Damage {
            targets,
            recipients,
            ..
        } => {
            if recipients.is_empty() && !is_any_target(targets) {
                let snip = targets
                    .first()
                    .and_then(|t| match t {
                        Target::Target { filter } => filter.text.as_deref(),
                    })
                    .unwrap_or("damage");
                out.push(Diagnostic::opaque_effect(oracle_key, path, snip));
            }
        }
        Effect::IfYouDo { effects, .. } => {
            for (ei, child) in effects.iter().enumerate() {
                check_effect(child, oracle_key, &format!("{path}.effects[{ei}]"), out);
            }
        }
        Effect::IfCast {
            effects,
            text,
            ..
        } => {
            if let Some(snip) = text.as_deref().filter(|t| !t.is_empty()) {
                out.push(Diagnostic::keep_text_effect(oracle_key, path, snip));
            }
            for (ei, child) in effects.iter().enumerate() {
                check_effect(child, oracle_key, &format!("{path}.effects[{ei}]"), out);
            }
        }
        Effect::GrantKeyword { keyword, .. } => {
            if !crate::lexicon::is_keyword(keyword) {
                out.push(Diagnostic::unknown_keyword(oracle_key, path, keyword));
            }
        }
        other => {
            if let Some(snip) = is_bucket_a_keep_text(other) {
                out.push(Diagnostic::keep_text_effect(oracle_key, path, snip));
            }
        }
    }
}

/// Bucket A keep-text: verb tagged but payload is opaque English.
fn is_bucket_a_keep_text(e: &Effect) -> Option<&str> {
    match e {
        Effect::Continuous { text: Some(t), .. }
        | Effect::GrantAbility { text: Some(t), .. }
        | Effect::MayCastFromAmong { text: Some(t), .. }
            if !t.is_empty() =>
        {
            Some(t.as_str())
        }
        Effect::Becomes { text: Some(t), .. }
        | Effect::BecomesCopy { text: Some(t), .. }
        | Effect::Copy { text: Some(t), .. }
        | Effect::Pump { text: Some(t), .. }
        | Effect::Look { text: Some(t), .. }
        | Effect::Reveal { text: Some(t), .. }
        | Effect::Search { text: Some(t), .. }
        | Effect::CounterSpell { text: Some(t), .. }
            if !t.is_empty() =>
        {
            Some(t.as_str())
        }
        _ => None,
    }
}

fn is_any_target(targets: &[Target]) -> bool {
    matches!(
        targets,
        [Target::Target {
            filter: TargetFilter {
                any_target: Some(true),
                ..
            }
        }]
    )
}

#[cfg(test)]
#[path = "../../tests_unit/compile/opaque.rs"]
mod tests;


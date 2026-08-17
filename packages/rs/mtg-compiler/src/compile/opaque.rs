//! Post-pass: mark Unknown / opaque effect payloads.

use crate::ir::{Ability, Diagnostic, Effect, PlayLine, Target, TargetFilter};

/// Walks a play line and emits diagnostics for untyped payloads.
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
    match ab {
        // Compile already emitted a path-indexed diagnostic with the oracle snippet.
        Ability::Unknown => {}
        Ability::KeywordAbility { .. } | Ability::KeywordAbilities { .. } => {}
        Ability::SpellAbility { effects, modal, .. } => {
            for (ei, e) in effects.as_deref().unwrap_or(&[]).iter().enumerate() {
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
        }
        Ability::ActivatedAbility { effects, .. } => {
            for (ei, e) in effects.as_deref().unwrap_or(&[]).iter().enumerate() {
                check_effect(e, oracle_key, &format!("{path}.effects[{ei}]"), out);
            }
        }
        Ability::TriggeredAbility {
            when,
            effects,
            modal,
            ..
        } => {
            if let Some(pred) = when {
                if pred.has_unknown() {
                    out.push(Diagnostic::unknown_ability(
                        oracle_key,
                        &format!("{path}.when"),
                        "trigger event incomplete",
                    ));
                }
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
        }
        Ability::StaticAbility { effects, .. }
        | Ability::ReplacementEffect { effects, .. }
        | Ability::SagaChapter { effects, .. } => {
            for (ei, e) in effects.iter().enumerate() {
                check_effect(e, oracle_key, &format!("{path}.effects[{ei}]"), out);
            }
        }
    }
}

fn check_effect(e: &Effect, oracle_key: &str, path: &str, out: &mut Vec<Diagnostic>) {
    match e {
        // Nested under a typed ability — one effect-path diagnostic (not ability Unknown).
        Effect::Unknown => {
            out.push(Diagnostic::unknown_effect(
                oracle_key,
                path,
                "untyped effect",
            ));
        }
        Effect::ChooseOne { arms } => {
            for (ai, arm) in arms.iter().enumerate() {
                for (ei, child) in arm.iter().enumerate() {
                    check_effect(child, oracle_key, &format!("{path}.arms[{ai}][{ei}]"), out);
                }
            }
        }
        Effect::CreateToken {
            token_blueprint: Some(bp),
            ..
        } => {
            if bp.abilities.iter().any(|a| match a {
                Ability::KeywordAbility { keyword } => !super::keywords_702::is_keyword(keyword),
                _ => false,
            }) {
                out.push(Diagnostic::opaque_effect(oracle_key, path, "create_token"));
            }
            for (ai, ab) in bp.abilities.iter().enumerate() {
                walk_ability(
                    ab,
                    oracle_key,
                    &format!("{path}.tokenBlueprint.abilities[{ai}]"),
                    out,
                );
            }
        }
        Effect::CreateToken {
            token_blueprint: None,
            ..
        } => out.push(Diagnostic::opaque_effect(oracle_key, path, "create_token")),
        Effect::Damage {
            targets,
            recipients,
            ..
        } => {
            if recipients.is_empty() && !is_typed_damage(targets) {
                out.push(Diagnostic::opaque_effect(oracle_key, path, "damage"));
            }
        }
        Effect::Conditional { effects, .. }
        | Effect::DelayedTrigger { effects, .. }
        | Effect::IfCast { effects, .. } => {
            for (ei, child) in effects.iter().enumerate() {
                check_effect(child, oracle_key, &format!("{path}.effects[{ei}]"), out);
            }
        }
        Effect::GrantAbility { abilities, .. } => {
            for (ai, a) in abilities.iter().enumerate() {
                walk_ability(a, oracle_key, &format!("{path}.abilities[{ai}]"), out);
            }
        }
        Effect::GrantKeyword { keyword, .. } => {
            if !crate::lexicon::is_keyword(keyword) {
                out.push(Diagnostic::unknown_keyword(oracle_key, path, keyword));
            }
        }
        _ => {}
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

fn is_typed_damage(targets: &[Target]) -> bool {
    if is_any_target(targets) {
        return true;
    }
    matches!(
        targets,
        [Target::Target {
            filter: TargetFilter { np, .. },
        }] if !np.is_empty_match()
    )
}

#[cfg(test)]
#[path = "../../tests_unit/compile/opaque.rs"]
mod tests;

//! Emit [`CostCombo`] / [`CostAtom`] for activation prefixes.

use crate::ir::{ActionCombo, CostAtom, CostCombo, ObjectKind};
use crate::np;

use super::util::source_noun;
use super::EmitCtx;

/// `{2}, {T}, Discard a card: ` — empty string if the combo cannot emit.
pub(crate) fn activation_prefix(costs: &CostCombo, ctx: &EmitCtx<'_>) -> String {
    match emit_cost_combo(costs, ctx) {
        Some(s) if !s.is_empty() => format!("{s}: "),
        _ => String::new(),
    }
}

pub(crate) fn emit_cost_combo(c: &CostCombo, ctx: &EmitCtx<'_>) -> Option<String> {
    match c {
        CostCombo::Atom { atom } => emit_cost_atom(atom, ctx),
        CostCombo::All { parts } => {
            let mut out = Vec::new();
            for p in parts {
                out.push(emit_cost_combo(p, ctx)?);
            }
            Some(out.join(", "))
        }
        CostCombo::Or { parts } => {
            let mut out = Vec::new();
            for p in parts {
                out.push(emit_cost_combo(p, ctx)?);
            }
            Some(join_or(&out))
        }
    }
}

/// Action wording used after `you may` (lowercase verbs, explicit mana payment).
/// `As an additional cost to cast this spell, discard a card or pay {2}.`
pub(crate) fn emit_additional_combo(combo: &CostCombo, ctx: &EmitCtx<'_>) -> Option<String> {
    let inner = emit_action_combo(&ActionCombo(combo.clone()), ctx)?;
    Some(format!(
        "As an additional cost to cast this spell, {inner}."
    ))
}

pub(crate) fn emit_action_combo(action: &ActionCombo, ctx: &EmitCtx<'_>) -> Option<String> {
    fn emit(combo: &CostCombo, ctx: &EmitCtx<'_>) -> Option<String> {
        match combo {
            CostCombo::Atom {
                atom: CostAtom::Mana { cost },
            } => Some(format!("pay {cost}")),
            CostCombo::Atom { atom } => {
                emit_cost_atom(atom, ctx).map(|text| lowercase_first(&text))
            }
            CostCombo::All { parts } => {
                let emitted: Option<Vec<_>> = parts.iter().map(|part| emit(part, ctx)).collect();
                Some(emitted?.join(", "))
            }
            CostCombo::Or { parts } => {
                let emitted: Option<Vec<_>> = parts.iter().map(|part| emit(part, ctx)).collect();
                Some(join_or(&emitted?))
            }
        }
    }

    emit(&action.0, ctx)
}

fn join_or(parts: &[String]) -> String {
    match parts {
        [] => String::new(),
        [one] => one.clone(),
        [a, b] => format!("{a} or {}", lowercase_first(b)),
        _ => {
            let (last, rest) = parts.split_last().unwrap();
            let mut mid: Vec<String> = rest.iter().skip(1).map(|s| lowercase_first(s)).collect();
            mid.push(lowercase_first(last));
            format!("{} or {}", rest[0], mid.join(", "))
        }
    }
}

fn lowercase_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => format!("{}{}", c.to_ascii_lowercase(), chars.as_str()),
        None => String::new(),
    }
}

pub(crate) fn emit_cost_atom(atom: &CostAtom, ctx: &EmitCtx<'_>) -> Option<String> {
    match atom {
        CostAtom::Mana { cost } => Some(cost.clone()),
        CostAtom::Tap => Some("{T}".into()),
        CostAtom::PayLife { amount } => Some(format!("Pay {amount} life")),
        CostAtom::Discard { filter } => Some(format!("Discard {}", cost_np(filter)?)),
        CostAtom::Sacrifice { filter } => {
            if filter.kind == ObjectKind::Source {
                return Some(format!("Sacrifice this {}", source_noun(ctx)));
            }
            Some(format!("Sacrifice {}", cost_np(filter)?))
        }
        CostAtom::Exile { filter } => Some(format!("Exile {}", cost_np(filter)?)),
        CostAtom::Unknown => None,
    }
}

/// Cost-line NPs: bare `card` / typed permanents with articles.
fn cost_np(filter: &crate::ir::ObjectFilter) -> Option<String> {
    if matches!(filter.kind, ObjectKind::Card) {
        let nonland = filter
            .characteristics
            .not_types
            .iter()
            .any(|t| t == "land");
        return Some(if nonland {
            "a nonland card".into()
        } else {
            "a card".into()
        });
    }
    if let Some(np) = np::emit(filter, np::VerbNumber::Singular) {
        // NP emit often returns "artifact" without article for cost lines.
        if np.starts_with("a ") || np.starts_with("an ") || np.starts_with("the ") {
            return Some(np);
        }
        let article = indefinite_article(&np);
        return Some(format!("{article} {np}"));
    }
    None
}

fn indefinite_article(head: &str) -> &'static str {
    match head.chars().next().map(|c| c.to_ascii_lowercase()) {
        Some('a' | 'e' | 'i' | 'o' | 'u') => "an",
        _ => "a",
    }
}

/// Equip line: mana-only combo → `Equip {N}` (no trailing period).
pub(crate) fn emit_equip(costs: &CostCombo) -> Option<String> {
    match costs {
        CostCombo::Atom {
            atom: CostAtom::Mana { cost },
        } => Some(format!("Equip {cost}")),
        _ => None,
    }
}

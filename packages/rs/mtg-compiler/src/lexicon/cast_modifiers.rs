//! Cast modifiers catalog (CR 118 / 702 payment methods / cast origin).
//!
//! Supersedes the payment-methods-only silo: families classify how a spell is
//! paid for or where it is cast from.

use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

/// CR family of a catalog id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastModifierFamily {
    PaymentMethod,
    AdditionalCost,
    AlternativeCost,
    CastOrigin,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)]
struct Entry {
    display: String,
    #[serde(default)]
    cr: Option<String>,
    #[serde(default)]
    optional: Option<bool>,
    #[serde(default)]
    valued: Option<String>,
    #[serde(default)]
    emit_paid: Option<String>,
    #[serde(default)]
    from: Option<String>,
    #[serde(default)]
    emit_cast_from: Option<String>,
}

#[derive(Deserialize)]
struct Families {
    payment_method: HashMap<String, Entry>,
    additional_cost: HashMap<String, Entry>,
    alternative_cost: HashMap<String, Entry>,
    cast_origin: HashMap<String, Entry>,
}

#[derive(Deserialize)]
struct Catalog {
    #[allow(dead_code)]
    version: String,
    families: Families,
}

fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../catalogs/cast-modifiers.json"
        )))
        .expect("cast-modifiers.json")
    })
}

fn norm(slug: &str) -> String {
    slug.to_ascii_lowercase().replace(' ', "_").replace('-', "_")
}

fn lookup(id: &str) -> Option<(CastModifierFamily, &'static Entry)> {
    let key = norm(id);
    let f = &catalog().families;
    if let Some(e) = f.payment_method.get(&key) {
        return Some((CastModifierFamily::PaymentMethod, e));
    }
    if let Some(e) = f.additional_cost.get(&key) {
        return Some((CastModifierFamily::AdditionalCost, e));
    }
    if let Some(e) = f.alternative_cost.get(&key) {
        return Some((CastModifierFamily::AlternativeCost, e));
    }
    if let Some(e) = f.cast_origin.get(&key) {
        return Some((CastModifierFamily::CastOrigin, e));
    }
    None
}

/// Family of a catalog id, if known.
pub fn family_of(id: &str) -> Option<CastModifierFamily> {
    lookup(id).map(|(f, _)| f)
}

/// True if `id` is a payment method (convoke / delve / improvise, …).
pub fn is_payment_method(id: &str) -> bool {
    matches!(family_of(id), Some(CastModifierFamily::PaymentMethod))
}

/// True if `id` is an additional cost (teamwork / kicker / …).
pub fn is_additional_cost(id: &str) -> bool {
    matches!(family_of(id), Some(CastModifierFamily::AdditionalCost))
}

/// Oracle display form (`Teamwork`), or `None` if unknown.
pub fn display(id: &str) -> Option<&'static str> {
    lookup(id).map(|(_, e)| e.display.as_str())
}

/// English fragment after “cast …” for additional-paid conditions.
pub fn emit_paid(id: &str) -> Option<&'static str> {
    lookup(id).and_then(|(_, e)| e.emit_paid.as_deref())
}

/// English fragment for cast-from conditions (`from your graveyard`).
pub fn emit_cast_from(zone_id: &str) -> Option<&'static str> {
    lookup(zone_id).and_then(|(_, e)| e.emit_cast_from.as_deref())
}

/// Valued additional-cost kind (`power` / `mana`), when present.
pub fn additional_valued(id: &str) -> Option<&'static str> {
    lookup(id).and_then(|(_, e)| e.valued.as_deref())
}

/// All payment-method slugs.
pub fn payment_method_slugs() -> impl Iterator<Item = &'static str> {
    catalog().families.payment_method.keys().map(|k| k.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn teamwork_is_additional_not_payment() {
        assert_eq!(
            family_of("teamwork"),
            Some(CastModifierFamily::AdditionalCost)
        );
        assert!(!is_payment_method("teamwork"));
        assert!(is_additional_cost("teamwork"));
        assert!(is_payment_method("convoke"));
    }

    #[test]
    fn emit_paid_templates() {
        assert_eq!(emit_paid("teamwork"), Some("using teamwork"));
        assert_eq!(emit_paid("kicker"), Some("kicked"));
    }
}

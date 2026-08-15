//! Payment methods — thin facade over [`super::cast_modifiers`].
//!
//! Prefer `cast_modifiers` for new code. `catalogs/payment-methods.json` is
//! deprecated (entries live under `cast-modifiers.json` → `payment_method`).

use super::cast_modifiers;

/// True if `slug` is a payment method (improvise / convoke / delve, …).
pub fn is_payment_method(slug: &str) -> bool {
    cast_modifiers::is_payment_method(slug)
}

/// Oracle display form (`Improvise`), or `None` if unknown.
pub fn display_payment_method(slug: &str) -> Option<&'static str> {
    cast_modifiers::display(slug).filter(|_| cast_modifiers::is_payment_method(slug))
}

/// All payment-method slugs (for spine extraction / tests).
pub fn payment_method_slugs() -> impl Iterator<Item = &'static str> {
    cast_modifiers::payment_method_slugs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_payment_methods() {
        assert!(is_payment_method("improvise"));
        assert!(is_payment_method("Convoke"));
        assert_eq!(display_payment_method("delve"), Some("Delve"));
        assert!(!is_payment_method("flying"));
    }
}

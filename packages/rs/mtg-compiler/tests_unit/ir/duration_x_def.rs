use crate::ir::{Duration, Span};

#[test]
fn duration_until_end_of_turn_json() {
    let d = Duration::until_end_of_turn();
    let v = serde_json::to_value(&d).unwrap();
    assert_eq!(
        v,
        serde_json::json!({
            "kind": "until_end_of",
            "step": "turn",
            "whose": "active",
            "which": { "kind": "this" }
        })
    );
    assert_eq!(d, Span::until_end_of_turn());
}

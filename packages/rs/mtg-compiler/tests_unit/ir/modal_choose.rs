use crate::ir::*;

#[test]
fn modal_choose_teamwork_roundtrips() {
    let m = Modal {
        choose: ModalChoose::one_or_both_if_teamwork(),
        modes: vec![Mode::with_effects(vec![Effect::GainLife { amount: 1 }])],
    };
    let v = serde_json::to_value(&m).unwrap();
    assert_eq!(v["choose"]["count"]["kind"], "one_or_both");
    assert_eq!(v["choose"]["gate"]["kind"], "if_teamwork");
    let back: Modal = serde_json::from_value(v).unwrap();
    assert_eq!(back, m);
}

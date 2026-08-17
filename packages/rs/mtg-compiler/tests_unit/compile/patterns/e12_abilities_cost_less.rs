use crate::ir::{ControllerRef, Effect};

#[test]
fn hulk_static_abilities_cost_less_is_typed() {
    let fx = crate::compile::parse_effect_text(
        "Power-up abilities of other creatures you control cost {3} less to activate.",
    );
    let Effect::AbilitiesCostLess {
        amount,
        ability_tags,
        other,
        sources,
    } = &fx[0]
    else {
        panic!("{:?}", fx);
    };
    assert_eq!(amount, "{3}");
    assert_eq!(ability_tags.as_slice(), ["power_up"]);
    assert!(*other);
    assert_eq!(sources.characteristics.types, ["creature"]);
    assert_eq!(sources.context.controller, Some(ControllerRef::You));
}

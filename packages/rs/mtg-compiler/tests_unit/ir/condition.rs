use crate::ir::condition::{CondPred, Condition};
use crate::ir::filter::{Characteristics, ControllerRef, MatchContext, ObjectMatch};
use crate::ir::ObjectRef;

#[test]
fn or_entered_or_controls_basic_land() {
    let c = Condition::or(vec![
        Condition::atom(CondPred::EnteredThisTurn {
            who: ObjectRef::Source,
        }),
        Condition::atom(CondPred::Controls {
            filter: ObjectMatch {
                characteristics: Characteristics {
                    types: vec!["land".into()],
                    supertypes: vec!["Basic".into()],
                    ..Default::default()
                },
                context: MatchContext {
                    controller: Some(ControllerRef::You),
                    ..Default::default()
                },
                ..Default::default()
            },
        }),
    ]);
    assert!(matches!(c, Condition::Or { .. }));
    let v = serde_json::to_value(&c).unwrap();
    assert_eq!(v["kind"], "or");
    assert_eq!(v["parts"][0]["kind"], "atom");
    assert_eq!(v["parts"][0]["pred"]["kind"], "entered_this_turn");
}

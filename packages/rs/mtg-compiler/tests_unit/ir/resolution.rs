use crate::ir::*;

#[test]
fn play_land_defaults_special_action() {
    let play_line = PlayLine::play_land(
        Costs::land_play(0.0),
        AsPermanent::predefined_token("test-land"),
        None,
    );

    match play_line {
        PlayLine::PlayLand { resolution, .. } => {
            assert_eq!(resolution, ResolutionKind::SpecialAction);
        }
        other => panic!("expected play land, got {other:?}"),
    }
}

#[test]
fn cast_defaults_uses_stack() {
    let play_line = PlayLine::cast_permanent(
        None,
        Costs::from_card(None, 0.0, vec![]),
        Speed::Sorcery,
        AsPermanent::predefined_token("test-permanent"),
        None,
    );

    match play_line {
        PlayLine::Cast { resolution, .. } => {
            assert_eq!(resolution, ResolutionKind::UsesStack);
        }
        other => panic!("expected cast, got {other:?}"),
    }
}

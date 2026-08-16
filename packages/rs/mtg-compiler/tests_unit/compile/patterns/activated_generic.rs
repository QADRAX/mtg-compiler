use super::*;
use crate::ir::{CostAtom, CostCombo};
use crate::oracle::CardOracle;

fn ctx() -> CardOracle {
    CardOracle {
        oracle_key: "Test".into(),
        name: "Test".into(),
        mana_cost: None,
        cmc: Some(0.0),
        type_line: Some("Creature".into()),
        oracle_text: None,
        colors: None,
        color_identity: vec![],
        keywords: vec![],
        power: None,
        toughness: None,
        loyalty: None,
        defense: None,
        layout: "normal".into(),
        faces: None,
    }
}

#[test]
fn parses_draw_with_extra_cost() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let text = "{2}{B}, Sacrifice an artifact or creature: Draw a card.";
    let m = try_parse(text, text, &pctx).unwrap();
    match &m.abilities[0] {
        Ability::ActivatedAbility {
            costs: Some(c),
            effects: Some(fx),
            ..
        } => {
            match c {
                CostCombo::All { parts } => {
                    assert!(matches!(
                        &parts[0],
                        CostCombo::Atom {
                            atom: CostAtom::Mana { cost }
                        } if cost == "{2}{B}"
                    ));
                    match &parts[1] {
                        CostCombo::Atom {
                            atom: CostAtom::Sacrifice { filter },
                        } => {
                            assert_eq!(
                                filter.characteristics.types,
                                ["artifact".to_string(), "creature".into()]
                            );
                        }
                        other => panic!("expected sacrifice NP, got {other:?}"),
                    }
                }
                other => panic!("expected All combo, got {other:?}"),
            }
            assert!(matches!(fx[0], Effect::DrawCards { amount: 1, .. }));
        }
        _ => panic!("expected activated"),
    }
}

#[test]
fn rejects_trigger() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    assert!(try_parse(
        "When this creature enters, draw a card.",
        "When this creature enters, draw a card.",
        &pctx
    )
    .is_none());
}

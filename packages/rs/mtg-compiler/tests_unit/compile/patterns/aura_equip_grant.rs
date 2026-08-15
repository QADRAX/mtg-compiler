use super::*;
use crate::oracle::CardOracle;

fn ctx() -> CardOracle {
    CardOracle {
        oracle_key: "Bonesplitter".into(),
        name: "Bonesplitter".into(),
        mana_cost: None,
        cmc: Some(1.0),
        type_line: Some("Artifact — Equipment".into()),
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
fn parses_equipped_pump() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let m = try_parse(
        "Equipped creature gets +2/+0.",
        "Equipped creature gets +2/+0.",
        &pctx,
    )
    .unwrap();
    match &m.abilities[0] {
        Ability::StaticAbility { effects, .. } => {
            assert!(matches!(
                &effects[0],
                Effect::ModifyPt {
                    power: 2,
                    toughness: 0,
                    to: EffectTo::EquippedCreature
                }
            ));
        }
        _ => panic!("expected static"),
    }
}

#[test]
fn parses_pacifism() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let m = try_parse(
        "Enchanted creature can't attack or block.",
        "Enchanted creature can't attack or block.",
        &pctx,
    )
    .unwrap();
    assert_eq!(m.abilities.len(), 1);
}

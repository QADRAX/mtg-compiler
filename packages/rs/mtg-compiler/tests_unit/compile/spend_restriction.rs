use super::parse_spend_restriction;
use crate::ir::*;

#[test]
fn parses_castle_doom_artifact_spell() {
    let r = parse_spend_restriction("cast an artifact spell");
    match r {
        SpendRestriction::CastSpell { filter } => {
            assert_eq!(filter.kind, ObjectKind::Spell);
            assert_eq!(filter.characteristics.types, vec!["artifact"]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn parses_avengers_tower_or() {
    let r = parse_spend_restriction("cast a Hero spell or to activate an ability of a Hero source");
    match r {
        SpendRestriction::Or(parts) => assert_eq!(parts.len(), 2),
        other => panic!("{other:?}"),
    }
}

#[test]
fn parses_ronin_equip() {
    let r = parse_spend_restriction("cast Equipment spells or activate equip abilities");
    match r {
        SpendRestriction::Or(parts) => {
            assert!(matches!(
                &parts[1],
                SpendRestriction::ActivateAbility {
                    keyword: Some(k),
                    ..
                } if k == "equip"
            ));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn parses_hydraulic_cant_nonartifact() {
    let r = parse_spend_restriction("cast a nonartifact spell");
    match r {
        SpendRestriction::CastSpell { filter } => {
            assert_eq!(filter.characteristics.not_types, vec!["artifact"]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn parses_shang_chi_activate_creature() {
    let r = parse_spend_restriction("activate abilities of creature sources");
    match r {
        SpendRestriction::ActivateAbility {
            source_filter,
            keyword: None,
        } => {
            assert_eq!(source_filter.kind, ObjectKind::Source);
            assert_eq!(source_filter.characteristics.types, vec!["creature"]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn unknown_phrase_stays_unknown() {
    assert_eq!(
        parse_spend_restriction("cast a planeswalker spell"),
        SpendRestriction::Unknown("cast a planeswalker spell".into())
    );
}

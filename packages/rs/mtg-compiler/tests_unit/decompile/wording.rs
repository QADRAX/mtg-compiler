use super::*;
use crate::ir::{AsPermanent, ObjectState, Quantity};

fn alien_effects() -> Vec<Effect> {
    let bp = AsPermanent::token(
        ObjectState {
            name: "Alien".into(),
            supertypes: vec![],
            types: vec!["creature".into()],
            subtypes: vec!["Alien".into()],
            power: Some("1".into()),
            toughness: Some("1".into()),
            loyalty: None,
            defense: None,
            colors: Some(vec!["R".into()]),
            keywords: vec!["haste".into()],
        },
        vec![
            Ability::keyword("haste"),
            Ability::StaticAbility {
                name: None,
                layer: None,
                condition: None,
                restrictions: vec![Restriction::MustAttack],
                effects: vec![],
                oracle_paragraph: None,
            },
        ],
    );
    vec![
        Effect::CreateToken {
            text: None,
            quantity: Some(Quantity::Fixed { amount: 1 }),
            token_blueprint: Some(Box::new(bp)),
        },
        Effect::PutCounters {
            counter: "+1/+1".into(),
            on: ObjectRef::It,
            quantity: Quantity::ForEach {
                count: Count::Counters {
                    counter: "invasion".into(),
                    on: ObjectRef::This,
                },
            },
        },
        Effect::PutCounters {
            counter: "invasion".into(),
            on: ObjectRef::This,
            quantity: Quantity::Fixed { amount: 1 },
        },
    ]
}

#[test]
fn emits_alien_invasion_paragraph() {
    let types = vec!["enchantment".into()];
    let ctx = EmitCtx {
        source_types: &types,
        source_supertypes: &[],
    };
    let when = TriggerEvent::begin_combat_you();
    let text = emit_triggered(&when, &alien_effects(), &ctx).unwrap();
    assert_eq!(
        text,
        "At the beginning of combat on your turn, create a 1/1 red Alien creature token with haste and \"This token attacks each combat if able.\" Put a +1/+1 counter on it for each invasion counter on this enchantment, then put an invasion counter on this enchantment."
    );
}

#[test]
fn emits_flying_keyword_ability() {
    let a = Ability::keyword("flying");
    let ctx = EmitCtx::default();
    assert_eq!(emit_ability(&a, &ctx).as_deref(), Some("Flying"));
}

#[test]
fn coalesce_flying_vigilance_line() {
    let abs = vec![Ability::keyword("flying"), Ability::keyword("vigilance")];
    let types = vec!["creature".into()];
    let ctx = EmitCtx {
        source_types: &types,
        source_supertypes: &[],
    };
    let text = emit_ability_list(&abs, &ctx).unwrap();
    assert_eq!(text, "Flying, vigilance");
}

#[test]
fn emits_tap_add_white() {
    let a = Ability::ActivatedAbility {
        name: None,
        costs: Some(ActivationCosts {
            mana_cost: None,
            tap: Some(true),
            extra: None,
        }),
        effects: Some(vec![Effect::AddMana {
            mana: "{W}".into(),
            spend_only: None,
        }]),
        tags: None,
        limits: None,
        oracle_snippet: None,
        timing: None,
        oracle_paragraph: None,
    };
    let ctx = EmitCtx::default();
    assert_eq!(emit_ability(&a, &ctx).as_deref(), Some("{T}: Add {W}."));
}

#[test]
fn emits_named_etb_draw() {
    let a = Ability::TriggeredAbility {
        name: Some("Avian Telepathy".into()),
        when: Some(TriggerEvent::named("etb")),
        condition: None,
        restrictions: vec![],
        effects: vec![Effect::DrawCards { amount: 1 }],
        modal: None,
        limits: None,
        oracle_paragraph: None,
    };
    let types = vec!["creature".into()];
    let ctx = EmitCtx {
        source_types: &types,
        source_supertypes: &[],
    };
    assert_eq!(
        emit_ability(&a, &ctx).as_deref(),
        Some("Avian Telepathy — When this creature enters, draw a card.")
    );
}

#[test]
fn emits_draw_spell() {
    let a = Ability::SpellAbility {
        effects: Some(vec![Effect::DrawCards { amount: 2 }]),
        modal: None,
        oracle_paragraph: None,
    };
    let ctx = EmitCtx::default();
    assert_eq!(emit_ability(&a, &ctx).as_deref(), Some("Draw two cards."));
}

#[test]
fn emits_food_token() {
    let bp = AsPermanent::predefined_token("food");
    let e = Effect::CreateToken {
        text: None,
        quantity: Some(Quantity::Fixed { amount: 1 }),
        token_blueprint: Some(Box::new(bp)),
    };
    let ctx = EmitCtx::default();
    assert_eq!(emit_effect(&e, &ctx).as_deref(), Some("create a Food token"));
}

#[test]
fn emits_two_colorless_creatures() {
    let bp = AsPermanent::token(
        ObjectState {
            name: "Wall".into(),
            supertypes: vec![],
            types: vec!["creature".into()],
            subtypes: vec!["Wall".into()],
            power: Some("0".into()),
            toughness: Some("4".into()),
            loyalty: None,
            defense: None,
            colors: Some(vec![]),
            keywords: vec![],
        },
        vec![],
    );
    let e = Effect::CreateToken {
        text: None,
        quantity: Some(Quantity::Fixed { amount: 2 }),
        token_blueprint: Some(Box::new(bp)),
    };
    let ctx = EmitCtx::default();
    assert_eq!(
        emit_effect(&e, &ctx).as_deref(),
        Some("create two 0/4 colorless Wall creature tokens")
    );
}

#[test]
fn emits_ward_2() {
    assert_eq!(emit_keyword_slug("ward_2").as_deref(), Some("Ward {2}"));
}

#[test]
fn emits_destroy_target_creature() {
    let e = Effect::Destroy {
        filter: "target creature".into(),
    };
    let ctx = EmitCtx::default();
    assert_eq!(emit_effect(&e, &ctx).as_deref(), Some("destroy target creature"));
}

#[test]
fn emits_pump_ueot() {
    let e = Effect::Pump {
        power: 2,
        toughness: 2,
        filter: "target creature".into(),
        until_end_of_turn: true,
    };
    let ctx = EmitCtx::default();
    assert_eq!(
        emit_effect(&e, &ctx).as_deref(),
        Some("target creature gets +2/+2 until end of turn")
    );
}

#[test]
fn emits_pacifism_static() {
    let a = Ability::StaticAbility {
        name: None,
        layer: None,
        condition: None,
        restrictions: vec![],
        effects: vec![Effect::CantAttackOrBlock {
            to: EffectTo::EnchantedCreature,
        }],
        oracle_paragraph: None,
    };
    let ctx = EmitCtx::default();
    assert_eq!(
        emit_ability(&a, &ctx).as_deref(),
        Some("Enchanted creature can't attack or block.")
    );
}

#[test]
fn emits_sacrifice_self_creature() {
    let types = vec!["creature".into()];
    let ctx = EmitCtx {
        source_types: &types,
        source_supertypes: &[],
    };
    assert_eq!(
        emit_effect(&Effect::SacrificeSelf, &ctx).as_deref(),
        Some("sacrifice this creature")
    );
}

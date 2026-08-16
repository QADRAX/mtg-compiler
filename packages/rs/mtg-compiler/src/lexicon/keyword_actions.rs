//! Keyword actions catalog (CR 701).
//!
//! Distinct from keyword *abilities* (CR 702 / `keywords-702.json`).

use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

use crate::ir::ObjectRef;

/// Who performs / is instructed by the keyword action (CR 701).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeywordActionActor {
    Player,
    Object,
}

/// Closed arg bag for emit (no `serde_json::Value`).
#[derive(Debug, Clone, Copy)]
pub struct KeywordActionArgs<'a> {
    pub amount: Option<i64>,
    pub subject: Option<&'a ObjectRef>,
    pub optional: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    #[allow(dead_code)]
    cr: Option<String>,
    actor: String,
    #[allow(dead_code)]
    args: Vec<String>,
    #[serde(default)]
    emit: Option<String>,
    #[serde(default)]
    emit_special: Option<String>,
}

#[derive(Deserialize)]
struct Catalog {
    #[allow(dead_code)]
    version: String,
    actions: HashMap<String, Entry>,
}

fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../catalogs/keyword-actions-701.json"
        )))
        .expect("keyword-actions-701.json")
    })
}

fn norm(id: &str) -> String {
    id.to_ascii_lowercase().replace(' ', "_").replace('-', "_")
}

fn lookup(id: &str) -> Option<&'static Entry> {
    catalog().actions.get(&norm(id))
}

/// True if `id` is a known CR 701 keyword action.
pub fn is_keyword_action(id: &str) -> bool {
    lookup(id).is_some()
}

/// Actor kind for a catalog id, if known.
pub fn actor_of(id: &str) -> Option<KeywordActionActor> {
    let e = lookup(id)?;
    match e.actor.as_str() {
        "player" => Some(KeywordActionActor::Player),
        "object" => Some(KeywordActionActor::Object),
        _ => None,
    }
}

fn subject_english(subject: Option<&ObjectRef>) -> Option<String> {
    match subject {
        None | Some(ObjectRef::Source) => Some("it".into()),
        Some(ObjectRef::SameAs {
            role: crate::ir::DiscourseRole::CreatedByEffect,
            ..
        }) => Some("it".into()),
        Some(ObjectRef::SameAs { filter, .. }) if filter.is_empty_match() => Some("it".into()),
        Some(ObjectRef::This) => Some("this".into()),
        Some(ObjectRef::You) => Some("you".into()),
        Some(ObjectRef::Filter { filter: _ })
        | Some(ObjectRef::Target { filter: _ })
        | Some(ObjectRef::SameAs { .. }) => None::<String>,
    }
}

/// English fragment for a keyword action effect.
pub fn emit(id: &str, args: &KeywordActionArgs<'_>) -> Option<String> {
    let e = lookup(id)?;
    let id = norm(id);

    if e.emit_special.as_deref() == Some("investigate_times") {
        let n = args.amount?;
        return Some(match n {
            1 => "investigate".into(),
            2 => "investigate twice".into(),
            n if n > 2 => format!("investigate {n} times"),
            _ => return None,
        });
    }

    if id == "connive" {
        let subj = subject_english(args.subject)?;
        return Some(if args.optional {
            format!("you may have {subj} connive")
        } else {
            format!("{subj} connives")
        });
    }

    let tmpl = e.emit.as_deref()?;
    let amount = args.amount?;
    Some(tmpl.replace("{amount}", &amount.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scry_is_keyword_action_player() {
        assert!(is_keyword_action("scry"));
        assert_eq!(actor_of("scry"), Some(KeywordActionActor::Player));
        assert_eq!(actor_of("connive"), Some(KeywordActionActor::Object));
    }

    #[test]
    fn emit_scry_and_investigate() {
        let a = KeywordActionArgs {
            amount: Some(2),
            subject: None,
            optional: false,
        };
        assert_eq!(emit("scry", &a).as_deref(), Some("scry 2"));
        assert_eq!(
            emit(
                "investigate",
                &KeywordActionArgs {
                    amount: Some(1),
                    subject: None,
                    optional: false,
                }
            )
            .as_deref(),
            Some("investigate")
        );
        assert_eq!(
            emit(
                "investigate",
                &KeywordActionArgs {
                    amount: Some(2),
                    subject: None,
                    optional: false,
                }
            )
            .as_deref(),
            Some("investigate twice")
        );
    }

    #[test]
    fn emit_connive_optional_it() {
        let it = ObjectRef::same_as_pronoun(crate::ir::DiscourseRole::EventSubject);
        let a = KeywordActionArgs {
            amount: None,
            subject: Some(&it),
            optional: true,
        };
        assert_eq!(
            emit("connive", &a).as_deref(),
            Some("you may have it connive")
        );
    }
}

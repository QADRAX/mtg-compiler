//! Scryfall card JSON → [`CardOracle`] (mirrors JS `scryfallToOracle`).

use serde_json::Value;

use crate::oracle::{CardFace, CardOracle};

/// Map one Scryfall card object to CardOracle.
pub fn scryfall_to_oracle(card: &Value) -> Option<CardOracle> {
    let name = card.get("name")?.as_str()?.to_string();
    let faces_raw = card.get("card_faces").and_then(|v| v.as_array());
    let faces = if let Some(arr) = faces_raw {
        if arr.len() >= 2 {
            Some(
                arr.iter()
                    .map(|f| CardFace {
                        name: f.get("name").and_then(|v| v.as_str()).unwrap_or("").into(),
                        mana_cost: str_opt(f, "mana_cost"),
                        type_line: str_opt(f, "type_line"),
                        oracle_text: str_opt(f, "oracle_text"),
                        colors: str_vec_opt(f, "colors"),
                        power: str_opt(f, "power"),
                        toughness: str_opt(f, "toughness"),
                        loyalty: str_opt(f, "loyalty"),
                        defense: None,
                        keywords: vec![],
                    })
                    .collect(),
            )
        } else {
            None
        }
    } else {
        None
    };
    let multiface = faces.is_some();
    Some(CardOracle {
        oracle_key: name.clone(),
        name,
        mana_cost: str_opt(card, "mana_cost"),
        cmc: card.get("cmc").and_then(|v| v.as_f64()),
        type_line: str_opt(card, "type_line"),
        oracle_text: if multiface {
            None
        } else {
            str_opt(card, "oracle_text")
        },
        colors: str_vec_opt(card, "colors"),
        color_identity: str_vec(card, "color_identity"),
        keywords: str_vec(card, "keywords"),
        power: if multiface {
            None
        } else {
            str_opt(card, "power")
        },
        toughness: if multiface {
            None
        } else {
            str_opt(card, "toughness")
        },
        loyalty: str_opt(card, "loyalty"),
        defense: None,
        layout: card
            .get("layout")
            .and_then(|v| v.as_str())
            .unwrap_or("normal")
            .to_string(),
        faces,
    })
}

/// Slugify a card name (JS `slugify`).
pub fn slugify(name: &str) -> String {
    let mut s: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    while s.contains("--") {
        s = s.replace("--", "-");
    }
    s.trim_matches('-').to_string()
}

fn str_opt(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(|x| x.as_str())
        .map(|s| s.to_string())
}

fn str_vec(v: &Value, key: &str) -> Vec<String> {
    v.get(key)
        .and_then(|x| x.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn str_vec_opt(v: &Value, key: &str) -> Option<Vec<String>> {
    let a = v.get(key)?.as_array()?;
    Some(
        a.iter()
            .filter_map(|x| x.as_str().map(str::to_string))
            .collect(),
    )
}

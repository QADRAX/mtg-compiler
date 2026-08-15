//! Canonicalize CardOracle for round-trip equality.

use crate::oracle::{CardFace, CardOracle};

/// Canonical form for full-card round-trip comparison.
pub fn normalize_oracle(card: &CardOracle) -> CardOracle {
    CardOracle {
        oracle_key: card.oracle_key.trim().to_string(),
        name: card.name.trim().to_string(),
        mana_cost: norm_opt_string(card.mana_cost.as_deref()),
        cmc: card.cmc,
        type_line: norm_opt_string(card.type_line.as_deref()),
        oracle_text: norm_oracle_text(card.oracle_text.as_deref()),
        colors: norm_colors(card.colors.as_ref()),
        color_identity: sort_wubrg(&card.color_identity),
        keywords: card
            .keywords
            .iter()
            .map(|k| k.trim().to_string())
            .filter(|k| !k.is_empty())
            .collect(),
        power: norm_opt_string(card.power.as_deref()),
        toughness: norm_opt_string(card.toughness.as_deref()),
        loyalty: norm_opt_string(card.loyalty.as_deref()),
        defense: norm_opt_string(card.defense.as_deref()),
        layout: card.layout.trim().to_string(),
        faces: card
            .faces
            .as_ref()
            .map(|faces| faces.iter().map(normalize_face).collect::<Vec<_>>()),
    }
}

fn normalize_face(face: &CardFace) -> CardFace {
    CardFace {
        name: face.name.trim().to_string(),
        mana_cost: norm_opt_string(face.mana_cost.as_deref()),
        type_line: norm_opt_string(face.type_line.as_deref()),
        oracle_text: norm_oracle_text(face.oracle_text.as_deref()),
        colors: norm_colors(face.colors.as_ref()),
        power: norm_opt_string(face.power.as_deref()),
        toughness: norm_opt_string(face.toughness.as_deref()),
        loyalty: norm_opt_string(face.loyalty.as_deref()),
        defense: norm_opt_string(face.defense.as_deref()),
        keywords: face
            .keywords
            .iter()
            .map(|k| k.trim().to_string())
            .filter(|k| !k.is_empty())
            .collect(),
    }
}

fn norm_opt_string(s: Option<&str>) -> Option<String> {
    match s {
        None => None,
        Some(s) => {
            let t = s.trim();
            if t.is_empty() {
                None
            } else {
                Some(t.to_string())
            }
        }
    }
}

fn norm_oracle_text(s: Option<&str>) -> Option<String> {
    let Some(s) = s else {
        return None;
    };
    let lines: Vec<String> = s
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .split('\n')
        .map(|line| {
            let stripped = strip_reminders(line.trim());
            stripped.trim().to_string()
        })
        .filter(|l| !l.is_empty())
        .collect();
    if lines.is_empty() {
        None
    } else {
        Some(lines.join("\n"))
    }
}

fn strip_reminders(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut depth = 0i32;
    for ch in text.chars() {
        match ch {
            '(' => depth += 1,
            ')' => depth = (depth - 1).max(0),
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn norm_colors(colors: Option<&Vec<String>>) -> Option<Vec<String>> {
    colors.map(|c| sort_wubrg(c)).filter(|c| !c.is_empty())
}

fn sort_wubrg(colors: &[String]) -> Vec<String> {
    let order = ["W", "U", "B", "R", "G", "C"];
    let mut out: Vec<String> = colors
        .iter()
        .map(|c| c.trim().to_ascii_uppercase())
        .filter(|c| !c.is_empty())
        .collect();
    out.sort_by_key(|c| {
        order
            .iter()
            .position(|o| *o == c.as_str())
            .unwrap_or(order.len())
    });
    out.dedup();
    out
}

#[cfg(test)]
#[path = "../../tests_unit/oracle/normalize.rs"]
mod tests;


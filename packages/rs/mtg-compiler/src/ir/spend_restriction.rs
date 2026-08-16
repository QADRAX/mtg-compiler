//! Typed restrictions on spending mana.

use serde::{Deserialize, Serialize};

use crate::ir::ObjectFilter;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum SpendRestriction {
    CastSpell {
        filter: ObjectFilter,
    },
    ActivateAbility {
        source_filter: ObjectFilter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        keyword: Option<String>,
    },
    Or(#[serde(with = "or_serde")] Vec<SpendRestriction>),
    Unknown(#[serde(with = "unknown_serde")] String),
}

impl SpendRestriction {
    pub fn has_unknown(&self) -> bool {
        match self {
            Self::Unknown(_) => true,
            Self::Or(parts) => parts.iter().any(Self::has_unknown),
            Self::CastSpell { .. } | Self::ActivateAbility { .. } => false,
        }
    }
}

mod or_serde {
    use serde::ser::SerializeMap;
    use serde::{Deserialize, Deserializer, Serializer};

    use super::SpendRestriction;

    pub fn serialize<S>(parts: &[SpendRestriction], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut map = serializer.serialize_map(Some(1))?;
        map.serialize_entry("parts", parts)?;
        map.end()
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Vec<SpendRestriction>, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct OrFields {
            parts: Vec<SpendRestriction>,
        }

        Ok(OrFields::deserialize(deserializer)?.parts)
    }
}

mod unknown_serde {
    use serde::ser::SerializeMap;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(text: &str, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut map = serializer.serialize_map(Some(1))?;
        map.serialize_entry("text", text)?;
        map.end()
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<String, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct UnknownFields {
            text: String,
        }

        Ok(UnknownFields::deserialize(deserializer)?.text)
    }
}

#[cfg(test)]
#[path = "../../tests_unit/ir/spend_restriction.rs"]
mod tests;

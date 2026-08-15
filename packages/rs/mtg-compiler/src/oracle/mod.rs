//! CardOracle input types.

mod card;
mod normalize;
mod scryfall;

pub use card::{CardFace, CardOracle};
pub use normalize::normalize_oracle;
pub use scryfall::{scryfall_to_oracle, slugify};

use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
pub enum Error {
    #[error("unsupported irVersion {found} (expected {expected})")]
    UnsupportedIrVersion { found: String, expected: &'static str },

    #[error("invalid game line: {0}")]
    InvalidGraph(String),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

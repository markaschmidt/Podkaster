use thiserror::Error;

#[derive(Debug, Error)]
pub enum ArxivError {
    #[error("Arxiv client is not initialized")]
    NotInitialized,
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Arxiv API error ({status}): {message}")]
    Api { status: u16, message: String },
    #[error("Failed to parse Arxiv response: {0}")]
    Parse(String),
    #[error("{0}")]
    Other(String),
}

use thiserror::Error;

#[derive(Debug, Error)]
pub enum PapersError {
    #[error("Papers service is not initialized")]
    NotInitialized,
    #[error("Database error: {0}")]
    Database(String),
    #[error("Arxiv error: {0}")]
    Arxiv(#[from] crate::arxiv::ArxivError),
    #[error("No network connection to Arxiv")]
    Offline,
    #[error("{0}")]
    Other(String),
}

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ProjectsError {
    #[error("Projects service is not initialized")]
    NotInitialized,
    #[error("Project not found: {0}")]
    NotFound(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("{0}")]
    Other(String),
}

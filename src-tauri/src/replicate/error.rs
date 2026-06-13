use thiserror::Error;

#[derive(Debug, Error)]
pub enum ReplicateError {
    #[error("Replicate client is not initialized")]
    NotInitialized,
    #[error(
        "Missing API token. Set replicate_podkaster in a .env file at the project root."
    )]
    MissingToken,
    #[error("Invalid model slug: {0}")]
    InvalidModel(String),
    #[error("Unknown task: {0}")]
    UnknownTask(String),
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Replicate API error ({status}): {message}")]
    Api { status: u16, message: String },
    #[error("Prediction {id} failed: {detail}")]
    PredictionFailed { id: String, detail: String },
    #[error("Prediction {id} was canceled")]
    PredictionCanceled { id: String },
    #[error("Prediction {id} timed out after {seconds}s")]
    PredictionTimeout { id: String, seconds: u64 },
    #[error("{0}")]
    Other(String),
}

impl ReplicateError {
    pub fn user_message(&self) -> String {
        self.to_string()
    }
}

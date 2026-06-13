use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::DEFAULT_API_BASE;

#[derive(Debug, Error)]
pub enum PodkasterApiError {
    #[error("Podkaster API client is not initialized")]
    NotInitialized,
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),
    #[error("{message}")]
    Api {
        status: u16,
        message: String,
    },
    #[error("{0}")]
    Other(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvokeError {
    pub message: String,
    pub status: Option<u16>,
    pub kind: String,
}

impl PodkasterApiError {
    pub fn to_invoke_error(&self) -> InvokeError {
        match self {
            PodkasterApiError::Network(e) => InvokeError {
                message: if e.is_timeout() {
                    "Request timed out. The podcast pipeline can take several minutes.".to_string()
                } else if e.is_connect() {
                    format!(
                        "Cannot reach Podkaster API at {DEFAULT_API_BASE}. Check the VPS is running."
                    )
                } else {
                    format!("Network error: {e}")
                },
                status: None,
                kind: "network".to_string(),
            },
            PodkasterApiError::Api { status, message } => InvokeError {
                message: message.clone(),
                status: Some(*status),
                kind: api_kind(*status),
            },
            PodkasterApiError::NotInitialized => InvokeError {
                message: "API client not initialized".to_string(),
                status: None,
                kind: "internal".to_string(),
            },
            PodkasterApiError::Other(msg) => InvokeError {
                message: msg.clone(),
                status: None,
                kind: "internal".to_string(),
            },
        }
    }

    pub fn into_invoke_string(self) -> String {
        serde_json::to_string(&self.to_invoke_error()).unwrap_or_else(|_| self.to_string())
    }
}

fn api_kind(status: u16) -> String {
    match status {
        404 => "not_found",
        422 => "validation",
        502 => "upstream",
        503 => "unavailable",
        500..=599 => "server",
        _ => "api",
    }
    .to_string()
}

pub fn parse_api_error(status: u16, body: &str) -> PodkasterApiError {
    let message = serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|v| {
            v.get("detail")
                .and_then(|d| {
                    if let Some(s) = d.as_str() {
                        return Some(s.to_string());
                    }
                    d.as_array().and_then(|arr| {
                        arr.first().and_then(|item| {
                            item.get("msg")
                                .and_then(|m| m.as_str())
                                .map(|s| s.to_string())
                        })
                    })
                })
                .or_else(|| v.get("message").and_then(|m| m.as_str().map(|s| s.to_string())))
        })
        .unwrap_or_else(|| {
            if body.len() > 300 {
                format!("{}…", &body[..300])
            } else {
                body.to_string()
            }
        });

    PodkasterApiError::Api { status, message }
}

use std::time::Duration;

use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::error::ReplicateError;
use super::models::ModelSlug;

const API_BASE: &str = "https://api.replicate.com/v1";
const DEFAULT_POLL_INTERVAL_MS: u64 = 1000;
const DEFAULT_MAX_WAIT_SECS: u64 = 600;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prediction {
    pub id: String,
    pub status: String,
    #[serde(default)]
    pub input: Value,
    #[serde(default)]
    pub output: Option<Value>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub logs: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ReplicateHttpClient {
    http: reqwest::Client,
    token: String,
    poll_interval: Duration,
    max_wait: Duration,
}

impl ReplicateHttpClient {
    pub fn new(token: String) -> Result<Self, ReplicateError> {
        if token.trim().is_empty() {
            return Err(ReplicateError::MissingToken);
        }

        Ok(Self {
            http: reqwest::Client::builder()
                .user_agent("podkaster/0.1")
                .build()?,
            token,
            poll_interval: Duration::from_millis(DEFAULT_POLL_INTERVAL_MS),
            max_wait: Duration::from_secs(DEFAULT_MAX_WAIT_SECS),
        })
    }

    fn auth_headers(&self) -> Result<HeaderMap, ReplicateError> {
        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {}", self.token))
                .map_err(|e| ReplicateError::Other(e.to_string()))?,
        );
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        Ok(headers)
    }

    pub async fn run_model(&self, model: &ModelSlug, input: Value) -> Result<Prediction, ReplicateError> {
        let prediction = self.create_prediction(model, input).await?;
        self.wait_for_prediction(&prediction.id).await
    }

    pub async fn create_prediction(
        &self,
        model: &ModelSlug,
        input: Value,
    ) -> Result<Prediction, ReplicateError> {
        if let Some(version) = model.version_field() {
            let body = serde_json::json!({ "version": version, "input": input });
            let url = format!("{API_BASE}/predictions");
            self.post_prediction(&url, body).await
        } else {
            let (owner, name) = model
                .owner_and_name()
                .map_err(ReplicateError::InvalidModel)?;
            let body = serde_json::json!({ "input": input });
            let url = format!("{API_BASE}/models/{owner}/{name}/predictions");
            self.post_prediction(&url, body).await
        }
    }

    async fn post_prediction(&self, url: &str, body: Value) -> Result<Prediction, ReplicateError> {
        let response = self
            .http
            .post(url)
            .headers(self.auth_headers()?)
            .header("Prefer", "wait=60")
            .json(&body)
            .send()
            .await?;

        Self::parse_prediction_response(response).await
    }

    pub async fn get_prediction(&self, id: &str) -> Result<Prediction, ReplicateError> {
        let url = format!("{API_BASE}/predictions/{id}");
        let response = self
            .http
            .get(&url)
            .headers(self.auth_headers()?)
            .send()
            .await?;

        Self::parse_prediction_response(response).await
    }

    pub async fn wait_for_prediction(&self, id: &str) -> Result<Prediction, ReplicateError> {
        let started = std::time::Instant::now();

        loop {
            let prediction = self.get_prediction(id).await?;

            match prediction.status.as_str() {
                "succeeded" => return Ok(prediction),
                "failed" => {
                    let detail = prediction
                        .error
                        .unwrap_or_else(|| "unknown error".to_string());
                    return Err(ReplicateError::PredictionFailed {
                        id: id.to_string(),
                        detail,
                    });
                }
                "canceled" => {
                    return Err(ReplicateError::PredictionCanceled {
                        id: id.to_string(),
                    });
                }
                _ => {
                    if started.elapsed() >= self.max_wait {
                        return Err(ReplicateError::PredictionTimeout {
                            id: id.to_string(),
                            seconds: self.max_wait.as_secs(),
                        });
                    }
                    tokio::time::sleep(self.poll_interval).await;
                }
            }
        }
    }

    async fn parse_prediction_response(
        response: reqwest::Response,
    ) -> Result<Prediction, ReplicateError> {
        let status = response.status();
        let text = response.text().await?;

        if !status.is_success() {
            let message = serde_json::from_str::<Value>(&text)
                .ok()
                .and_then(|v| {
                    v.get("detail")
                        .and_then(|d| d.as_str().map(|s| s.to_string()))
                        .or_else(|| v.get("title").and_then(|t| t.as_str().map(|s| s.to_string())))
                })
                .unwrap_or(text);
            return Err(ReplicateError::Api {
                status: status.as_u16(),
                message,
            });
        }

        serde_json::from_str(&text).map_err(|e| ReplicateError::Other(format!("invalid JSON: {e}; body: {text}")))
    }
}

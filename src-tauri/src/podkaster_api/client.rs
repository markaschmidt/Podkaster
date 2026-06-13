use std::time::Duration;

use reqwest::Client;
use serde::de::DeserializeOwned;
use serde::Serialize;

use super::error::{parse_api_error, PodkasterApiError};
use super::types::{
    AnalyzeRequest, AnalyzeResponse, ExtractPdfRequest, ExtractPdfResponse,
    FieldsResponse, GeneratePodcastRequest, HealthResponse, PaperGetResponse, PaperMetadata,
    PodcastAssetsResponse, PopularPapersResponse, SearchPapersResponse,
};

use super::DEFAULT_API_BASE;
const PODCAST_TIMEOUT: Duration = Duration::from_secs(300);
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);

pub struct PodkasterHttpClient {
    http: Client,
    base_url: String,
}

impl PodkasterHttpClient {
    pub fn new(base_url: Option<String>) -> Result<Self, PodkasterApiError> {
        let base = base_url
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_API_BASE.to_string());
        let base_url = base.trim_end_matches('/').to_string();

        let http = Client::builder()
            .user_agent("Podkaster/0.1 (tauri)")
            .timeout(DEFAULT_TIMEOUT)
            .build()?;

        Ok(Self { http, base_url })
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    async fn get_json<T: DeserializeOwned>(&self, path: &str) -> Result<T, PodkasterApiError> {
        let response = self.http.get(self.url(path)).send().await?;
        Self::decode(response).await
    }

    async fn post_json<T, B>(&self, path: &str, body: &B) -> Result<T, PodkasterApiError>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        let response = self
            .http
            .post(self.url(path))
            .json(body)
            .send()
            .await?;
        Self::decode(response).await
    }

    async fn post_json_long<T, B>(&self, path: &str, body: &B) -> Result<T, PodkasterApiError>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        let response = self
            .http
            .post(self.url(path))
            .timeout(PODCAST_TIMEOUT)
            .json(body)
            .send()
            .await?;
        Self::decode(response).await
    }

    async fn decode<T: DeserializeOwned>(
        response: reqwest::Response,
    ) -> Result<T, PodkasterApiError> {
        let status = response.status();
        let body = response.text().await?;

        if status.is_success() {
            serde_json::from_str(&body).map_err(|e| {
                PodkasterApiError::Other(format!("Invalid API response: {e}"))
            })
        } else {
            Err(parse_api_error(status.as_u16(), &body))
        }
    }

    pub async fn health(&self) -> Result<HealthResponse, PodkasterApiError> {
        self.get_json("/health").await
    }

    pub async fn list_fields(&self) -> Result<FieldsResponse, PodkasterApiError> {
        self.get_json("/papers/fields").await
    }

    pub async fn popular(&self, limit: u32) -> Result<PopularPapersResponse, PodkasterApiError> {
        self.get_json(&format!("/papers/popular?limit={limit}"))
            .await
    }

    pub async fn popular_field(
        &self,
        field: &str,
        limit: u32,
    ) -> Result<PopularPapersResponse, PodkasterApiError> {
        self.get_json(&format!("/papers/{field}/popular?limit={limit}"))
            .await
    }

    pub async fn dev_seed_popular(
        &self,
        field: &str,
        limit: u32,
    ) -> Result<serde_json::Value, PodkasterApiError> {
        let url = self.url(&format!("/papers/dev/seed-popular?field={field}&limit={limit}"));
        let response = self.http.post(&url).json(&serde_json::json!({})).send().await?;
        Self::decode(response).await
    }

    pub async fn search(
        &self,
        field: &str,
        query: &str,
        max_results: u32,
    ) -> Result<SearchPapersResponse, PodkasterApiError> {
        let q = urlencoding::encode(query);
        self.get_json(&format!(
            "/papers/{field}/search?q={q}&max_results={max_results}"
        ))
        .await
    }

    pub async fn get_paper(
        &self,
        field: &str,
        arxiv_id: &str,
    ) -> Result<PaperMetadata, PodkasterApiError> {
        let wrapped: PaperGetResponse = self
            .get_json(&format!("/papers/{field}/{arxiv_id}"))
            .await?;
        Ok(wrapped.paper)
    }

    pub async fn extract_pdf(
        &self,
        request: &ExtractPdfRequest,
    ) -> Result<ExtractPdfResponse, PodkasterApiError> {
        self.post_json("/papers/extract-pdf", request).await
    }

    pub async fn analyze(&self, request: &AnalyzeRequest) -> Result<AnalyzeResponse, PodkasterApiError> {
        self.post_json("/papers/analyze", request).await
    }

    pub async fn generate_podcast(
        &self,
        request: &GeneratePodcastRequest,
    ) -> Result<PodcastAssetsResponse, PodkasterApiError> {
        self.post_json_long("/podcast/generate", request).await
    }

    pub async fn podcast_summary(
        &self,
        arxiv_id: &str,
    ) -> Result<serde_json::Value, PodkasterApiError> {
        self.post_json(
            "/podcast/summary",
            &serde_json::json!({ "arxiv_id": arxiv_id }),
        )
        .await
    }

    pub async fn podcast_thumbnail(
        &self,
        arxiv_id: &str,
    ) -> Result<serde_json::Value, PodkasterApiError> {
        self.post_json(
            "/podcast/thumbnail",
            &serde_json::json!({ "arxiv_id": arxiv_id }),
        )
        .await
    }

    pub async fn podcast_transcript(
        &self,
        arxiv_id: &str,
    ) -> Result<serde_json::Value, PodkasterApiError> {
        self.post_json(
            "/podcast/transcript",
            &serde_json::json!({ "arxiv_id": arxiv_id }),
        )
        .await
    }
}

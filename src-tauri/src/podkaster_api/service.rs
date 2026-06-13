use std::sync::{Arc, OnceLock};

use crate::config;

use super::client::PodkasterHttpClient;
use super::error::PodkasterApiError;
use super::types::{
    AnalyzeRequest, AnalyzeResponse, ExtractPdfRequest, ExtractPdfResponse, FeedItemDto,
    FieldsResponse, GeneratePodcastRequest, HealthResponse, PaperMetadata, PodcastAssetsResponse,
    PopularPapersResponse, RecommendationsFeed, SearchPapersResponse,
};

static API_SINGLETON: OnceLock<Arc<PodkasterApiService>> = OnceLock::new();

/// Research feed: today's popular papers for this field.
pub const FEED_FIELD: &str = "ai";
pub const FEED_LIMIT: u32 = 5;

#[derive(Clone)]
pub struct PodkasterApiService {
    inner: Arc<PodkasterHttpClient>,
}

impl PodkasterApiService {
    pub fn init_global() -> Result<Arc<Self>, PodkasterApiError> {
        if let Some(existing) = API_SINGLETON.get() {
            return Ok(existing.clone());
        }
        config::load_dotenv();
        let base_url = std::env::var("PODKASTER_API_URL").ok();
        let service = Arc::new(Self {
            inner: Arc::new(PodkasterHttpClient::new(base_url)?),
        });
        let _ = API_SINGLETON.set(service.clone());
        Ok(API_SINGLETON.get().unwrap().clone())
    }

    pub fn global() -> Result<Arc<Self>, PodkasterApiError> {
        API_SINGLETON
            .get()
            .cloned()
            .ok_or(PodkasterApiError::NotInitialized)
    }

    pub async fn health(&self) -> Result<HealthResponse, PodkasterApiError> {
        self.inner.health().await
    }

    pub async fn list_fields(&self) -> Result<FieldsResponse, PodkasterApiError> {
        self.inner.list_fields().await
    }

    pub async fn popular(&self, limit: u32) -> Result<PopularPapersResponse, PodkasterApiError> {
        self.inner.popular(limit).await
    }

    pub async fn popular_field(
        &self,
        field: &str,
        limit: u32,
    ) -> Result<PopularPapersResponse, PodkasterApiError> {
        self.inner.popular_field(field, limit).await
    }

    pub async fn search(
        &self,
        field: &str,
        query: &str,
        max_results: u32,
    ) -> Result<SearchPapersResponse, PodkasterApiError> {
        self.inner.search(field, query, max_results).await
    }

    pub async fn get_paper(
        &self,
        field: &str,
        arxiv_id: &str,
    ) -> Result<PaperMetadata, PodkasterApiError> {
        self.inner.get_paper(field, arxiv_id).await
    }

    pub async fn extract_pdf(
        &self,
        request: ExtractPdfRequest,
    ) -> Result<ExtractPdfResponse, PodkasterApiError> {
        self.inner.extract_pdf(&request).await
    }

    pub async fn analyze(&self, request: AnalyzeRequest) -> Result<AnalyzeResponse, PodkasterApiError> {
        self.inner.analyze(&request).await
    }

    pub async fn generate_podcast(
        &self,
        request: GeneratePodcastRequest,
    ) -> Result<PodcastAssetsResponse, PodkasterApiError> {
        self.inner.generate_podcast(&request).await
    }

    pub async fn podcast_summary(
        &self,
        arxiv_id: &str,
    ) -> Result<serde_json::Value, PodkasterApiError> {
        self.inner.podcast_summary(arxiv_id).await
    }

    pub async fn podcast_thumbnail(
        &self,
        arxiv_id: &str,
    ) -> Result<serde_json::Value, PodkasterApiError> {
        self.inner.podcast_thumbnail(arxiv_id).await
    }

    pub async fn podcast_transcript(
        &self,
        arxiv_id: &str,
    ) -> Result<serde_json::Value, PodkasterApiError> {
        self.inner.podcast_transcript(arxiv_id).await
    }

    pub async fn dev_seed_popular(
        &self,
        field: &str,
        limit: u32,
    ) -> Result<serde_json::Value, PodkasterApiError> {
        self.inner.dev_seed_popular(field, limit).await
    }

    pub async fn recommendations_feed(&self, limit: u32) -> Result<RecommendationsFeed, PodkasterApiError> {
        match self.health().await {
            Ok(health) => {
                if health.status != "ok" {
                    return Ok(RecommendationsFeed {
                        status: "offline".to_string(),
                        items: vec![],
                        total_count: 0,
                        message: Some("API is not healthy.".to_string()),
                        api_online: true,
                        redis_ok: health.redis,
                    });
                }
                if !health.redis {
                    return Ok(RecommendationsFeed {
                        status: "offline".to_string(),
                        items: vec![],
                        total_count: 0,
                        message: Some(
                            "Redis cache unavailable (503). Start Docker services.".to_string(),
                        ),
                        api_online: true,
                        redis_ok: false,
                    });
                }

                let popular = self.popular_field(FEED_FIELD, limit).await?;
                let items: Vec<FeedItemDto> = popular
                    .papers
                    .into_iter()
                    .map(|entry| entry_to_feed_item(entry))
                    .collect();
                let total = items.len();

                Ok(RecommendationsFeed {
                    status: if items.is_empty() {
                        "empty".to_string()
                    } else {
                        "ready".to_string()
                    },
                    total_count: total,
                    message: if items.is_empty() {
                        Some(
                            "No popular AI papers for today. In DEV_MODE, use Seed then Refresh."
                                .to_string(),
                        )
                    } else {
                        None
                    },
                    api_online: true,
                    redis_ok: true,
                    items,
                })
            }
            Err(e) => {
                if matches!(e, PodkasterApiError::Network(_)) {
                    Ok(RecommendationsFeed {
                        status: "offline".to_string(),
                        items: vec![],
                        total_count: 0,
                        message: Some(
                            format!(
                                "Cannot reach Podkaster API at {}. Check the Hostinger VPS is running.",
                                super::DEFAULT_API_BASE
                            ),
                        ),
                        api_online: false,
                        redis_ok: false,
                    })
                } else {
                    Err(e)
                }
            }
        }
    }
}

fn entry_to_feed_item(entry: super::types::PopularPaperEntry) -> FeedItemDto {
    let summary = &entry.paper.summary;
    let abstract_snippet = if summary.chars().count() > 160 {
        format!("{}…", summary.chars().take(160).collect::<String>())
    } else {
        summary.clone()
    };

    FeedItemDto {
        arxiv_id: entry.paper.arxiv_id,
        title: entry.paper.title,
        abstract_snippet,
        authors: entry.paper.authors.into_iter().map(|a| a.name).collect(),
        major_category: field_label(&entry.field),
        podcast_score: entry.popularity_score,
        abs_url: entry.paper.entry_url,
        field: entry.field,
        rank: entry.rank,
    }
}

fn field_label(field: &str) -> String {
    match field {
        "physics" => "Physics",
        "math" => "Math",
        "biology" => "Biology",
        "chemistry" => "Chemistry",
        "computer_science" => "Computer Science",
        "ai" => "AI",
        "statistics" => "Statistics",
        "robotics" => "Robotics",
        other => other,
    }
    .to_string()
}

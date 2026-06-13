mod client;
mod error;
mod service;
mod types;

/// Hostinger VPS — Podkaster FastAPI (port 9473). Override with `PODKASTER_API_URL` in `.env`.
pub const DEFAULT_API_BASE: &str = "http://2.24.210.96:9473";

pub use error::{InvokeError, PodkasterApiError};
pub use service::{PodkasterApiService, FEED_FIELD, FEED_LIMIT};
pub use types::{
    AnalyzeRequest, AnalyzeResponse, ExtractPdfRequest, ExtractPdfResponse, FeedItemDto,
    FieldsResponse, GeneratePodcastRequest, HealthResponse, PaperMetadata,
    PodcastAssetsResponse, PopularPapersResponse, RecommendationsFeed, SearchPapersResponse,
};

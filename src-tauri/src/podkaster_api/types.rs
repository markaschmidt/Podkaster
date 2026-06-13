use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub redis: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldsResponse {
    pub fields: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaperAuthor {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaperMetadata {
    pub arxiv_id: String,
    pub title: String,
    pub authors: Vec<PaperAuthor>,
    pub summary: String,
    pub published: String,
    pub updated: String,
    pub categories: Vec<String>,
    pub pdf_url: String,
    pub entry_url: String,
}

/// GET /papers/{field}/{arxiv_id} — API wraps metadata in `{ field, paper }`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaperGetResponse {
    pub field: String,
    pub paper: PaperMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PopularPaperEntry {
    pub rank: u32,
    pub popularity_score: f64,
    pub field: String,
    pub paper: PaperMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PopularPapersResponse {
    pub date: String,
    pub field: Option<String>,
    pub total: u32,
    pub cached: bool,
    pub papers: Vec<PopularPaperEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchPapersResponse {
    pub field: String,
    pub query: String,
    pub total: u32,
    pub papers: Vec<PaperMetadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractPdfRequest {
    pub arxiv_id: String,
    #[serde(default = "default_pdf_method")]
    pub method: String,
    #[serde(default = "default_true")]
    pub include_metadata: bool,
}

fn default_pdf_method() -> String {
    "markdown".to_string()
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractPdfResponse {
    pub arxiv_id: String,
    pub method: String,
    pub content: String,
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyzeRequest {
    pub arxiv_id: String,
    pub prompt: String,
    #[serde(default)]
    pub task: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyzeResponse {
    pub arxiv_id: String,
    pub result: String,
    pub model: Option<String>,
    pub grounded: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratePodcastRequest {
    pub arxiv_id: String,
    pub thumbnail_style: Option<String>,
    #[serde(default)]
    pub skip_thumbnail: bool,
    #[serde(default)]
    pub skip_transcript: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PodcastSummary {
    pub text: String,
    pub model: String,
    pub grounded: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PodcastThumbnail {
    pub image_url: String,
    pub aspect_ratio: String,
    pub style: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptSegment {
    pub index: u32,
    pub text: String,
    pub estimated_duration_seconds: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PodcastTranscript {
    pub full_text: String,
    pub segments: Vec<TranscriptSegment>,
    pub word_count: u32,
    pub estimated_duration_seconds: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineStep {
    pub step: String,
    pub status: String,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PodcastAssetsResponse {
    pub arxiv_id: String,
    pub generated_at: String,
    pub paper: PaperMetadata,
    pub summary: PodcastSummary,
    pub thumbnail: Option<PodcastThumbnail>,
    pub transcript: Option<PodcastTranscript>,
    pub pipeline_steps: Vec<PipelineStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendationsFeed {
    pub status: String,
    pub items: Vec<FeedItemDto>,
    pub total_count: usize,
    pub message: Option<String>,
    pub api_online: bool,
    pub redis_ok: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedItemDto {
    pub arxiv_id: String,
    pub title: String,
    pub abstract_snippet: String,
    pub authors: Vec<String>,
    pub major_category: String,
    pub podcast_score: f64,
    pub abs_url: String,
    pub field: String,
    pub rank: u32,
}

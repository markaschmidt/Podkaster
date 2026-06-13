use crate::podkaster_api::{
    AnalyzeRequest, ExtractPdfRequest, GeneratePodcastRequest, PodkasterApiError,
    PodkasterApiService,
};

fn map_err(e: PodkasterApiError) -> String {
    e.into_invoke_string()
}

#[derive(serde::Deserialize)]
pub struct LimitQuery {
    #[serde(default = "default_limit")]
    pub limit: u32,
}

fn default_limit() -> u32 {
    20
}

#[derive(serde::Deserialize)]
pub struct FieldLimitQuery {
    pub field: String,
    #[serde(default = "default_limit")]
    pub limit: u32,
}

#[derive(serde::Deserialize)]
pub struct SearchQuery {
    pub field: String,
    pub q: String,
    #[serde(default = "default_search_limit")]
    pub max_results: u32,
}

fn default_search_limit() -> u32 {
    10
}

#[derive(serde::Deserialize)]
pub struct PaperQuery {
    pub field: String,
    pub arxiv_id: String,
}

#[tauri::command]
pub async fn api_health() -> Result<crate::podkaster_api::HealthResponse, String> {
    PodkasterApiService::global()
        .map_err(map_err)?
        .health()
        .await
        .map_err(map_err)
}

#[tauri::command]
pub async fn api_papers_fields() -> Result<crate::podkaster_api::FieldsResponse, String> {
    PodkasterApiService::global()
        .map_err(map_err)?
        .list_fields()
        .await
        .map_err(map_err)
}

#[tauri::command]
pub async fn api_papers_popular(query: LimitQuery) -> Result<crate::podkaster_api::PopularPapersResponse, String> {
    PodkasterApiService::global()
        .map_err(map_err)?
        .popular(query.limit)
        .await
        .map_err(map_err)
}

#[tauri::command]
pub async fn api_papers_field_popular(
    query: FieldLimitQuery,
) -> Result<crate::podkaster_api::PopularPapersResponse, String> {
    PodkasterApiService::global()
        .map_err(map_err)?
        .popular_field(&query.field, query.limit)
        .await
        .map_err(map_err)
}

#[tauri::command]
pub async fn api_papers_search(
    query: SearchQuery,
) -> Result<crate::podkaster_api::SearchPapersResponse, String> {
    PodkasterApiService::global()
        .map_err(map_err)?
        .search(&query.field, &query.q, query.max_results)
        .await
        .map_err(map_err)
}

#[tauri::command]
pub async fn api_papers_get(query: PaperQuery) -> Result<crate::podkaster_api::PaperMetadata, String> {
    PodkasterApiService::global()
        .map_err(map_err)?
        .get_paper(&query.field, &query.arxiv_id)
        .await
        .map_err(map_err)
}

#[tauri::command]
pub async fn api_papers_extract_pdf(
    request: ExtractPdfRequest,
) -> Result<crate::podkaster_api::ExtractPdfResponse, String> {
    PodkasterApiService::global()
        .map_err(map_err)?
        .extract_pdf(request)
        .await
        .map_err(map_err)
}

#[tauri::command]
pub async fn api_papers_analyze(request: AnalyzeRequest) -> Result<crate::podkaster_api::AnalyzeResponse, String> {
    PodkasterApiService::global()
        .map_err(map_err)?
        .analyze(request)
        .await
        .map_err(map_err)
}

#[tauri::command]
pub async fn api_podcast_generate(
    request: GeneratePodcastRequest,
) -> Result<crate::podkaster_api::PodcastAssetsResponse, String> {
    PodkasterApiService::global()
        .map_err(map_err)?
        .generate_podcast(request)
        .await
        .map_err(map_err)
}

#[tauri::command]
pub async fn api_podcast_summary(arxiv_id: String) -> Result<serde_json::Value, String> {
    PodkasterApiService::global()
        .map_err(map_err)?
        .podcast_summary(&arxiv_id)
        .await
        .map_err(map_err)
}

#[tauri::command]
pub async fn api_podcast_thumbnail(arxiv_id: String) -> Result<serde_json::Value, String> {
    PodkasterApiService::global()
        .map_err(map_err)?
        .podcast_thumbnail(&arxiv_id)
        .await
        .map_err(map_err)
}

#[tauri::command]
pub async fn api_podcast_transcript(arxiv_id: String) -> Result<serde_json::Value, String> {
    PodkasterApiService::global()
        .map_err(map_err)?
        .podcast_transcript(&arxiv_id)
        .await
        .map_err(map_err)
}

#[tauri::command]
pub async fn api_recommendations_feed(
    limit: Option<u32>,
) -> Result<crate::podkaster_api::RecommendationsFeed, String> {
    PodkasterApiService::global()
        .map_err(map_err)?
        .recommendations_feed(limit.unwrap_or(50))
        .await
        .map_err(map_err)
}

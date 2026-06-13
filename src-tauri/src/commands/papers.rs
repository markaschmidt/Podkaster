use crate::config;
use crate::papers::{FeedItem, FeedStatus, RecommendationsFeed};
use crate::podkaster_api::{PodkasterApiError, PodkasterApiService, FEED_FIELD, FEED_LIMIT};

fn map_err(e: PodkasterApiError) -> String {
    e.into_invoke_string()
}

#[tauri::command]
pub fn app_is_dev_mode() -> bool {
    config::is_dev_mode()
}

#[tauri::command]
pub async fn papers_get_feed(limit: Option<u32>) -> Result<RecommendationsFeed, String> {
    fetch_feed_from_api(limit.unwrap_or(FEED_LIMIT)).await
}

#[tauri::command]
pub async fn papers_refresh_feed(_per_category: Option<u32>) -> Result<RecommendationsFeed, String> {
    fetch_feed_from_api(FEED_LIMIT).await
}

#[tauri::command]
pub async fn papers_dev_seed_popular(
    field: Option<String>,
    limit: Option<u32>,
) -> Result<RecommendationsFeed, String> {
    if !config::is_dev_mode() {
        return Err("Dev seed is only available when DEV_MODE=true in .env".to_string());
    }
    let api = PodkasterApiService::global().map_err(map_err)?;
    let field = field.as_deref().unwrap_or(FEED_FIELD);
    let limit = limit.unwrap_or(FEED_LIMIT);
    api.dev_seed_popular(field, limit).await.map_err(map_err)?;
    fetch_feed_from_api(limit).await
}
async fn fetch_feed_from_api(limit: u32) -> Result<RecommendationsFeed, String> {
    let api = PodkasterApiService::global().map_err(map_err)?;
    let feed = api.recommendations_feed(limit).await.map_err(map_err)?;

    let status = match feed.status.as_str() {
        "ready" => FeedStatus::Ready,
        "offline" => FeedStatus::Offline,
        _ => FeedStatus::Empty,
    };

    Ok(RecommendationsFeed {
        status,
        items: feed
            .items
            .into_iter()
            .map(|i| FeedItem {
                arxiv_id: i.arxiv_id,
                title: i.title,
                abstract_snippet: i.abstract_snippet,
                authors: i.authors,
                major_category: i.major_category,
                podcast_score: i.podcast_score,
                abs_url: i.abs_url,
                field: Some(i.field),
                rank: Some(i.rank),
            })
            .collect(),
        total_count: feed.total_count,
        message: feed.message,
    })
}

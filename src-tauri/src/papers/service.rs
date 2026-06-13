use std::sync::{Arc, Mutex, OnceLock};

use serde::{Deserialize, Serialize};
use tauri::Manager;

use super::db::{score_podcast_fit, PapersDatabase, StoredPaper};
use super::error::PapersError;
use crate::arxiv::ArxivService;

static PAPERS_SINGLETON: OnceLock<Arc<PapersService>> = OnceLock::new();

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeedStatus {
    Empty,
    Offline,
    Ready,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedItem {
    pub arxiv_id: String,
    pub title: String,
    pub abstract_snippet: String,
    pub authors: Vec<String>,
    pub major_category: String,
    pub podcast_score: f64,
    pub abs_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendationsFeed {
    pub status: FeedStatus,
    pub items: Vec<FeedItem>,
    pub total_count: usize,
    pub message: Option<String>,
}

#[derive(Clone)]
pub struct PapersService {
    db: Arc<Mutex<PapersDatabase>>,
}

impl PapersService {
    pub fn init_global(app: &tauri::App) -> Result<Arc<Self>, PapersError> {
        if let Some(existing) = PAPERS_SINGLETON.get() {
            return Ok(existing.clone());
        }

        let data_dir = app
            .path()
            .app_data_dir()
            .map_err(|e| PapersError::Other(e.to_string()))?;
        let db_path = data_dir.join("papers.db");
        let db = PapersDatabase::open(&db_path)?;
        let service = Arc::new(Self {
            db: Arc::new(Mutex::new(db)),
        });
        let _ = PAPERS_SINGLETON.set(service.clone());
        Ok(PAPERS_SINGLETON.get().unwrap().clone())
    }

    pub fn global() -> Result<Arc<Self>, PapersError> {
        PAPERS_SINGLETON
            .get()
            .cloned()
            .ok_or(PapersError::NotInitialized)
    }

    pub fn get_feed(&self, limit: usize) -> Result<RecommendationsFeed, PapersError> {
        let db = self.db.lock().map_err(|e| PapersError::Other(e.to_string()))?;
        let total = db.count()?;
        if total == 0 {
            let offline = db.get_meta("last_fetch_status")? == Some("offline".to_string());
            return Ok(RecommendationsFeed {
                status: if offline {
                    FeedStatus::Offline
                } else {
                    FeedStatus::Empty
                },
                items: vec![],
                total_count: 0,
                message: if offline {
                    Some("Cannot reach arXiv. Check your connection.".to_string())
                } else {
                    Some("No recommendations yet. Refresh to fetch recent papers.".to_string())
                },
            });
        }

        let papers = db.list_recommendations(limit)?;
        Ok(RecommendationsFeed {
            status: FeedStatus::Ready,
            items: papers.into_iter().map(to_feed_item).collect(),
            total_count: total,
            message: None,
        })
    }

    pub async fn refresh_feed(&self, per_category: u32) -> Result<RecommendationsFeed, PapersError> {
        let arxiv = ArxivService::global().map_err(|e| PapersError::Other(e.to_string()))?;

        match arxiv.fetch_recent_by_categories(per_category).await {
            Ok(papers) => {
                let db = self.db.lock().map_err(|e| PapersError::Other(e.to_string()))?;
                for paper in &papers {
                    let score = score_podcast_fit(paper);
                    db.upsert_paper(paper, score)?;
                }
                db.set_meta("last_fetch_status", "ok")?;
                drop(db);
                self.get_feed(200)
            }
            Err(_) => {
                let db = self.db.lock().map_err(|e| PapersError::Other(e.to_string()))?;
                db.set_meta("last_fetch_status", "offline")?;
                drop(db);
                self.get_feed(200)
            }
        }
    }
}

fn to_feed_item(p: StoredPaper) -> FeedItem {
    let snippet: String = p.abstract_text.chars().take(160).collect();
    let abstract_snippet = if p.abstract_text.len() > 160 {
        format!("{snippet}…")
    } else {
        snippet
    };

    FeedItem {
        arxiv_id: p.arxiv_id,
        title: p.title,
        abstract_snippet,
        authors: p.authors,
        major_category: p.major_category,
        podcast_score: p.podcast_score,
        abs_url: p.abs_url,
        field: None,
        rank: None,
    }
}

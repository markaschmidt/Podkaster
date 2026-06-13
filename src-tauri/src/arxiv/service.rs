use std::sync::{Arc, OnceLock};

use super::categories::all_category_queries;
use super::client::{ArxivHttpClient, ArxivPaper};
use super::error::ArxivError;

static ARXIV_SINGLETON: OnceLock<Arc<ArxivService>> = OnceLock::new();

#[derive(Clone)]
pub struct ArxivService {
    client: Arc<ArxivHttpClient>,
}

impl ArxivService {
    pub fn init_global() -> Result<Arc<Self>, ArxivError> {
        if let Some(existing) = ARXIV_SINGLETON.get() {
            return Ok(existing.clone());
        }
        let service = Arc::new(Self {
            client: Arc::new(ArxivHttpClient::new()?),
        });
        let _ = ARXIV_SINGLETON.set(service.clone());
        Ok(ARXIV_SINGLETON.get().unwrap().clone())
    }

    pub fn global() -> Result<Arc<Self>, ArxivError> {
        ARXIV_SINGLETON
            .get()
            .cloned()
            .ok_or(ArxivError::NotInitialized)
    }

    pub async fn fetch_recent_by_categories(
        &self,
        per_category: u32,
    ) -> Result<Vec<ArxivPaper>, ArxivError> {
        let mut all = Vec::new();
        for query in all_category_queries() {
            let batch = self
                .client
                .search(query.search_query, query.major_category, per_category)
                .await?;
            all.extend(batch);
        }
        Ok(all)
    }

    pub async fn search(
        &self,
        search_query: &str,
        major_category: &str,
        max_results: u32,
    ) -> Result<Vec<ArxivPaper>, ArxivError> {
        self.client
            .search(search_query, major_category, max_results)
            .await
    }
}

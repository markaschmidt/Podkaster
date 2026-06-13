use std::path::Path;

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

use super::error::PapersError;
use crate::arxiv::ArxivPaper;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredPaper {
    pub arxiv_id: String,
    pub title: String,
    pub abstract_text: String,
    pub authors: Vec<String>,
    pub categories: Vec<String>,
    pub major_category: String,
    pub published: String,
    pub pdf_url: String,
    pub abs_url: String,
    pub podcast_score: f64,
}

pub struct PapersDatabase {
    conn: Connection,
}

impl PapersDatabase {
    pub fn open(path: &Path) -> Result<Self, PapersError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| PapersError::Database(e.to_string()))?;
        }
        let conn = Connection::open(path).map_err(|e| PapersError::Database(e.to_string()))?;
        let db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&self) -> Result<(), PapersError> {
        self.conn
            .execute_batch(
                r#"
                CREATE TABLE IF NOT EXISTS papers (
                    arxiv_id TEXT PRIMARY KEY,
                    title TEXT NOT NULL,
                    abstract_text TEXT NOT NULL,
                    authors_json TEXT NOT NULL,
                    categories_json TEXT NOT NULL,
                    major_category TEXT NOT NULL,
                    published TEXT NOT NULL,
                    pdf_url TEXT NOT NULL,
                    abs_url TEXT NOT NULL,
                    podcast_score REAL NOT NULL,
                    updated_at INTEGER NOT NULL
                );
                CREATE INDEX IF NOT EXISTS idx_papers_category_score
                    ON papers (major_category, podcast_score DESC);
                CREATE TABLE IF NOT EXISTS feed_meta (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                );
                "#,
            )
            .map_err(|e| PapersError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn upsert_paper(&self, paper: &ArxivPaper, score: f64) -> Result<(), PapersError> {
        let authors_json =
            serde_json::to_string(&paper.authors).map_err(|e| PapersError::Other(e.to_string()))?;
        let categories_json = serde_json::to_string(&paper.categories)
            .map_err(|e| PapersError::Other(e.to_string()))?;
        let now = chrono::Utc::now().timestamp();

        self.conn
            .execute(
                r#"
                INSERT INTO papers (
                    arxiv_id, title, abstract_text, authors_json, categories_json,
                    major_category, published, pdf_url, abs_url, podcast_score, updated_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
                ON CONFLICT(arxiv_id) DO UPDATE SET
                    title = excluded.title,
                    abstract_text = excluded.abstract_text,
                    authors_json = excluded.authors_json,
                    categories_json = excluded.categories_json,
                    major_category = excluded.major_category,
                    published = excluded.published,
                    pdf_url = excluded.pdf_url,
                    abs_url = excluded.abs_url,
                    podcast_score = excluded.podcast_score,
                    updated_at = excluded.updated_at
                "#,
                params![
                    paper.arxiv_id,
                    paper.title,
                    paper.abstract_text,
                    authors_json,
                    categories_json,
                    paper.major_category,
                    paper.published,
                    paper.pdf_url,
                    paper.abs_url,
                    score,
                    now,
                ],
            )
            .map_err(|e| PapersError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn list_recommendations(&self, limit: usize) -> Result<Vec<StoredPaper>, PapersError> {
        let mut stmt = self
            .conn
            .prepare(
                r#"
                SELECT arxiv_id, title, abstract_text, authors_json, categories_json,
                       major_category, published, pdf_url, abs_url, podcast_score
                FROM papers
                ORDER BY podcast_score DESC, updated_at DESC
                LIMIT ?1
                "#,
            )
            .map_err(|e| PapersError::Database(e.to_string()))?;

        let rows = stmt
            .query_map([limit as i64], |row| {
                let authors_json: String = row.get(3)?;
                let categories_json: String = row.get(4)?;
                Ok(StoredPaper {
                    arxiv_id: row.get(0)?,
                    title: row.get(1)?,
                    abstract_text: row.get(2)?,
                    authors: serde_json::from_str(&authors_json).unwrap_or_default(),
                    categories: serde_json::from_str(&categories_json).unwrap_or_default(),
                    major_category: row.get(5)?,
                    published: row.get(6)?,
                    pdf_url: row.get(7)?,
                    abs_url: row.get(8)?,
                    podcast_score: row.get(9)?,
                })
            })
            .map_err(|e| PapersError::Database(e.to_string()))?;

        let mut papers = Vec::new();
        for row in rows {
            papers.push(row.map_err(|e| PapersError::Database(e.to_string()))?);
        }
        Ok(papers)
    }

    pub fn count(&self) -> Result<usize, PapersError> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM papers", [], |row| row.get(0))
            .map_err(|e| PapersError::Database(e.to_string()))?;
        Ok(count as usize)
    }

    pub fn set_meta(&self, key: &str, value: &str) -> Result<(), PapersError> {
        self.conn
            .execute(
                "INSERT INTO feed_meta (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![key, value],
            )
            .map_err(|e| PapersError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn get_meta(&self, key: &str) -> Result<Option<String>, PapersError> {
        let mut stmt = self
            .conn
            .prepare("SELECT value FROM feed_meta WHERE key = ?1")
            .map_err(|e| PapersError::Database(e.to_string()))?;
        let mut rows = stmt
            .query_map([key], |row| row.get::<_, String>(0))
            .map_err(|e| PapersError::Database(e.to_string()))?;
        if let Some(row) = rows.next() {
            return Ok(Some(row.map_err(|e| PapersError::Database(e.to_string()))?));
        }
        Ok(None)
    }
}

pub fn score_podcast_fit(paper: &ArxivPaper) -> f64 {
    let abstract_len = paper.abstract_text.len();
    let title_len = paper.title.len();

    let mut score = 0.0;

    if (150..3500).contains(&abstract_len) {
        score += 40.0;
    } else if abstract_len > 80 {
        score += 15.0;
    }

    if (12..180).contains(&title_len) {
        score += 20.0;
    }

    let lower = paper.abstract_text.to_lowercase();
    for hook in ["we introduce", "we show", "we propose", "survey", "review"] {
        if lower.contains(hook) {
            score += 8.0;
            break;
        }
    }

    if !paper.authors.is_empty() {
        score += 5.0;
    }

    score
}

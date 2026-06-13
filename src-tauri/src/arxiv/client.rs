use std::sync::Mutex;
use std::time::{Duration, Instant};

use quick_xml::events::Event;
use quick_xml::Reader;
use serde::{Deserialize, Serialize};

use super::error::ArxivError;

const API_BASE: &str = "https://export.arxiv.org/api/query";
const MIN_INTERVAL: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArxivPaper {
    pub arxiv_id: String,
    pub title: String,
    pub abstract_text: String,
    pub authors: Vec<String>,
    pub categories: Vec<String>,
    pub major_category: String,
    pub published: String,
    pub pdf_url: String,
    pub abs_url: String,
}

pub struct ArxivHttpClient {
    http: reqwest::Client,
    last_request: Mutex<Option<Instant>>,
}

impl ArxivHttpClient {
    pub fn new() -> Result<Self, ArxivError> {
        Ok(Self {
            http: reqwest::Client::builder()
                .user_agent("Podkaster/0.1 (arxiv-api)")
                .timeout(Duration::from_secs(45))
                .build()?,
            last_request: Mutex::new(None),
        })
    }

    fn throttle(&self) {
        let mut guard = self.last_request.lock().unwrap();
        if let Some(last) = *guard {
            let elapsed = last.elapsed();
            if elapsed < MIN_INTERVAL {
                std::thread::sleep(MIN_INTERVAL - elapsed);
            }
        }
        *guard = Some(Instant::now());
    }

    pub async fn search(
        &self,
        search_query: &str,
        major_category: &str,
        max_results: u32,
    ) -> Result<Vec<ArxivPaper>, ArxivError> {
        self.throttle();

        let url = format!(
            "{API_BASE}?search_query={}&start=0&max_results={max_results}&sortBy=submittedDate&sortOrder=descending",
            urlencoding::encode(search_query)
        );

        let response = self.http.get(&url).send().await?;
        let status = response.status();
        let body = response.text().await?;

        if !status.is_success() {
            return Err(ArxivError::Api {
                status: status.as_u16(),
                message: body,
            });
        }

        parse_atom_feed(&body, major_category)
    }
}

fn parse_atom_feed(xml: &str, major_category: &str) -> Result<Vec<ArxivPaper>, ArxivError> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut papers = Vec::new();
    let mut buf = Vec::new();

    let mut in_entry = false;
    let mut current_id = String::new();
    let mut current_title = String::new();
    let mut current_summary = String::new();
    let mut current_published = String::new();
    let mut current_authors: Vec<String> = Vec::new();
    let mut current_categories: Vec<String> = Vec::new();
    let mut current_field = String::new();
    let mut in_author = false;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if name == "entry" {
                    in_entry = true;
                    current_id.clear();
                    current_title.clear();
                    current_summary.clear();
                    current_published.clear();
                    current_authors.clear();
                    current_categories.clear();
                } else if in_entry && name == "author" {
                    in_author = true;
                }
                current_field = name;
            }
            Ok(Event::Text(t)) => {
                if !in_entry {
                    continue;
                }
                let text = t.unescape().unwrap_or_default().to_string();
                match current_field.as_str() {
                    "id" if current_id.is_empty() => current_id = text,
                    "title" if current_title.is_empty() => current_title = text,
                    "summary" if current_summary.is_empty() => current_summary = text,
                    "published" if current_published.is_empty() => current_published = text,
                    "name" if in_author => current_authors.push(text),
                    _ => {}
                }
            }
            Ok(Event::Empty(e)) => {
                if in_entry {
                    let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                    if name == "category" {
                        for attr in e.attributes().flatten() {
                            if attr.key.as_ref() == b"term" {
                                if let Ok(term) = attr.unescape_value() {
                                    current_categories.push(term.into_owned());
                                }
                            }
                        }
                    }
                }
            }
            Ok(Event::End(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if name == "author" {
                    in_author = false;
                } else if name == "entry" {
                    if let Some(paper) = paper_from_entry(
                        &current_id,
                        &current_title,
                        &current_summary,
                        &current_published,
                        &current_authors,
                        &current_categories,
                        major_category,
                    ) {
                        papers.push(paper);
                    }
                    in_entry = false;
                }
                current_field.clear();
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(ArxivError::Parse(e.to_string())),
            _ => {}
        }
        buf.clear();
    }

    Ok(papers)
}

fn paper_from_entry(
    id_url: &str,
    title: &str,
    summary: &str,
    published: &str,
    authors: &[String],
    categories: &[String],
    major_category: &str,
) -> Option<ArxivPaper> {
    let arxiv_id = id_url
        .rsplit('/')
        .next()
        .unwrap_or(id_url)
        .replace("http://arxiv.org/abs/", "")
        .replace("https://arxiv.org/abs/", "");

    if arxiv_id.is_empty() {
        return None;
    }

    let clean_id = arxiv_id.split('v').next().unwrap_or(&arxiv_id).to_string();

    Some(ArxivPaper {
        arxiv_id: clean_id.clone(),
        title: normalize_ws(title),
        abstract_text: normalize_ws(summary),
        authors: authors.to_vec(),
        categories: categories.to_vec(),
        major_category: major_category.to_string(),
        published: published.to_string(),
        pdf_url: format!("https://arxiv.org/pdf/{clean_id}.pdf"),
        abs_url: format!("https://arxiv.org/abs/{clean_id}"),
    })
}

fn normalize_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

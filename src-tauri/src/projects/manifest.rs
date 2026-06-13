use serde::{Deserialize, Serialize};

pub const MANIFEST_FILE: &str = "project.podkast.json";
pub const MANIFEST_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectManifest {
    pub version: u32,
    pub id: String,
    /// Display title for the project.
    #[serde(alias = "name")]
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub papers: Vec<ProjectPaperRef>,
    pub assets: ProjectAssets,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectPaperRef {
    pub arxiv_id: String,
    pub title: String,
    pub abs_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectAssets {
    pub scripts: Vec<AssetRef>,
    pub audio: Vec<AssetRef>,
    pub media: Vec<AssetRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetRef {
    pub id: String,
    pub label: String,
    /// Path relative to project root, e.g. `audio/episode_01.mp3`
    pub path: String,
    pub mime: Option<String>,
    pub bytes: Option<u64>,
}

impl ProjectManifest {
    pub fn new(id: String, title: String, description: Option<String>) -> Self {
        let now = chrono::Utc::now().to_rfc3339();
        Self {
            version: MANIFEST_VERSION,
            id,
            title,
            description,
            created_at: now.clone(),
            updated_at: now,
            papers: Vec::new(),
            assets: ProjectAssets::default(),
        }
    }
}

pub fn project_dirs() -> [&'static str; 6] {
    ["papers", "sources", "scripts", "audio", "media", "renders"]
}

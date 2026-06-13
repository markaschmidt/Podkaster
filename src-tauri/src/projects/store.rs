use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::Manager;

use super::error::ProjectsError;
use super::manifest::{project_dirs, AssetRef, ProjectManifest, MANIFEST_FILE};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSummary {
    pub id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub updated_at: String,
    pub paper_count: usize,
    pub audio_count: usize,
    pub media_count: usize,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectDetail {
    pub summary: ProjectSummary,
    pub manifest: ProjectManifest,
    pub papers: Vec<super::manifest::ProjectPaperRef>,
    pub audio: Vec<AssetRef>,
    pub media: Vec<AssetRef>,
    pub scripts: Vec<AssetRef>,
}

pub struct ProjectsStore {
    root: PathBuf,
}

impl ProjectsStore {
    pub fn new(app: &tauri::App) -> Result<Self, ProjectsError> {
        let data_dir = app
            .path()
            .app_data_dir()
            .map_err(|e| ProjectsError::Other(e.to_string()))?;
        let root = data_dir.join("projects");
        fs::create_dir_all(&root)?;
        Ok(Self { root })
    }

    fn project_path(&self, id: &str) -> PathBuf {
        self.root.join(format!("{id}.podkast"))
    }

    pub fn list_summaries(&self) -> Result<Vec<ProjectSummary>, ProjectsError> {
        let mut out = Vec::new();
        if !self.root.exists() {
            return Ok(out);
        }

        for entry in fs::read_dir(&self.root)? {
            let entry = entry?;
            let path = entry.path();
            if !path.is_dir() || !path.extension().map(|e| e == "podkast").unwrap_or(false) {
                continue;
            }
            if let Ok(summary) = self.summary_from_dir(&path) {
                out.push(summary);
            }
        }

        out.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        Ok(out)
    }

    fn summary_from_dir(&self, path: &Path) -> Result<ProjectSummary, ProjectsError> {
        let manifest_path = path.join(MANIFEST_FILE);
        let data = fs::read_to_string(&manifest_path)?;
        let manifest: ProjectManifest = serde_json::from_str(&data)?;
        Ok(ProjectSummary {
            id: manifest.id.clone(),
            title: manifest.title.clone(),
            description: manifest.description.clone(),
            updated_at: manifest.updated_at.clone(),
            paper_count: manifest.papers.len(),
            audio_count: manifest.assets.audio.len(),
            media_count: manifest.assets.media.len(),
            path: path.to_string_lossy().to_string(),
        })
    }

    pub fn open(&self, id: &str) -> Result<ProjectDetail, ProjectsError> {
        let path = self.project_path(id);
        if !path.exists() {
            return Err(ProjectsError::NotFound(id.to_string()));
        }
        let summary = self.summary_from_dir(&path)?;
        let manifest_path = path.join(MANIFEST_FILE);
        let data = fs::read_to_string(&manifest_path)?;
        let manifest: ProjectManifest = serde_json::from_str(&data)?;

        Ok(ProjectDetail {
            papers: manifest.papers.clone(),
            audio: manifest.assets.audio.clone(),
            media: manifest.assets.media.clone(),
            scripts: manifest.assets.scripts.clone(),
            summary,
            manifest,
        })
    }

    pub fn create(
        &self,
        title: &str,
        description: Option<&str>,
    ) -> Result<ProjectSummary, ProjectsError> {
        let id = uuid::Uuid::new_v4().to_string();
        let path = self.project_path(&id);
        fs::create_dir_all(&path)?;

        for dir in project_dirs() {
            fs::create_dir_all(path.join(dir))?;
        }
        fs::create_dir_all(path.join(".cache"))?;

        let description = description
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string());

        let manifest = ProjectManifest::new(id.clone(), title.trim().to_string(), description);
        self.write_manifest(&path, &manifest)?;

        self.summary_from_dir(&path)
    }

    pub fn register_asset(
        &self,
        id: &str,
        kind: &str,
        label: &str,
        relative_path: &str,
        mime: Option<String>,
    ) -> Result<ProjectDetail, ProjectsError> {
        let path = self.project_path(id);
        let manifest_path = path.join(MANIFEST_FILE);
        let mut manifest: ProjectManifest =
            serde_json::from_str(&fs::read_to_string(&manifest_path)?)?;

        let full = path.join(relative_path);
        let bytes = fs::metadata(&full).ok().map(|m| m.len());
        let asset = AssetRef {
            id: uuid::Uuid::new_v4().to_string(),
            label: label.to_string(),
            path: relative_path.to_string(),
            mime,
            bytes,
        };

        match kind {
            "audio" => manifest.assets.audio.push(asset),
            "media" => manifest.assets.media.push(asset),
            "scripts" => manifest.assets.scripts.push(asset),
            _ => return Err(ProjectsError::Other(format!("unknown asset kind: {kind}"))),
        }

        manifest.updated_at = chrono::Utc::now().to_rfc3339();
        self.write_manifest(&path, &manifest)?;
        self.open(id)
    }

    pub fn add_paper(
        &self,
        id: &str,
        arxiv_id: &str,
        title: &str,
        abs_url: &str,
    ) -> Result<ProjectDetail, ProjectsError> {
        let path = self.project_path(id);
        let manifest_path = path.join(MANIFEST_FILE);
        let mut manifest: ProjectManifest =
            serde_json::from_str(&fs::read_to_string(&manifest_path)?)?;

        if !manifest.papers.iter().any(|p| p.arxiv_id == arxiv_id) {
            manifest.papers.push(super::manifest::ProjectPaperRef {
                arxiv_id: arxiv_id.to_string(),
                title: title.to_string(),
                abs_url: abs_url.to_string(),
            });
            let paper_meta = serde_json::json!({
                "arxiv_id": arxiv_id,
                "title": title,
                "abs_url": abs_url,
            });
            let paper_path = path.join("papers").join(format!("{arxiv_id}.json"));
            fs::write(&paper_path, paper_meta.to_string())?;
        }

        manifest.updated_at = chrono::Utc::now().to_rfc3339();
        self.write_manifest(&path, &manifest)?;
        self.open(id)
    }

    pub fn resolve_asset_path(&self, project_id: &str, relative_path: &str) -> Result<PathBuf, ProjectsError> {
        let path = self.project_path(project_id).join(relative_path);
        if !path.exists() {
            return Err(ProjectsError::NotFound(relative_path.to_string()));
        }
        Ok(path)
    }

    fn write_manifest(&self, path: &Path, manifest: &ProjectManifest) -> Result<(), ProjectsError> {
        let manifest_path = path.join(MANIFEST_FILE);
        let json = serde_json::to_string_pretty(manifest)?;
        fs::write(manifest_path, json)?;
        Ok(())
    }
}

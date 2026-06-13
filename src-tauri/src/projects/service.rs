use std::sync::{Arc, OnceLock};

use super::error::ProjectsError;
use super::store::{ProjectDetail, ProjectSummary, ProjectsStore};

static PROJECTS_SINGLETON: OnceLock<Arc<ProjectsService>> = OnceLock::new();

#[derive(Clone)]
pub struct ProjectsService {
    store: Arc<ProjectsStore>,
}

impl ProjectsService {
    pub fn init_global(app: &tauri::App) -> Result<Arc<Self>, ProjectsError> {
        if let Some(existing) = PROJECTS_SINGLETON.get() {
            return Ok(existing.clone());
        }
        let store = ProjectsStore::new(app)?;
        let service = Arc::new(Self {
            store: Arc::new(store),
        });
        let _ = PROJECTS_SINGLETON.set(service.clone());
        Ok(PROJECTS_SINGLETON.get().unwrap().clone())
    }

    pub fn global() -> Result<Arc<Self>, ProjectsError> {
        PROJECTS_SINGLETON
            .get()
            .cloned()
            .ok_or(ProjectsError::NotInitialized)
    }

    pub fn list(&self) -> Result<Vec<ProjectSummary>, ProjectsError> {
        self.store.list_summaries()
    }

    pub fn open(&self, id: &str) -> Result<ProjectDetail, ProjectsError> {
        self.store.open(id)
    }

    pub fn create(
        &self,
        title: &str,
        description: Option<&str>,
    ) -> Result<ProjectSummary, ProjectsError> {
        self.store.create(title, description)
    }

    pub fn add_paper(
        &self,
        id: &str,
        arxiv_id: &str,
        title: &str,
        abs_url: &str,
    ) -> Result<ProjectDetail, ProjectsError> {
        self.store.add_paper(id, arxiv_id, title, abs_url)
    }

    pub fn asset_absolute_path(
        &self,
        project_id: &str,
        relative_path: &str,
    ) -> Result<String, ProjectsError> {
        Ok(self
            .store
            .resolve_asset_path(project_id, relative_path)?
            .to_string_lossy()
            .to_string())
    }
}

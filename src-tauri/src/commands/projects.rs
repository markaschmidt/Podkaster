use crate::projects::{ProjectDetail, ProjectSummary, ProjectsError, ProjectsService};

fn map_err(e: ProjectsError) -> String {
    e.to_string()
}

#[derive(serde::Deserialize)]
pub struct CreateProjectRequest {
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(serde::Deserialize)]
pub struct ProjectIdRequest {
    pub id: String,
}

#[derive(serde::Deserialize)]
pub struct AddPaperRequest {
    pub project_id: String,
    pub arxiv_id: String,
    pub title: String,
    pub abs_url: String,
}

#[derive(serde::Deserialize)]
pub struct AssetPathRequest {
    pub project_id: String,
    pub relative_path: String,
}

#[tauri::command]
pub fn projects_list() -> Result<Vec<ProjectSummary>, String> {
    ProjectsService::global()
        .map_err(map_err)?
        .list()
        .map_err(map_err)
}

#[tauri::command]
pub fn projects_open(request: ProjectIdRequest) -> Result<ProjectDetail, String> {
    ProjectsService::global()
        .map_err(map_err)?
        .open(&request.id)
        .map_err(map_err)
}

#[tauri::command]
pub fn projects_create(request: CreateProjectRequest) -> Result<ProjectSummary, String> {
    let title = request.title.trim();
    if title.is_empty() {
        return Err("Project title is required".to_string());
    }
    ProjectsService::global()
        .map_err(map_err)?
        .create(title, request.description.as_deref())
        .map_err(map_err)
}

#[tauri::command]
pub fn projects_add_paper(request: AddPaperRequest) -> Result<ProjectDetail, String> {
    ProjectsService::global()
        .map_err(map_err)?
        .add_paper(
            &request.project_id,
            &request.arxiv_id,
            &request.title,
            &request.abs_url,
        )
        .map_err(map_err)
}

#[tauri::command]
pub fn projects_asset_path(request: AssetPathRequest) -> Result<String, String> {
    ProjectsService::global()
        .map_err(map_err)?
        .asset_absolute_path(&request.project_id, &request.relative_path)
        .map_err(map_err)
}

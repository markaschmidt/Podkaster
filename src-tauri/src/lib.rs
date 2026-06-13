mod arxiv;
mod commands;
mod config;
mod papers;
mod podkaster_api;
mod projects;
mod replicate;

use commands::papers::{app_is_dev_mode, papers_dev_seed_popular, papers_get_feed, papers_refresh_feed};
use commands::podkaster_api::{
    api_health, api_papers_analyze, api_papers_extract_pdf, api_papers_field_popular,
    api_papers_fields, api_papers_get, api_papers_popular, api_papers_search,
    api_podcast_generate, api_podcast_summary, api_podcast_thumbnail, api_podcast_transcript,
    api_recommendations_feed,
};
use commands::projects::{
    projects_add_paper, projects_asset_path, projects_create, projects_list, projects_open,
};
use commands::replicate::{
    replicate_run_custom, replicate_run_pipeline, replicate_run_task, replicate_status,
};
use papers::PapersService;
use podkaster_api::PodkasterApiService;
use projects::ProjectsService;
use replicate::ReplicateService;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            config::load_dotenv();
            PodkasterApiService::init_global()
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
            if ReplicateService::is_configured() {
                ReplicateService::init_global()
                    .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
            }
            let _ = arxiv::ArxivService::init_global();
            PapersService::init_global(app)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
            ProjectsService::init_global(app)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            replicate_status,
            replicate_run_task,
            replicate_run_pipeline,
            replicate_run_custom,
            app_is_dev_mode,
            papers_get_feed,
            papers_refresh_feed,
            papers_dev_seed_popular,
            api_health,
            api_papers_fields,
            api_papers_popular,
            api_papers_field_popular,
            api_papers_search,
            api_papers_get,
            api_papers_extract_pdf,
            api_papers_analyze,
            api_podcast_generate,
            api_podcast_summary,
            api_podcast_thumbnail,
            api_podcast_transcript,
            api_recommendations_feed,
            projects_list,
            projects_open,
            projects_create,
            projects_add_paper,
            projects_asset_path,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

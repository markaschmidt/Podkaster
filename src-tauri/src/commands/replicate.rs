use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::replicate::{
    PipelineRunResult, PipelineStep, PodcastTask, ReplicateError, ReplicateService, TaskRunResult,
};

#[derive(Debug, Serialize)]
pub struct ReplicateStatus {
    pub configured: bool,
}

#[derive(Debug, Deserialize)]
pub struct RunTaskRequest {
    pub task: String,
    pub input: Value,
    #[serde(default)]
    pub model: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RunCustomRequest {
    pub model: String,
    pub input: Value,
}

#[derive(Debug, Deserialize)]
pub struct RunPipelineRequest {
    pub steps: Vec<PipelineStep>,
}

fn map_err(err: ReplicateError) -> String {
    err.user_message()
}

#[tauri::command]
pub fn replicate_status() -> ReplicateStatus {
    ReplicateStatus {
        configured: ReplicateService::is_configured(),
    }
}

#[tauri::command]
pub async fn replicate_run_task(request: RunTaskRequest) -> Result<TaskRunResult, String> {
    let task = PodcastTask::parse(&request.task).ok_or_else(|| {
        format!(
            "unknown task '{}'. Expected one of: text_generation, speech_synthesis, transcription, episode_thumbnail, series_banner",
            request.task
        )
    })?;

    let service = ReplicateService::global().map_err(map_err)?;
    service
        .run_task(task, request.input, request.model)
        .await
        .map_err(map_err)
}

#[tauri::command]
pub async fn replicate_run_pipeline(
    request: RunPipelineRequest,
) -> Result<PipelineRunResult, String> {
    let service = ReplicateService::global().map_err(map_err)?;
    service
        .run_pipeline(request.steps)
        .await
        .map_err(map_err)
}

#[tauri::command]
pub async fn replicate_run_custom(request: RunCustomRequest) -> Result<Value, String> {
    let service = ReplicateService::global().map_err(map_err)?;
    let prediction = service
        .run_custom(&request.model, request.input)
        .await
        .map_err(map_err)?;
    Ok(prediction.output.unwrap_or(Value::Null))
}

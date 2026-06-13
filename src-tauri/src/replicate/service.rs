use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::client::{Prediction, ReplicateHttpClient};
use super::error::ReplicateError;
use super::models::{
    build_input_for_task, default_chain_for, ModelSlug, PipelineStep, PodcastTask, TaskModelChain,
};

static REPLICATE_SINGLETON: OnceLock<Arc<ReplicateService>> = OnceLock::new();

/// Application-wide Replicate API gateway (singleton).
#[derive(Clone)]
pub struct ReplicateService {
    inner: Arc<ReplicateHttpClient>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskRunResult {
    pub task: String,
    pub model: String,
    pub prediction_id: String,
    pub output: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineRunResult {
    pub steps: Vec<TaskRunResult>,
}

impl ReplicateService {
    /// Initialize the global singleton. Safe to call once at app startup.
    pub fn init_global() -> Result<Arc<Self>, ReplicateError> {
        if let Some(existing) = REPLICATE_SINGLETON.get() {
            return Ok(existing.clone());
        }

        let service = Arc::new(Self::try_new()?);
        let _ = REPLICATE_SINGLETON.set(service.clone());
        Ok(REPLICATE_SINGLETON.get().unwrap().clone())
    }

    /// Access the singleton after `init_global`.
    pub fn global() -> Result<Arc<Self>, ReplicateError> {
        REPLICATE_SINGLETON
            .get()
            .cloned()
            .ok_or(ReplicateError::NotInitialized)
    }

    fn try_new() -> Result<Self, ReplicateError> {
        load_dotenv();
        let token = read_api_token()?;
        Ok(Self {
            inner: Arc::new(ReplicateHttpClient::new(token)?),
        })
    }

    pub fn is_configured() -> bool {
        load_dotenv();
        read_api_token().is_ok()
    }

    pub async fn run_task(
        &self,
        task: PodcastTask,
        payload: Value,
        model_override: Option<String>,
    ) -> Result<TaskRunResult, ReplicateError> {
        let chain = if let Some(slug) = model_override {
            TaskModelChain {
                primary: ModelSlug::new(slug),
                fallback: None,
            }
        } else {
            default_chain_for(task)
        };

        let input = build_input_for_task(task, &payload).map_err(ReplicateError::Other)?;
        let (model, prediction) = self.run_chain(&chain, input).await?;

        Ok(TaskRunResult {
            task: task.as_str().to_string(),
            model: model.0,
            prediction_id: prediction.id,
            output: prediction.output.unwrap_or(Value::Null),
        })
    }

    pub async fn run_pipeline(
        &self,
        steps: Vec<PipelineStep>,
    ) -> Result<PipelineRunResult, ReplicateError> {
        let mut results = Vec::new();
        let mut context: Value = serde_json::json!({});

        for step in steps {
            let task = PodcastTask::parse(&step.task).ok_or_else(|| {
                ReplicateError::UnknownTask(step.task.clone())
            })?;

            let mut payload = step.input.clone();
            if let Some(obj) = payload.as_object_mut() {
                if !obj.contains_key("prompt") {
                    if let Some(p) = context.get("text").and_then(|v| v.as_str()) {
                        obj.insert("prompt".to_string(), Value::String(p.to_string()));
                    }
                }
                if !obj.contains_key("text") {
                    if let Some(t) = context.get("text").and_then(|v| v.as_str()) {
                        obj.insert("text".to_string(), Value::String(t.to_string()));
                    }
                }
            }

            let result = self
                .run_task(task, payload, step.model.clone())
                .await?;
            context = serde_json::json!({ "output": result.output.clone() });
            if let Some(text) = extract_text(&result.output) {
                context["text"] = Value::String(text);
            }
            results.push(result);
        }

        Ok(PipelineRunResult { steps: results })
    }

    pub async fn run_custom(
        &self,
        model: &str,
        input: Value,
    ) -> Result<Prediction, ReplicateError> {
        self.inner
            .run_model(&ModelSlug::new(model), input)
            .await
    }

    async fn run_chain(
        &self,
        chain: &TaskModelChain,
        input: Value,
    ) -> Result<(ModelSlug, Prediction), ReplicateError> {
        let mut last_err = None;

        for slug in chain.slugs() {
            match self.inner.run_model(slug, input.clone()).await {
                Ok(prediction) => return Ok((slug.clone(), prediction)),
                Err(err) => last_err = Some(err),
            }
        }

        Err(last_err.unwrap_or_else(|| {
            ReplicateError::Other("no models configured for task".to_string())
        }))
    }
}

fn read_api_token() -> Result<String, ReplicateError> {
    if let Ok(token) = std::env::var("replicate_podkaster") {
        if !token.trim().is_empty() {
            return Ok(token.trim().to_string());
        }
    }
    if let Ok(token) = std::env::var("REPLICATE_PODKASTER") {
        if !token.trim().is_empty() {
            return Ok(token.trim().to_string());
        }
    }
    if let Ok(token) = std::env::var("REPLICATE_API_TOKEN") {
        if !token.trim().is_empty() {
            return Ok(token.trim().to_string());
        }
    }
    Err(ReplicateError::MissingToken)
}

fn load_dotenv() {
    for path in dotenv_paths() {
        if path.is_file() {
            let _ = dotenvy::from_path(&path);
        }
    }
}

fn dotenv_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        paths.push(cwd.join(".env"));
        paths.push(cwd.join("..").join(".env"));
    }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    paths.push(manifest.join(".env"));
    paths.push(manifest.join("..").join(".env"));
    paths
}

fn extract_text(output: &Value) -> Option<String> {
    match output {
        Value::String(s) => Some(s.clone()),
        Value::Array(items) => items.first().and_then(|v| v.as_str().map(|s| s.to_string())),
        Value::Object(map) => map
            .get("text")
            .or_else(|| map.get("transcription"))
            .and_then(|v| v.as_str().map(|s| s.to_string())),
        _ => None,
    }
}

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// High-level podcast generation tasks mapped to Replicate models.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PodcastTask {
    /// Generate episode scripts, show notes, or outlines (LLM).
    TextGeneration,
    /// Realistic speech from text (TTS).
    SpeechSynthesis,
    /// Transcribe audio to text (ASR).
    Transcription,
    /// Square-ish episode artwork / thumbnail.
    EpisodeThumbnail,
    /// Wide banner art for a podcast series.
    SeriesBanner,
}

impl PodcastTask {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "text_generation" => Some(Self::TextGeneration),
            "speech_synthesis" => Some(Self::SpeechSynthesis),
            "transcription" => Some(Self::Transcription),
            "episode_thumbnail" => Some(Self::EpisodeThumbnail),
            "series_banner" => Some(Self::SeriesBanner),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::TextGeneration => "text_generation",
            Self::SpeechSynthesis => "speech_synthesis",
            Self::Transcription => "transcription",
            Self::EpisodeThumbnail => "episode_thumbnail",
            Self::SeriesBanner => "series_banner",
        }
    }
}

/// Replicate model slug (`owner/name` or `owner/name:version_hash`).
#[derive(Debug, Clone)]
pub struct ModelSlug(pub String);

impl ModelSlug {
    pub fn new(slug: impl Into<String>) -> Self {
        Self(slug.into())
    }

    pub fn owner_and_name(&self) -> Result<(&str, &str), String> {
        let slug = self.0.split(':').next().unwrap_or(&self.0);
        let (owner, name) = slug
            .split_once('/')
            .ok_or_else(|| format!("expected owner/name, got {}", self.0))?;
        Ok((owner, name))
    }

    pub fn version_field(&self) -> Option<&str> {
        if self.0.contains(':') {
            Some(self.0.as_str())
        } else {
            None
        }
    }
}

/// Primary and optional fallback models per task (use fallback on retriable failures).
#[derive(Debug, Clone)]
pub struct TaskModelChain {
    pub primary: ModelSlug,
    pub fallback: Option<ModelSlug>,
}

impl TaskModelChain {
    pub fn slugs(&self) -> Vec<&ModelSlug> {
        let mut v = vec![&self.primary];
        if let Some(f) = &self.fallback {
            v.push(f);
        }
        v
    }
}

pub fn default_chain_for(task: PodcastTask) -> TaskModelChain {
    match task {
        PodcastTask::TextGeneration => TaskModelChain {
            primary: ModelSlug::new("meta/meta-llama-3-8b-instruct"),
            fallback: None,
        },
        PodcastTask::SpeechSynthesis => TaskModelChain {
            primary: ModelSlug::new("minimax/speech-2.8-hd"),
            fallback: Some(ModelSlug::new("minimax/speech-2.8-turbo")),
        },
        PodcastTask::Transcription => TaskModelChain {
            primary: ModelSlug::new("openai/whisper"),
            fallback: Some(ModelSlug::new("vaibhavs10/incredibly-fast-whisper")),
        },
        PodcastTask::EpisodeThumbnail => TaskModelChain {
            primary: ModelSlug::new("black-forest-labs/flux-schnell"),
            fallback: Some(ModelSlug::new("black-forest-labs/flux-1.1-pro")),
        },
        PodcastTask::SeriesBanner => TaskModelChain {
            primary: ModelSlug::new("black-forest-labs/flux-1.1-pro"),
            fallback: Some(ModelSlug::new("black-forest-labs/flux-schnell")),
        },
    }
}

/// Build model input from a task + user payload (merges sensible defaults).
pub fn build_input_for_task(task: PodcastTask, payload: &Value) -> Result<Value, String> {
    match task {
        PodcastTask::TextGeneration => {
            let prompt = payload
                .get("prompt")
                .and_then(|v| v.as_str())
                .ok_or("text_generation requires a string field: prompt")?;
            Ok(json!({
                "prompt": prompt,
                "max_tokens": payload.get("max_tokens").and_then(|v| v.as_u64()).unwrap_or(2048),
                "temperature": payload.get("temperature").and_then(|v| v.as_f64()).unwrap_or(0.7),
            }))
        }
        PodcastTask::SpeechSynthesis => {
            let text = payload
                .get("text")
                .and_then(|v| v.as_str())
                .ok_or("speech_synthesis requires a string field: text")?;
            Ok(json!({
                "text": text,
                "voice_id": payload.get("voice_id").and_then(|v| v.as_str()).unwrap_or("Wise_Woman"),
                "emotion": payload.get("emotion").and_then(|v| v.as_str()).unwrap_or("auto"),
                "audio_format": payload.get("audio_format").and_then(|v| v.as_str()).unwrap_or("mp3"),
                "speed": payload.get("speed").and_then(|v| v.as_f64()).unwrap_or(1.0),
            }))
        }
        PodcastTask::Transcription => {
            let audio = payload
                .get("audio")
                .and_then(|v| v.as_str())
                .ok_or("transcription requires a string field: audio (HTTP URL or data URL)")?;
            Ok(json!({
                "audio": audio,
                "translate": payload.get("translate").and_then(|v| v.as_bool()).unwrap_or(false),
            }))
        }
        PodcastTask::EpisodeThumbnail => {
            let prompt = payload
                .get("prompt")
                .and_then(|v| v.as_str())
                .ok_or("episode_thumbnail requires a string field: prompt")?;
            Ok(json!({
                "prompt": prompt,
                "aspect_ratio": payload.get("aspect_ratio").and_then(|v| v.as_str()).unwrap_or("1:1"),
                "output_format": payload.get("output_format").and_then(|v| v.as_str()).unwrap_or("png"),
                "num_outputs": payload.get("num_outputs").and_then(|v| v.as_u64()).unwrap_or(1),
            }))
        }
        PodcastTask::SeriesBanner => {
            let prompt = payload
                .get("prompt")
                .and_then(|v| v.as_str())
                .ok_or("series_banner requires a string field: prompt")?;
            Ok(json!({
                "prompt": prompt,
                "aspect_ratio": payload.get("aspect_ratio").and_then(|v| v.as_str()).unwrap_or("16:9"),
                "output_format": payload.get("output_format").and_then(|v| v.as_str()).unwrap_or("png"),
                "num_outputs": payload.get("num_outputs").and_then(|v| v.as_u64()).unwrap_or(1),
            }))
        }
    }
}

/// Run multiple tasks in sequence, passing prior outputs forward when keys match.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineStep {
    pub task: String,
    #[serde(default)]
    pub input: Value,
    #[serde(default)]
    pub model: Option<String>,
}

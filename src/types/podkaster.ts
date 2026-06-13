export interface InvokeError {
  message: string;
  status: number | null;
  kind: string;
}

export interface HealthResponse {
  status: string;
  redis: boolean;
}

export interface PaperAuthor {
  name: string;
}

export interface PaperMetadata {
  arxiv_id: string;
  title: string;
  authors: PaperAuthor[];
  summary: string;
  published: string;
  updated: string;
  categories: string[];
  pdf_url: string;
  entry_url: string;
}

export interface PopularPaperEntry {
  rank: number;
  popularity_score: number;
  field: string;
  paper: PaperMetadata;
}

export interface PopularPapersResponse {
  date: string;
  field: string | null;
  total: number;
  cached: boolean;
  papers: PopularPaperEntry[];
}

export interface SearchPapersResponse {
  field: string;
  query: string;
  total: number;
  papers: PaperMetadata[];
}

export interface ExtractPdfRequest {
  arxiv_id: string;
  method?: string;
  include_metadata?: boolean;
}

export interface ExtractPdfResponse {
  arxiv_id: string;
  method: string;
  content: string;
  metadata?: unknown;
}

export interface AnalyzeRequest {
  arxiv_id: string;
  prompt: string;
  task?: string;
}

export interface AnalyzeResponse {
  arxiv_id: string;
  result: string;
  model?: string;
  grounded?: boolean;
}

export interface GeneratePodcastRequest {
  arxiv_id: string;
  thumbnail_style?: string | null;
  skip_thumbnail?: boolean;
  skip_transcript?: boolean;
}

export interface PodcastSummary {
  text: string;
  model: string;
  grounded: boolean;
}

export interface PodcastThumbnail {
  image_url: string;
  aspect_ratio: string;
  style: string;
}

export interface TranscriptSegment {
  index: number;
  text: string;
  estimated_duration_seconds: number;
}

export interface PodcastTranscript {
  full_text: string;
  segments: TranscriptSegment[];
  word_count: number;
  estimated_duration_seconds: number;
}

export interface PipelineStep {
  step: string;
  status: string;
  duration_ms: number;
}

export interface PodcastAssetsResponse {
  arxiv_id: string;
  generated_at: string;
  paper: PaperMetadata;
  summary: PodcastSummary;
  thumbnail: PodcastThumbnail | null;
  transcript: PodcastTranscript | null;
  pipeline_steps: PipelineStep[];
}

export type ResearchField =
  | "physics"
  | "math"
  | "biology"
  | "chemistry"
  | "computer_science"
  | "ai"
  | "statistics"
  | "robotics";

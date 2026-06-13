import { invoke } from "@tauri-apps/api/core";
import type {
  AnalyzeRequest,
  AnalyzeResponse,
  ExtractPdfRequest,
  ExtractPdfResponse,
  GeneratePodcastRequest,
  HealthResponse,
  PaperMetadata,
  PodcastAssetsResponse,
  PopularPapersResponse,
  ResearchField,
  SearchPapersResponse,
} from "../types/podkaster";
import type { RecommendationsFeed } from "../types/papers";
import { FEED_FIELD, FEED_LIMIT } from "../config/api";

export async function apiHealth(): Promise<HealthResponse> {
  return invoke<HealthResponse>("api_health");
}

export async function apiPapersFields(): Promise<{ fields: string[] }> {
  return invoke("api_papers_fields");
}

export async function apiPapersPopular(limit = 20): Promise<PopularPapersResponse> {
  return invoke<PopularPapersResponse>("api_papers_popular", { query: { limit } });
}

export async function apiPapersFieldPopular(
  field: ResearchField,
  limit = 10
): Promise<PopularPapersResponse> {
  return invoke<PopularPapersResponse>("api_papers_field_popular", {
    query: { field, limit },
  });
}

export async function apiPapersSearch(
  field: ResearchField,
  q: string,
  maxResults = 10
): Promise<SearchPapersResponse> {
  return invoke<SearchPapersResponse>("api_papers_search", {
    query: { field, q, max_results: maxResults },
  });
}

export async function apiPapersGet(
  field: ResearchField,
  arxivId: string
): Promise<PaperMetadata> {
  return invoke<PaperMetadata>("api_papers_get", {
    query: { field, arxiv_id: arxivId },
  });
}

export async function apiPapersExtractPdf(
  request: ExtractPdfRequest
): Promise<ExtractPdfResponse> {
  return invoke<ExtractPdfResponse>("api_papers_extract_pdf", { request });
}

export async function apiPapersAnalyze(
  request: AnalyzeRequest
): Promise<AnalyzeResponse> {
  return invoke<AnalyzeResponse>("api_papers_analyze", { request });
}

export async function apiPodcastGenerate(
  request: GeneratePodcastRequest
): Promise<PodcastAssetsResponse> {
  return invoke<PodcastAssetsResponse>("api_podcast_generate", { request });
}

export async function apiPodcastSummary(arxivId: string): Promise<unknown> {
  return invoke("api_podcast_summary", { arxivId });
}

export async function apiPodcastThumbnail(arxivId: string): Promise<unknown> {
  return invoke("api_podcast_thumbnail", { arxivId });
}

export async function apiPodcastTranscript(arxivId: string): Promise<unknown> {
  return invoke("api_podcast_transcript", { arxivId });
}

export async function appIsDevMode(): Promise<boolean> {
  return invoke<boolean>("app_is_dev_mode");
}

export async function getRecommendationsFeed(
  limit = FEED_LIMIT
): Promise<RecommendationsFeed> {
  return invoke<RecommendationsFeed>("papers_get_feed", { limit });
}

export async function refreshRecommendationsFeed(): Promise<RecommendationsFeed> {
  return invoke<RecommendationsFeed>("papers_refresh_feed", {
    perCategory: null,
  });
}

/** DEV_MODE only — POST /papers/dev/seed-popular then returns refreshed feed */
export async function devSeedPopularFeed(
  field = FEED_FIELD,
  limit = FEED_LIMIT
): Promise<RecommendationsFeed> {
  return invoke<RecommendationsFeed>("papers_dev_seed_popular", { field, limit });
}

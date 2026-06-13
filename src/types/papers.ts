export type BackendFeedStatus = "empty" | "offline" | "ready";

export interface FeedItem {
  arxiv_id: string;
  title: string;
  abstract_snippet: string;
  authors: string[];
  major_category: string;
  podcast_score: number;
  abs_url: string;
  /** API research field slug (e.g. ai, physics) */
  field?: string;
  rank?: number;
}

export interface RecommendationsFeed {
  status: BackendFeedStatus;
  items: FeedItem[];
  total_count: number;
  message?: string | null;
}

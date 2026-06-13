/** Default Podkaster FastAPI (Hostinger VPS). Override via .env PODKASTER_API_URL in Rust. */
export const DEFAULT_PODKASTER_API_URL = "http://2.24.210.96:9473";

export const API_OFFLINE_HINT =
  `Cannot reach Podkaster API at ${DEFAULT_PODKASTER_API_URL}. Check that the VPS service is running.`;

/** Research sidebar feed — matches GET /papers/{field}/popular */
export const FEED_FIELD = "ai" as const;
export const FEED_LIMIT = 5;

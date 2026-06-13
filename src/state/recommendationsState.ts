import { API_OFFLINE_HINT } from "../config/api";
import type { FeedItem } from "../types/papers";

/** Backend feed status from Rust */
export type BackendFeedStatus = "empty" | "offline" | "ready";

/**
 * Full UI state machine for the recommendations sidebar.
 * `overflow` is a frontend substate when items exceed visible viewport capacity.
 */
export type RecommendationsState =
  | { kind: "loading" }
  | { kind: "empty"; message?: string }
  | { kind: "offline"; message: string }
  | { kind: "ready"; items: FeedItem[]; totalCount: number }
  | {
      kind: "overflow";
      items: FeedItem[];
      totalCount: number;
      visibleCapacity: number;
    };

export const INITIAL_RECOMMENDATIONS_STATE: RecommendationsState = {
  kind: "loading",
};

export function mapFeedToState(
  status: BackendFeedStatus,
  items: FeedItem[],
  totalCount: number,
  message: string | null | undefined,
  visibleCapacity: number | null
): RecommendationsState {
  if (status === "offline") {
    return {
      kind: "offline",
      message:
        message ??
        API_OFFLINE_HINT,
    };
  }

  if (status === "empty" || items.length === 0) {
    return {
      kind: "empty",
      message: message ?? "No recommendations yet. Refresh to load papers.",
    };
  }

  const base = { items, totalCount };

  if (
    visibleCapacity !== null &&
    visibleCapacity > 0 &&
    items.length > visibleCapacity
  ) {
    return {
      kind: "overflow",
      ...base,
      visibleCapacity,
    };
  }

  return { kind: "ready", ...base };
}

export function withLoading(): RecommendationsState {
  return { kind: "loading" };
}

export function applyVisibleCapacity(
  state: RecommendationsState,
  visibleCapacity: number
): RecommendationsState {
  if (state.kind !== "ready" && state.kind !== "overflow") {
    return state;
  }

  if (state.items.length > visibleCapacity) {
    return {
      kind: "overflow",
      items: state.items,
      totalCount: state.totalCount,
      visibleCapacity,
    };
  }

  return {
    kind: "ready",
    items: state.items,
    totalCount: state.totalCount,
  };
}

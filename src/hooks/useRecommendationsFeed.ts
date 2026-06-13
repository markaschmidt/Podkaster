import { useCallback, useEffect, useReducer, useRef, useState } from "react";
import {
  appIsDevMode,
  devSeedPopularFeed,
  getRecommendationsFeed,
  refreshRecommendationsFeed,
} from "../api/podkaster";
import { API_OFFLINE_HINT, FEED_LIMIT } from "../config/api";
import {
  applyVisibleCapacity,
  INITIAL_RECOMMENDATIONS_STATE,
  mapFeedToState,
  withLoading,
  type RecommendationsState,
} from "../state/recommendationsState";

type Action =
  | { type: "set"; state: RecommendationsState }
  | { type: "capacity"; visibleCapacity: number };

function reducer(state: RecommendationsState, action: Action): RecommendationsState {
  if (action.type === "set") return action.state;
  if (action.type === "capacity") {
    return applyVisibleCapacity(state, action.visibleCapacity);
  }
  return state;
}

export function useRecommendationsFeed(onError?: (err: unknown) => void) {
  const [state, dispatch] = useReducer(reducer, INITIAL_RECOMMENDATIONS_STATE);
  const [devMode, setDevMode] = useState(false);
  const [seeding, setSeeding] = useState(false);
  const listRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    void appIsDevMode().then(setDevMode);
  }, []);

  const applyFeedResponse = useCallback(
    (feed: Awaited<ReturnType<typeof getRecommendationsFeed>>, visibleCapacity: number | null) => {
      dispatch({
        type: "set",
        state: mapFeedToState(
          feed.status,
          feed.items,
          feed.total_count,
          feed.message,
          visibleCapacity
        ),
      });
    },
    []
  );

  const loadFeed = useCallback(
    async (refresh: boolean, visibleCapacity: number | null) => {
      dispatch({ type: "set", state: withLoading() });
      try {
        const feed = refresh
          ? await refreshRecommendationsFeed()
          : await getRecommendationsFeed(FEED_LIMIT);
        applyFeedResponse(feed, visibleCapacity);
      } catch (err) {
        onError?.(err);
        dispatch({
          type: "set",
          state: { kind: "offline", message: API_OFFLINE_HINT },
        });
      }
    },
    [applyFeedResponse, onError]
  );

  const load = useCallback(async () => {
    const cap = measureCapacity(listRef.current);
    await loadFeed(false, cap);
  }, [loadFeed]);

  const refresh = useCallback(async () => {
    const cap = measureCapacity(listRef.current);
    await loadFeed(true, cap);
  }, [loadFeed]);

  const devSeed = useCallback(async () => {
    const cap = measureCapacity(listRef.current);
    setSeeding(true);
    dispatch({ type: "set", state: withLoading() });
    try {
      const feed = await devSeedPopularFeed();
      applyFeedResponse(feed, cap);
    } catch (err) {
      onError?.(err);
      dispatch({
        type: "set",
        state: { kind: "offline", message: API_OFFLINE_HINT },
      });
    } finally {
      setSeeding(false);
    }
  }, [applyFeedResponse, onError]);

  const reportCapacity = useCallback(() => {
    const cap = measureCapacity(listRef.current);
    if (cap !== null) {
      dispatch({ type: "capacity", visibleCapacity: cap });
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  useEffect(() => {
    const el = listRef.current;
    if (!el) return;

    const observer = new ResizeObserver(() => reportCapacity());
    observer.observe(el);
    reportCapacity();
    return () => observer.disconnect();
  }, [reportCapacity, state.kind]);

  return { state, listRef, load, refresh, devMode, devSeed, seeding };
}

function measureCapacity(container: HTMLDivElement | null): number | null {
  if (!container || container.clientHeight <= 0) return null;
  const cardHeight = 72;
  const gap = 8;
  return Math.max(1, Math.floor(container.clientHeight / (cardHeight + gap)));
}

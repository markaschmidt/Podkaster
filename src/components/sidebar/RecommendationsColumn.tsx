import type { FeedItem } from "../../types/papers";
import type { RecommendationsState } from "../../state/recommendationsState";
import styles from "./RecommendationsColumn.module.css";

interface RecommendationsColumnProps {
  state: RecommendationsState;
  listRef: React.RefObject<HTMLDivElement | null>;
  onRefresh: () => void;
  onSelectPaper: (item: FeedItem) => void;
  refreshing?: boolean;
  devMode?: boolean;
  onDevSeed?: () => void;
  seeding?: boolean;
}

function categoryLabel(cat: string): string {
  return cat.replace(/([A-Z])/g, " $1").trim();
}

export function RecommendationsColumn({
  state,
  listRef,
  onRefresh,
  onSelectPaper,
  refreshing,
  devMode,
  onDevSeed,
  seeding,
}: RecommendationsColumnProps) {
  const isLoading = state.kind === "loading" || refreshing || seeding;

  return (
    <aside className={styles.column} aria-label="Research recommendations">
      <div className={styles.header}>
        <span className={styles.title}>AI · popular</span>
        <div className={styles.headerActions}>
          {devMode && onDevSeed && (
            <button
              type="button"
              className={styles.devSeed}
              onClick={onDevSeed}
              disabled={isLoading}
              title="POST /papers/dev/seed-popular (DEV_MODE)"
            >
              Seed
            </button>
          )}
          <button
            type="button"
            className={styles.refresh}
            onClick={onRefresh}
            disabled={isLoading}
          >
            Refresh
          </button>
        </div>
      </div>

      <div className={styles.list} ref={listRef}>
        {state.kind === "loading" && <div className={styles.spinner} />}

        {state.kind === "empty" && (
          <div className={styles.stateBox}>{state.message}</div>
        )}

        {state.kind === "offline" && (
          <div className={`${styles.stateBox} ${styles.stateBoxOffline}`}>
            {state.message}
          </div>
        )}

        {(state.kind === "ready" || state.kind === "overflow") &&
          state.items.map((item) => (
            <button
              key={item.arxiv_id}
              type="button"
              className={styles.card}
              onClick={() => onSelectPaper(item)}
            >
              <div className={styles.cardTitle}>{item.title}</div>
              <div className={styles.cardMeta}>
                {categoryLabel(item.major_category)} · {item.arxiv_id}
              </div>
            </button>
          ))}
      </div>

      {state.kind === "overflow" && (
        <div className={styles.overflowBadge}>
          {state.totalCount} papers · scroll for more
        </div>
      )}
    </aside>
  );
}

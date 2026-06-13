import { useEffect, useState } from "react";
import { apiPapersGet } from "../api/podkaster";
import { FEED_FIELD } from "../config/api";
import type { FeedItem } from "../types/papers";
import type { PaperMetadata, ResearchField } from "../types/podkaster";
import { ExternalLink } from "./ExternalLink";
import { Modal } from "./modals/Modal";
import modalStyles from "./modals/Modal.module.css";
import styles from "./PaperDetailModal.module.css";

function normalizeAbsUrl(url: string, arxivId: string): string {
  const trimmed = url.trim();
  if (trimmed) return trimmed.replace(/^http:\/\//i, "https://");
  return `https://arxiv.org/abs/${arxivId.split("v")[0]}`;
}

function normalizePdfUrl(url: string, arxivId: string): string {
  const trimmed = url.trim();
  const base = `https://arxiv.org/pdf/${arxivId.split("v")[0]}.pdf`;
  if (!trimmed) return base;
  if (trimmed.endsWith(".pdf")) return trimmed.replace(/^http:\/\//i, "https://");
  if (trimmed.includes("/pdf/")) {
    return `${trimmed.replace(/\/$/, "").replace(/^http:\/\//i, "https://")}.pdf`;
  }
  return trimmed.replace(/^http:\/\//i, "https://");
}

interface PaperDetailModalProps {
  open: boolean;
  feedItem: FeedItem | null;
  onClose: () => void;
  onCreateProject?: (item: FeedItem, paper: PaperMetadata) => void;
  onError?: (err: unknown) => void;
}

function formatDate(iso: string): string {
  if (!iso) return "—";
  try {
    return new Date(iso).toLocaleDateString(undefined, {
      year: "numeric",
      month: "short",
      day: "numeric",
    });
  } catch {
    return iso;
  }
}

export function PaperDetailModal({
  open,
  feedItem,
  onClose,
  onCreateProject,
  onError,
}: PaperDetailModalProps) {
  const [paper, setPaper] = useState<PaperMetadata | null>(null);
  const [loading, setLoading] = useState(false);
  const [fetchError, setFetchError] = useState<string | null>(null);

  useEffect(() => {
    if (!open || !feedItem) {
      setPaper(null);
      setFetchError(null);
      return;
    }

    let cancelled = false;
    setLoading(true);
    setFetchError(null);
    setPaper(null);

    const field = (feedItem.field ?? FEED_FIELD) as ResearchField;

    void apiPapersGet(field, feedItem.arxiv_id)
      .then((meta) => {
        if (!cancelled) setPaper(meta);
      })
      .catch((err) => {
        if (cancelled) return;
        onError?.(err);
        setFetchError("Could not load full paper metadata.");
        setPaper(null);
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });

    return () => {
      cancelled = true;
    };
  }, [open, feedItem, onError]);

  const display = paper;
  const feedFallback = feedItem && !paper && !loading ? fallbackFromFeed(feedItem) : null;

  return (
      <Modal
        open={open}
        dialogClassName={styles.wideDialog}
        title={display?.title ?? feedFallback?.title ?? feedItem?.title ?? "Paper"}
        subtitle={display?.arxiv_id ?? feedFallback?.arxiv_id ?? feedItem?.arxiv_id}
        onClose={onClose}
        footer={
          !loading && display && onCreateProject && feedItem ? (
            <>
              <button type="button" className={styles.btnSecondary} onClick={onClose}>
                Close
              </button>
              <button
                type="button"
                className={styles.btnPrimary}
                onClick={() => onCreateProject(feedItem, display)}
              >
                Create podcast project
              </button>
            </>
          ) : (
            <button type="button" className={styles.btnSecondary} onClick={onClose}>
              Close
            </button>
          )
        }
      >
        <div className={`${modalStyles.body} ${styles.bodyScroll}`}>
          {loading && (
            <>
              <div className={styles.spinner} />
              <p className={styles.loadingText}>Loading paper metadata…</p>
            </>
          )}

          {!loading && fetchError && (
            <p className={styles.errorText}>{fetchError}</p>
          )}

          {!loading && !display && feedFallback && fetchError && (
            <>
              <section className={styles.section}>
                <div className={styles.label}>Authors</div>
                {feedFallback.authors.length > 0 ? (
                  <ul className={styles.authors}>
                    {feedFallback.authors.map((a, i) => (
                      <li key={`${a.name}-${i}`}>{a.name}</li>
                    ))}
                  </ul>
                ) : (
                  <p className={styles.summary}>—</p>
                )}
              </section>
              <section className={styles.section}>
                <div className={styles.label}>Links</div>
                <div className={styles.links}>
                  <ExternalLink
                    className={styles.link}
                    href={normalizeAbsUrl(feedFallback.entry_url, feedFallback.arxiv_id)}
                  >
                    View on arXiv
                  </ExternalLink>
                  <ExternalLink
                    className={styles.link}
                    href={normalizePdfUrl(feedFallback.pdf_url, feedFallback.arxiv_id)}
                  >
                    PDF
                  </ExternalLink>
                </div>
              </section>
            </>
          )}

          {!loading && display && (
            <>
              <section className={styles.section}>
                <div className={styles.label}>Authors</div>
                {display.authors.length > 0 ? (
                  <ul className={styles.authors}>
                    {display.authors.map((a, i) => (
                      <li key={`${a.name}-${i}`}>{a.name}</li>
                    ))}
                  </ul>
                ) : feedItem?.authors && feedItem.authors.length > 0 ? (
                  <ul className={styles.authors}>
                    {feedItem.authors.map((name, i) => (
                      <li key={`${name}-${i}`}>{name}</li>
                    ))}
                  </ul>
                ) : (
                  <p className={styles.summary}>—</p>
                )}
              </section>

              <section className={styles.section}>
                <div className={styles.label}>Abstract</div>
                <p className={styles.summary}>{display.summary || "—"}</p>
              </section>

              <section className={styles.section}>
                <div className={styles.label}>Links</div>
                <div className={styles.links}>
                  <ExternalLink
                    className={styles.link}
                    href={normalizeAbsUrl(display.entry_url, display.arxiv_id)}
                  >
                    View on arXiv
                  </ExternalLink>
                  <ExternalLink
                    className={styles.link}
                    href={normalizePdfUrl(display.pdf_url, display.arxiv_id)}
                  >
                    PDF
                  </ExternalLink>
                </div>
              </section>

              {display.categories.length > 0 && (
                <section className={styles.section}>
                  <div className={styles.label}>Categories</div>
                  <div className={styles.categories}>
                    {display.categories.map((cat) => (
                      <span key={cat} className={styles.tag}>
                        {cat}
                      </span>
                    ))}
                  </div>
                </section>
              )}

              <section className={styles.section}>
                <div className={styles.label}>Details</div>
                <div className={styles.metaGrid}>
                  <div className={styles.metaItem}>
                    <span className={styles.metaKey}>arXiv ID</span>
                    <span className={styles.metaVal}>{display.arxiv_id}</span>
                  </div>
                  <div className={styles.metaItem}>
                    <span className={styles.metaKey}>Field</span>
                    <span className={styles.metaVal}>
                      {feedItem?.major_category ?? feedItem?.field ?? "—"}
                    </span>
                  </div>
                  <div className={styles.metaItem}>
                    <span className={styles.metaKey}>Published</span>
                    <span className={styles.metaVal}>
                      {formatDate(display.published)}
                    </span>
                  </div>
                  <div className={styles.metaItem}>
                    <span className={styles.metaKey}>Updated</span>
                    <span className={styles.metaVal}>
                      {formatDate(display.updated)}
                    </span>
                  </div>
                  {feedItem?.rank != null && (
                    <div className={styles.metaItem}>
                      <span className={styles.metaKey}>Popularity rank</span>
                      <span className={styles.metaVal}>#{feedItem.rank}</span>
                    </div>
                  )}
                  {feedItem?.podcast_score != null && (
                    <div className={styles.metaItem}>
                      <span className={styles.metaKey}>Popularity score</span>
                      <span className={styles.metaVal}>
                        {feedItem.podcast_score.toFixed(1)}
                      </span>
                    </div>
                  )}
                </div>
              </section>
            </>
          )}
        </div>
      </Modal>
  );
}

/** Partial metadata when the detail API fails — never use abstract_snippet as summary. */
function fallbackFromFeed(item: FeedItem): PaperMetadata {
  return {
    arxiv_id: item.arxiv_id,
    title: item.title,
    authors: item.authors.map((name) => ({ name })),
    summary: "",
    published: "",
    updated: "",
    categories: [],
    pdf_url: `https://arxiv.org/pdf/${item.arxiv_id.split("v")[0]}.pdf`,
    entry_url: item.abs_url,
  };
}

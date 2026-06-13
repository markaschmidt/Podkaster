import { useCallback, useState } from "react";
import { useProjects } from "../../hooks/useProjects";
import { CreateProjectModal } from "../modals/CreateProjectModal";
import type { CreateProjectValues } from "../../types/projectForm";
import { ProjectAssetAudio } from "./ProjectAssetAudio";
import { ProjectAssetMedia } from "./ProjectAssetMedia";
import { ExternalLink } from "../ExternalLink";
import type { IntegrationsState } from "../../types/integrations";
import { ProjectPublishBar } from "./ProjectPublishBar";
import styles from "./ProjectsPanel.module.css";

interface ProjectsPanelProps {
  selectedProjectId: string | null;
  onSelectProject: (id: string | null) => void;
  onError?: (err: unknown) => void;
  integrations: IntegrationsState;
  onGoToSettings: () => void;
}

export function ProjectsPanel({
  selectedProjectId,
  onSelectProject,
  onError,
  integrations,
  onGoToSettings,
}: ProjectsPanelProps) {
  const { projects, detail, loading, error, create } = useProjects(selectedProjectId);
  const [modalOpen, setModalOpen] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [modalError, setModalError] = useState<string | null>(null);

  const handleCreate = useCallback(
    async (values: CreateProjectValues) => {
      setSubmitting(true);
      setModalError(null);
      try {
        const summary = await create(
          values.title,
          values.description || undefined
        );
        setModalOpen(false);
        onSelectProject(summary.id);
      } catch (e) {
        const msg = e instanceof Error ? e.message : "Failed to create project";
        setModalError(msg);
        onError?.(e);
      } finally {
        setSubmitting(false);
      }
    },
    [create, onSelectProject, onError]
  );

  return (
    <>
      <div className={styles.panel}>
        <div className={styles.listPane}>
          <div className={styles.listHeader}>
            <button
              type="button"
              className={styles.newBtn}
              onClick={() => {
                setModalError(null);
                setModalOpen(true);
              }}
              disabled={submitting}
            >
              New project
            </button>
          </div>
          <div className={styles.projectList}>
            {projects.length === 0 && (
              <div className={styles.emptyList}>No projects yet</div>
            )}
            {projects.map((p) => (
              <button
                key={p.id}
                type="button"
                className={`${styles.projectItem} ${
                  selectedProjectId === p.id ? styles.projectItemActive : ""
                }`}
                onClick={() => onSelectProject(p.id)}
              >
                <div className={styles.projectName}>{p.title}</div>
                {p.description && (
                  <div className={styles.projectDescription}>{p.description}</div>
                )}
                <div className={styles.projectMeta}>
                  {p.paper_count} papers · {p.audio_count} audio · {p.media_count}{" "}
                  media
                </div>
              </button>
            ))}
          </div>
        </div>

        <div className={styles.detailColumn}>
          <div className={styles.detailPane}>
          {!selectedProjectId && (
            <div className={styles.emptyDetail}>Select a project to view assets</div>
          )}
          {selectedProjectId && loading && (
            <div className={styles.emptyDetail}>Loading…</div>
          )}
          {error && <div className={styles.emptyDetail}>{error}</div>}
          {detail && (
            <>
              <h2 className={styles.detailTitle}>{detail.manifest.title}</h2>
              {detail.manifest.description && (
                <p className={styles.detailDescription}>
                  {detail.manifest.description}
                </p>
              )}

              <section className={styles.section}>
                <h3 className={styles.sectionTitle}>Research papers</h3>
                {detail.papers.length === 0 && (
                  <div className={styles.paperId}>No papers linked yet</div>
                )}
                {detail.papers.map((paper) => (
                  <div key={paper.arxiv_id} className={styles.paperRow}>
                    <div className={styles.paperTitle}>{paper.title}</div>
                    <div className={styles.paperId}>
                      <ExternalLink href={paper.abs_url}>{paper.arxiv_id}</ExternalLink>
                    </div>
                  </div>
                ))}
              </section>

              <section className={styles.section}>
                <h3 className={styles.sectionTitle}>Generated audio</h3>
                {detail.audio.length === 0 && (
                  <div className={styles.paperId}>No audio files yet</div>
                )}
                {detail.audio.map((asset) => (
                  <ProjectAssetAudio
                    key={asset.id}
                    projectId={detail.summary.id}
                    asset={asset}
                  />
                ))}
              </section>

              <section className={styles.section}>
                <h3 className={styles.sectionTitle}>Media</h3>
                {detail.media.length === 0 && (
                  <div className={styles.paperId}>No media files yet</div>
                )}
                <div className={styles.mediaGrid}>
                  {detail.media.map((asset) => (
                    <ProjectAssetMedia
                      key={asset.id}
                      projectId={detail.summary.id}
                      asset={asset}
                    />
                  ))}
                </div>
              </section>

              <section className={styles.section}>
                <h3 className={styles.sectionTitle}>Scripts</h3>
                {detail.scripts.length === 0 && (
                  <div className={styles.paperId}>No scripts yet</div>
                )}
                {detail.scripts.map((asset) => (
                  <div key={asset.id} className={styles.assetRow}>
                    <div>{asset.label}</div>
                    <div className={styles.paperId}>{asset.path}</div>
                  </div>
                ))}
              </section>
            </>
          )}
          </div>
          {detail && (
            <ProjectPublishBar
              integrations={integrations}
              onGoToSettings={onGoToSettings}
            />
          )}
        </div>
      </div>

      <CreateProjectModal
        open={modalOpen}
        submitting={submitting}
        error={modalError}
        onClose={() => !submitting && setModalOpen(false)}
        onSubmit={(values) => void handleCreate(values)}
      />
    </>
  );
}

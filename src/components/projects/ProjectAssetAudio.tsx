import { useEffect, useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { resolveAssetPath } from "../../api/projects";
import type { AssetRef } from "../../types/projects";
import styles from "./ProjectsPanel.module.css";

interface ProjectAssetAudioProps {
  projectId: string;
  asset: AssetRef;
}

export function ProjectAssetAudio({ projectId, asset }: ProjectAssetAudioProps) {
  const [src, setSrc] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    void (async () => {
      try {
        const path = await resolveAssetPath(projectId, asset.path);
        if (!cancelled) {
          setSrc(convertFileSrc(path));
        }
      } catch {
        if (!cancelled) setSrc(null);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [projectId, asset.path]);

  return (
    <div className={styles.assetRow}>
      <div>{asset.label}</div>
      {src ? (
        <audio className={styles.audioPlayer} controls preload="none" src={src} />
      ) : (
        <div className={styles.paperId}>Audio file unavailable</div>
      )}
    </div>
  );
}

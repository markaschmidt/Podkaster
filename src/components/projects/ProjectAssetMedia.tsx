import { useEffect, useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { resolveAssetPath } from "../../api/projects";
import type { AssetRef } from "../../types/projects";
import styles from "./ProjectsPanel.module.css";

interface ProjectAssetMediaProps {
  projectId: string;
  asset: AssetRef;
}

export function ProjectAssetMedia({ projectId, asset }: ProjectAssetMediaProps) {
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

  if (!src) {
    return (
      <div className={styles.assetRow}>
        <div>{asset.label}</div>
        <div className={styles.paperId}>{asset.path}</div>
      </div>
    );
  }

  const isImage =
    asset.mime?.startsWith("image/") ||
    /\.(png|jpe?g|webp|gif)$/i.test(asset.path);

  return (
    <div>
      {isImage ? (
        <img className={styles.mediaThumb} src={src} alt={asset.label} loading="lazy" />
      ) : (
        <a href={src} target="_blank" rel="noreferrer">
          {asset.label}
        </a>
      )}
    </div>
  );
}

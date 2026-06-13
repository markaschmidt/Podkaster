export interface ProjectSummary {
  id: string;
  title: string;
  description?: string | null;
  updated_at: string;
  paper_count: number;
  audio_count: number;
  media_count: number;
  path: string;
}

export interface ProjectPaperRef {
  arxiv_id: string;
  title: string;
  abs_url: string;
}

export interface AssetRef {
  id: string;
  label: string;
  path: string;
  mime?: string | null;
  bytes?: number | null;
}

export interface ProjectManifest {
  version: number;
  id: string;
  title: string;
  description?: string | null;
  created_at: string;
  updated_at: string;
  papers: ProjectPaperRef[];
  assets: {
    scripts: AssetRef[];
    audio: AssetRef[];
    media: AssetRef[];
  };
}

export interface ProjectDetail {
  summary: ProjectSummary;
  manifest: ProjectManifest;
  papers: ProjectPaperRef[];
  audio: AssetRef[];
  media: AssetRef[];
  scripts: AssetRef[];
}

import { invoke } from "@tauri-apps/api/core";
import type { ProjectDetail, ProjectSummary } from "../types/projects";

export async function listProjects(): Promise<ProjectSummary[]> {
  return invoke<ProjectSummary[]>("projects_list");
}

export async function openProject(id: string): Promise<ProjectDetail> {
  return invoke<ProjectDetail>("projects_open", { request: { id } });
}

export async function createProject(
  title: string,
  description?: string
): Promise<ProjectSummary> {
  return invoke<ProjectSummary>("projects_create", {
    request: {
      title,
      description: description?.trim() || null,
    },
  });
}
export async function addPaperToProject(
  projectId: string,
  arxivId: string,
  title: string,
  absUrl: string
): Promise<ProjectDetail> {
  return invoke<ProjectDetail>("projects_add_paper", {
    request: {
      project_id: projectId,
      arxiv_id: arxivId,
      title,
      abs_url: absUrl,
    },
  });
}

export async function resolveAssetPath(
  projectId: string,
  relativePath: string
): Promise<string> {
  return invoke<string>("projects_asset_path", {
    request: { project_id: projectId, relative_path: relativePath },
  });
}

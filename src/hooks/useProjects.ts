import { useCallback, useEffect, useState } from "react";
import { createProject, listProjects, openProject } from "../api/projects";
import type { ProjectDetail, ProjectSummary } from "../types/projects";

export function useProjects(selectedId: string | null) {
  const [projects, setProjects] = useState<ProjectSummary[]>([]);
  const [detail, setDetail] = useState<ProjectDetail | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const reloadList = useCallback(async () => {
    try {
      setError(null);
      const list = await listProjects();
      setProjects(list);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to load projects");
    }
  }, []);

  const loadDetail = useCallback(async (id: string) => {
    setLoading(true);
    try {
      setError(null);
      const d = await openProject(id);
      setDetail(d);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to open project");
      setDetail(null);
    } finally {
      setLoading(false);
    }
  }, []);

  const create = useCallback(
    async (title: string, description?: string) => {
      const summary = await createProject(title, description);
      await reloadList();
      return summary;
    },
    [reloadList]
  );

  useEffect(() => {
    void reloadList();
  }, [reloadList]);

  useEffect(() => {
    if (selectedId) {
      void loadDetail(selectedId);
    } else {
      setDetail(null);
    }
  }, [selectedId, loadDetail]);

  return {
    projects,
    detail,
    loading,
    error,
    reloadList,
    loadDetail,
    create,
  };
}

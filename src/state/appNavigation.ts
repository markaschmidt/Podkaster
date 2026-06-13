export type AppTab = "create" | "projects" | "settings";

export type AppNavigationState = {
  activeTab: AppTab;
  selectedProjectId: string | null;
};

export const INITIAL_NAVIGATION: AppNavigationState = {
  activeTab: "create",
  selectedProjectId: null,
};

export function selectTab(tab: AppTab): AppNavigationState {
  return {
    activeTab: tab,
    selectedProjectId: tab === "projects" ? null : null,
  };
}

export function openProject(projectId: string): AppNavigationState {
  return {
    activeTab: "projects",
    selectedProjectId: projectId,
  };
}

export function closeProjectDetail(): AppNavigationState {
  return {
    activeTab: "projects",
    selectedProjectId: null,
  };
}

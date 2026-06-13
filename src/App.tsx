import { useCallback, useReducer, useState } from "react";
import styles from "./App.module.css";
import { AppShell } from "./components/layout/AppShell";
import { ChatPrompt } from "./components/chat/ChatPrompt";
import { PaperDetailModal } from "./components/PaperDetailModal";
import { CreateProjectModal } from "./components/modals/CreateProjectModal";
import { ErrorModal } from "./components/modals/ErrorModal";
import { RecommendationsColumn } from "./components/sidebar/RecommendationsColumn";
import { ProjectsPanel } from "./components/projects/ProjectsPanel";
import { SettingsPanel } from "./components/settings/SettingsPanel";
import { useIntegrations } from "./hooks/useIntegrations";
import { useRecommendationsFeed } from "./hooks/useRecommendationsFeed";
import { useErrorModal } from "./hooks/useErrorModal";
import {
  closeProjectDetail,
  INITIAL_NAVIGATION,
  openProject,
  selectTab,
  type AppNavigationState,
} from "./state/appNavigation";
import type { FeedItem } from "./types/papers";
import type { PaperMetadata } from "./types/podkaster";
import type { CreateProjectValues } from "./types/projectForm";
import { createProject, addPaperToProject } from "./api/projects";
import { apiPodcastGenerate } from "./api/podkaster";

type NavAction =
  | { type: "tab"; tab: AppNavigationState["activeTab"] }
  | { type: "openProject"; id: string }
  | { type: "closeProject" };

function navReducer(state: AppNavigationState, action: NavAction): AppNavigationState {
  switch (action.type) {
    case "tab":
      return selectTab(action.tab);
    case "openProject":
      return openProject(action.id);
    case "closeProject":
      return closeProjectDetail();
    default:
      return state;
  }
}

function App() {
  const [nav, dispatchNav] = useReducer(navReducer, INITIAL_NAVIGATION);
  const { errorModal, showError, closeErrorModal } = useErrorModal();
  const { state: feedState, listRef, refresh, devMode, devSeed, seeding } =
    useRecommendationsFeed(showError);
  const [refreshing, setRefreshing] = useState(false);
  const [promptBusy, setPromptBusy] = useState(false);
  const [statusMessage, setStatusMessage] = useState<string | null>(null);

  const [paperDetailOpen, setPaperDetailOpen] = useState(false);
  const [selectedPaper, setSelectedPaper] = useState<FeedItem | null>(null);
  const [createProjectOpen, setCreateProjectOpen] = useState(false);
  const [pendingPaper, setPendingPaper] = useState<FeedItem | null>(null);
  const [paperModalSubmitting, setPaperModalSubmitting] = useState(false);
  const [paperModalError, setPaperModalError] = useState<string | null>(null);
  const { integrations, setConnected } = useIntegrations();

  const goToSettings = useCallback(() => {
    dispatchNav({ type: "tab", tab: "settings" });
  }, []);

  const handleRefresh = useCallback(async () => {
    setRefreshing(true);
    try {
      await refresh();
    } catch (err) {
      showError(err);
    } finally {
      setRefreshing(false);
    }
  }, [refresh, showError]);

  const handleSelectPaper = useCallback((item: FeedItem) => {
    setSelectedPaper(item);
    setPaperDetailOpen(true);
  }, []);

  const handleCreateProjectFromPaper = useCallback(
    (item: FeedItem, _paper: PaperMetadata) => {
      setPaperDetailOpen(false);
      setPendingPaper(item);
      setPaperModalError(null);
      setCreateProjectOpen(true);
    },
    []
  );

  const handlePaperProjectCreate = useCallback(
    async (values: CreateProjectValues) => {
      if (!pendingPaper) return;
      setPaperModalSubmitting(true);
      setPaperModalError(null);
      try {
        const project = await createProject(
          values.title,
          values.description || undefined
        );
        await addPaperToProject(
          project.id,
          pendingPaper.arxiv_id,
          pendingPaper.title,
          pendingPaper.abs_url
        );

        setStatusMessage(`Generating podcast assets for ${pendingPaper.arxiv_id}…`);
        try {
          await apiPodcastGenerate({
            arxiv_id: pendingPaper.arxiv_id,
          });
          setStatusMessage(`Podcast assets ready for ${pendingPaper.arxiv_id}`);
        } catch (genErr) {
          showError(genErr, "Podcast generation failed");
          setStatusMessage(`Project saved; generation failed for ${pendingPaper.arxiv_id}`);
        }

        setCreateProjectOpen(false);
        setPendingPaper(null);
        setSelectedPaper(null);
        dispatchNav({ type: "openProject", id: project.id });
      } catch (e) {
        const msg = e instanceof Error ? e.message : "Failed to create project";
        setPaperModalError(msg);
        showError(e);
      } finally {
        setPaperModalSubmitting(false);
      }
    },
    [pendingPaper, showError]
  );

  const handlePrompt = useCallback(
    async (message: string) => {
      setPromptBusy(true);
      setStatusMessage(
        `Queued: "${message.slice(0, 80)}…" — link a paper from the feed to run /podcast/generate.`
      );
      setPromptBusy(false);
    },
    []
  );

  const sidebar =
    nav.activeTab === "create" ? (
      <RecommendationsColumn
        state={feedState}
        listRef={listRef}
        onRefresh={() => void handleRefresh()}
        onSelectPaper={handleSelectPaper}
        refreshing={refreshing}
        devMode={devMode}
        onDevSeed={() => void devSeed()}
        seeding={seeding}
      />
    ) : null;

  return (
    <>
      <AppShell
        activeTab={nav.activeTab}
        onTabChange={(tab) => dispatchNav({ type: "tab", tab })}
        sidebar={sidebar}
      >
        {nav.activeTab === "create" && (
          <>
            {statusMessage && (
              <div className={styles.statusBanner}>{statusMessage}</div>
            )}
            <ChatPrompt
              onSubmit={(msg) => void handlePrompt(msg)}
              disabled={promptBusy}
            />
          </>
        )}
        {nav.activeTab === "projects" && (
          <ProjectsPanel
            selectedProjectId={nav.selectedProjectId}
            onSelectProject={(id) =>
              id
                ? dispatchNav({ type: "openProject", id })
                : dispatchNav({ type: "closeProject" })
            }
            onError={showError}
            integrations={integrations}
            onGoToSettings={goToSettings}
          />
        )}
        {nav.activeTab === "settings" && (
          <SettingsPanel
            integrations={integrations}
            onConnect={(provider) => setConnected(provider, true)}
            onDisconnect={(provider) => setConnected(provider, false)}
          />
        )}
      </AppShell>

      <PaperDetailModal
        open={paperDetailOpen}
        feedItem={selectedPaper}
        onClose={() => {
          setPaperDetailOpen(false);
          setSelectedPaper(null);
        }}
        onCreateProject={handleCreateProjectFromPaper}
        onError={showError}
      />

      <CreateProjectModal
        open={createProjectOpen}
        initialTitle={
          pendingPaper ? pendingPaper.title.slice(0, 80) : ""
        }
        initialDescription={
          pendingPaper
            ? `Podcast based on: ${pendingPaper.title} (${pendingPaper.arxiv_id})`
            : ""
        }
        submitting={paperModalSubmitting}
        error={paperModalError}
        onClose={() => {
          if (!paperModalSubmitting) {
            setCreateProjectOpen(false);
            setPendingPaper(null);
          }
        }}
        onSubmit={(values) => void handlePaperProjectCreate(values)}
      />

      <ErrorModal state={errorModal} onClose={closeErrorModal} />
    </>
  );
}

export default App;

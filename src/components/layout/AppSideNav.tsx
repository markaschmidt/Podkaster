import type { AppTab } from "../../state/appNavigation";
import styles from "./AppSideNav.module.css";

interface AppSideNavProps {
  activeTab: AppTab;
  onTabChange: (tab: AppTab) => void;
}

const TABS: { id: AppTab; label: string }[] = [
  { id: "create", label: "Create" },
  { id: "projects", label: "Projects" },
  { id: "settings", label: "Settings" },
];

function tabIcon(tab: AppTab) {
  switch (tab) {
    case "create":
      return (
        <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden>
          <path
            fill="currentColor"
            d="M12 3c4.97 0 9 4.03 9 9s-4.03 9-9 9-9-4.03-9-9 4.03-9 9-9zm1 5h-2v3H8v2h3v3h2v-3h3v-2h-3V8z"
          />
        </svg>
      );
    case "projects":
      return (
        <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden>
          <path
            fill="currentColor"
            d="M10 4H4c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h16c1.1 0 2-.9 2-2V8c0-1.1-.9-2-2-2h-8l-2-2z"
          />
        </svg>
      );
    case "settings":
      return (
        <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden>
          <path
            fill="currentColor"
            d="M19.14 12.94c.04-.31.06-.63.06-.94s-.02-.63-.06-.94l2.03-1.58a.49.49 0 0 0 .12-.61l-1.92-3.32a.49.49 0 0 0-.59-.22l-2.39.96a7.02 7.02 0 0 0-1.63-.94l-.36-2.54a.484.484 0 0 0-.48-.41h-3.84c-.24 0-.43.17-.47.41l-.36 2.54c-.59.24-1.13.56-1.63.94l-2.39-.96a.49.49 0 0 0-.59.22L2.74 8.87a.49.49 0 0 0 .12.61l2.03 1.58c-.04.31-.06.63-.06.94s.02.63.06.94l-2.03 1.58a.49.49 0 0 0-.12.61l1.92 3.32c.13.22.39.3.59.22l2.39-.96c.5.38 1.04.7 1.63.94l.36 2.54c.05.24.24.41.48.41h3.84c.24 0 .44-.17.47-.41l.36-2.54c.59-.24 1.13-.56 1.63-.94l2.39.96c.2.08.46 0 .59-.22l1.92-3.32a.49.49 0 0 0-.12-.61l-2.03-1.58zM12 15.6A3.6 3.6 0 1 1 12 8.4a3.6 3.6 0 0 1 0 7.2z"
          />
        </svg>
      );
  }
}

export function AppSideNav({ activeTab, onTabChange }: AppSideNavProps) {
  return (
    <nav className={styles.nav} aria-label="App sections">
      {TABS.map(({ id, label }) => (
        <button
          key={id}
          type="button"
          className={`${styles.item} ${activeTab === id ? styles.itemActive : ""}`}
          onClick={() => onTabChange(id)}
          aria-current={activeTab === id ? "page" : undefined}
        >
          <span className={styles.icon}>{tabIcon(id)}</span>
          <span className={styles.label}>{label}</span>
        </button>
      ))}
    </nav>
  );
}

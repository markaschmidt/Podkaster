import type { ReactNode } from "react";
import type { AppTab } from "../../state/appNavigation";
import { AppSideNav } from "./AppSideNav";
import styles from "./AppShell.module.css";

interface AppShellProps {
  activeTab: AppTab;
  onTabChange: (tab: AppTab) => void;
  sidebar: ReactNode;
  children: ReactNode;
}

export function AppShell({
  activeTab,
  onTabChange,
  sidebar,
  children,
}: AppShellProps) {
  return (
    <div className={styles.shell}>
      <header className={styles.topBar}>
        <span className={styles.brand}>Podkaster</span>
      </header>
      <div className={styles.body}>
        <AppSideNav activeTab={activeTab} onTabChange={onTabChange} />
        <div className={styles.content}>
          {sidebar}
          <main className={styles.main}>{children}</main>
        </div>
      </div>
    </div>
  );
}

import type { ReactNode } from "react";
import { SpotifyIcon } from "../icons/SpotifyIcon";
import { TiktokIcon } from "../icons/TiktokIcon";
import { TwitterIcon } from "../icons/TwitterIcon";
import { YoutubeIcon } from "../icons/YoutubeIcon";
import type { IntegrationsState } from "../../types/integrations";
import styles from "./ProjectPublishBar.module.css";

interface ProjectPublishBarProps {
  integrations: IntegrationsState;
  onGoToSettings: () => void;
}

export function ProjectPublishBar({
  integrations,
  onGoToSettings,
}: ProjectPublishBarProps) {
  return (
    <footer className={styles.bar}>
      <span className={styles.label}>Publish</span>
      <div className={styles.actions}>
        <PublishButton
          provider="YouTube"
          connected={integrations.youtube}
          icon={<YoutubeIcon className={styles.iconYoutube} />}
          onGoToSettings={onGoToSettings}
        />
        <PublishButton
          provider="Spotify"
          connected={integrations.spotify}
          icon={<SpotifyIcon className={styles.iconSpotify} />}
          onGoToSettings={onGoToSettings}
        />
        <PublishButton
          provider="TikTok"
          connected={integrations.tiktok}
          icon={<TiktokIcon className={styles.iconTiktok} />}
          onGoToSettings={onGoToSettings}
        />
        <PublishButton
          provider="X"
          connected={integrations.twitter}
          icon={<TwitterIcon className={styles.iconTwitter} />}
          onGoToSettings={onGoToSettings}
        />
      </div>
    </footer>
  );
}

interface PublishButtonProps {
  provider: string;
  connected: boolean;
  icon: ReactNode;
  onGoToSettings: () => void;
}

function PublishButton({
  provider,
  connected,
  icon,
  onGoToSettings,
}: PublishButtonProps) {
  if (!connected) {
    return (
      <button
        type="button"
        className={`${styles.btn} ${styles.btnSetup}`}
        onClick={onGoToSettings}
      >
        {icon}
        <span className={styles.btnText}>
          <span className={styles.btnTitle}>Connect {provider}</span>
          <span className={styles.btnHint}>Set up in Settings</span>
        </span>
      </button>
    );
  }

  return (
    <button
      type="button"
      className={`${styles.btn} ${styles.btnPublish}`}
      disabled
      title="Publishing coming soon"
    >
      {icon}
      <span className={styles.btnText}>
        <span className={styles.btnTitle}>Publish to {provider}</span>
        <span className={styles.btnHint}>Coming soon</span>
      </span>
    </button>
  );
}

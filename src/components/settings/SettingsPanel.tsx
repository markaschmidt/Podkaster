import type { ReactNode } from "react";
import { SpotifyIcon } from "../icons/SpotifyIcon";
import { TiktokIcon } from "../icons/TiktokIcon";
import { TwitterIcon } from "../icons/TwitterIcon";
import { YoutubeIcon } from "../icons/YoutubeIcon";
import type {
  IntegrationProvider,
  IntegrationsState,
} from "../../types/integrations";
import styles from "./SettingsPanel.module.css";

interface SettingsPanelProps {
  integrations: IntegrationsState;
  onConnect: (provider: IntegrationProvider) => void;
  onDisconnect: (provider: IntegrationProvider) => void;
}

export function SettingsPanel({
  integrations,
  onConnect,
  onDisconnect,
}: SettingsPanelProps) {
  return (
    <div className={styles.panel}>
      <header className={styles.header}>
        <h1 className={styles.title}>Settings</h1>
        <p className={styles.subtitle}>
          Connect accounts to publish finished podcasts from your projects.
        </p>
      </header>

      <section className={styles.section}>
        <h2 className={styles.sectionTitle}>Publishing integrations</h2>

        <IntegrationCard
          name="YouTube"
          description="Upload episodes to your YouTube channel."
          connected={integrations.youtube}
          icon={<YoutubeIcon className={styles.brandIconYoutube} />}
          onConnect={() => onConnect("youtube")}
          onDisconnect={() => onDisconnect("youtube")}
        />

        <IntegrationCard
          name="Spotify"
          description="Distribute episodes to Spotify via your podcast host."
          connected={integrations.spotify}
          icon={<SpotifyIcon className={styles.brandIconSpotify} />}
          onConnect={() => onConnect("spotify")}
          onDisconnect={() => onDisconnect("spotify")}
        />

        <IntegrationCard
          name="TikTok"
          description="Share clips and highlights on TikTok."
          connected={integrations.tiktok}
          icon={<TiktokIcon className={styles.brandIconTiktok} />}
          onConnect={() => onConnect("tiktok")}
          onDisconnect={() => onDisconnect("tiktok")}
        />

        <IntegrationCard
          name="X"
          description="Post updates and links to episodes on X (Twitter)."
          connected={integrations.twitter}
          icon={<TwitterIcon className={styles.brandIconTwitter} />}
          onConnect={() => onConnect("twitter")}
          onDisconnect={() => onDisconnect("twitter")}
        />
      </section>
    </div>
  );
}

interface IntegrationCardProps {
  name: string;
  description: string;
  connected: boolean;
  icon: ReactNode;
  onConnect: () => void;
  onDisconnect: () => void;
}

function IntegrationCard({
  name,
  description,
  connected,
  icon,
  onConnect,
  onDisconnect,
}: IntegrationCardProps) {
  return (
    <div className={styles.card}>
      <div className={styles.cardIcon}>{icon}</div>
      <div className={styles.cardBody}>
        <div className={styles.cardHeader}>
          <h3 className={styles.cardName}>{name}</h3>
          <span
            className={`${styles.badge} ${
              connected ? styles.badgeConnected : styles.badgeDisconnected
            }`}
          >
            {connected ? "Connected" : "Not connected"}
          </span>
        </div>
        <p className={styles.cardDescription}>{description}</p>
      </div>
      <div className={styles.cardActions}>
        {connected ? (
          <button
            type="button"
            className={styles.btnSecondary}
            onClick={onDisconnect}
          >
            Disconnect
          </button>
        ) : (
          <button type="button" className={styles.btnPrimary} onClick={onConnect}>
            Connect {name}
          </button>
        )}
      </div>
    </div>
  );
}

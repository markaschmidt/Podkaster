export type IntegrationProvider = "youtube" | "spotify" | "tiktok" | "twitter";

export interface IntegrationsState {
  youtube: boolean;
  spotify: boolean;
  tiktok: boolean;
  twitter: boolean;
}

export const DEFAULT_INTEGRATIONS: IntegrationsState = {
  youtube: false,
  spotify: false,
  tiktok: false,
  twitter: false,
};

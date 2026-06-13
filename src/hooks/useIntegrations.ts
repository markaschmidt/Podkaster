import { useCallback, useEffect, useState } from "react";
import {
  DEFAULT_INTEGRATIONS,
  type IntegrationProvider,
  type IntegrationsState,
} from "../types/integrations";

const STORAGE_KEY = "podkaster-integrations";

function readStored(): IntegrationsState {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return DEFAULT_INTEGRATIONS;
    const parsed = JSON.parse(raw) as Partial<IntegrationsState>;
    return {
      youtube: Boolean(parsed.youtube),
      spotify: Boolean(parsed.spotify),
      tiktok: Boolean(parsed.tiktok),
      twitter: Boolean(parsed.twitter),
    };
  } catch {
    return DEFAULT_INTEGRATIONS;
  }
}

export function useIntegrations() {
  const [integrations, setIntegrations] = useState<IntegrationsState>(readStored);

  useEffect(() => {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(integrations));
  }, [integrations]);

  const setConnected = useCallback(
    (provider: IntegrationProvider, connected: boolean) => {
      setIntegrations((prev) => ({ ...prev, [provider]: connected }));
    },
    []
  );

  return { integrations, setConnected };
}

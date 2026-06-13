import { openUrl } from "@tauri-apps/plugin-opener";

/** Open http(s) links in the system browser (required in Tauri webview). */
export async function openExternalUrl(url: string): Promise<void> {
  if (!url) return;
  try {
    await openUrl(url);
  } catch {
    window.open(url, "_blank", "noopener,noreferrer");
  }
}

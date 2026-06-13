import type { InvokeError } from "../types/podkaster";

export function parseInvokeError(err: unknown): InvokeError {
  const raw =
    typeof err === "string"
      ? err
      : err instanceof Error
        ? err.message
        : String(err);

  try {
    const parsed = JSON.parse(raw) as Partial<InvokeError>;
    if (parsed && typeof parsed.message === "string") {
      return {
        message: parsed.message,
        status: parsed.status ?? null,
        kind: parsed.kind ?? "unknown",
      };
    }
  } catch {
    // not JSON
  }

  return {
    message: raw || "An unexpected error occurred",
    status: null,
    kind: "unknown",
  };
}

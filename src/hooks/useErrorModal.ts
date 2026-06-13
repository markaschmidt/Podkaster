import { useCallback, useState } from "react";
import { parseInvokeError } from "../utils/parseInvokeError";
import type { InvokeError } from "../types/podkaster";

export type ErrorModalVariant = "error" | "warning";

export interface ErrorModalState {
  open: boolean;
  variant: ErrorModalVariant;
  title: string;
  message: string;
  status: number | null;
  kind: string;
}

const CLOSED: ErrorModalState = {
  open: false,
  variant: "error",
  title: "",
  message: "",
  status: null,
  kind: "",
};

function titleForKind(kind: string, status: number | null): string {
  if (kind === "network") return "Connection problem";
  if (kind === "not_found" || status === 404) return "Not found";
  if (kind === "unavailable" || status === 503) return "Service unavailable";
  if (kind === "upstream" || status === 502) return "Upstream error";
  if (kind === "validation" || status === 422) return "Invalid request";
  if (kind === "server") return "Server error";
  return "Something went wrong";
}

function variantForKind(kind: string, status: number | null): ErrorModalVariant {
  if (kind === "network" || status === 503) return "warning";
  return "error";
}

export function useErrorModal() {
  const [state, setState] = useState<ErrorModalState>(CLOSED);

  const showError = useCallback((err: unknown, title?: string) => {
    const parsed: InvokeError = parseInvokeError(err);
    setState({
      open: true,
      variant: variantForKind(parsed.kind, parsed.status),
      title: title ?? titleForKind(parsed.kind, parsed.status),
      message: parsed.message,
      status: parsed.status,
      kind: parsed.kind,
    });
  }, []);

  const showWarning = useCallback((message: string, title = "Warning") => {
    setState({
      open: true,
      variant: "warning",
      title,
      message,
      status: null,
      kind: "warning",
    });
  }, []);

  const close = useCallback(() => setState(CLOSED), []);

  return { errorModal: state, showError, showWarning, closeErrorModal: close };
}

import type { ErrorModalState } from "../../hooks/useErrorModal";
import { Modal } from "./Modal";
import { ErrorIcon, WarningIcon } from "./ErrorIcons";
import styles from "./ErrorModal.module.css";

interface ErrorModalProps {
  state: ErrorModalState;
  onClose: () => void;
}

export function ErrorModal({ state, onClose }: ErrorModalProps) {
  const isWarning = state.variant === "warning";

  return (
    <Modal
      open={state.open}
      title={state.title}
      onClose={onClose}
      footer={
        <button type="button" className={styles.btnDismiss} onClick={onClose}>
          Dismiss
        </button>
      }
    >
      <div className={styles.iconWrap}>
        {isWarning ? (
          <WarningIcon className={styles.iconWarning} />
        ) : (
          <ErrorIcon className={styles.iconError} />
        )}
      </div>
      <p className={styles.message}>{state.message}</p>
      {(state.status !== null || state.kind) && (
        <div className={styles.meta}>
          {state.status !== null && <span>HTTP {state.status}</span>}
          {state.status !== null && state.kind ? " · " : null}
          {state.kind && <span>{state.kind}</span>}
        </div>
      )}
    </Modal>
  );
}

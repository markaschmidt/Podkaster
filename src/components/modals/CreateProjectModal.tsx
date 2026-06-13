import { useCallback, useEffect, useState } from "react";
import type { CreateProjectValues } from "../../types/projectForm";
import { EMPTY_CREATE_PROJECT } from "../../types/projectForm";
import { Modal } from "./Modal";
import styles from "./CreateProjectModal.module.css";

export interface CreateProjectModalProps {
  open: boolean;
  initialTitle?: string;
  initialDescription?: string;
  submitting?: boolean;
  error?: string | null;
  onClose: () => void;
  onSubmit: (values: CreateProjectValues) => void;
}

export function CreateProjectModal({
  open,
  initialTitle = "",
  initialDescription = "",
  submitting = false,
  error,
  onClose,
  onSubmit,
}: CreateProjectModalProps) {
  const [values, setValues] = useState<CreateProjectValues>(EMPTY_CREATE_PROJECT);

  useEffect(() => {
    if (open) {
      setValues({
        title: initialTitle,
        description: initialDescription,
      });
    }
  }, [open, initialTitle, initialDescription]);

  const handleSubmit = useCallback(() => {
    const title = values.title.trim();
    if (!title) return;
    onSubmit({
      title,
      description: values.description.trim(),
    });
  }, [values, onSubmit]);

  const canSubmit = values.title.trim().length > 0 && !submitting;

  return (
    <Modal
      open={open}
      title="New project"
      subtitle="Saved locally on your device."
      onClose={onClose}
      footer={
        <>
          <button
            type="button"
            className={styles.btnSecondary}
            onClick={onClose}
            disabled={submitting}
          >
            Cancel
          </button>
          <button
            type="button"
            className={styles.btnPrimary}
            onClick={handleSubmit}
            disabled={!canSubmit}
          >
            {submitting ? "Creating…" : "Create project"}
          </button>
        </>
      }
    >
      <form
        onSubmit={(e) => {
          e.preventDefault();
          handleSubmit();
        }}
      >
        <div className={styles.field}>
          <label className={styles.label} htmlFor="project-title">
            Title
          </label>
          <input
            id="project-title"
            className={styles.input}
            type="text"
            placeholder="Episode or series name"
            value={values.title}
            disabled={submitting}
            autoFocus
            onChange={(e) =>
              setValues((v) => ({ ...v, title: e.target.value }))
            }
          />
        </div>
        <div className={styles.field}>
          <label className={styles.label} htmlFor="project-description">
            Description <span className={styles.optional}>(optional)</span>
          </label>
          <textarea
            id="project-description"
            className={styles.textarea}
            placeholder="Notes, angle, or audience for this podcast…"
            value={values.description}
            disabled={submitting}
            onChange={(e) =>
              setValues((v) => ({ ...v, description: e.target.value }))
            }
          />
        </div>
        {error && <p className={styles.error}>{error}</p>}
      </form>
    </Modal>
  );
}

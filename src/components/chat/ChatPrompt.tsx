import { useCallback, useRef, useState } from "react";
import styles from "./ChatPrompt.module.css";

interface ChatPromptProps {
  onSubmit: (message: string) => void;
  disabled?: boolean;
}

export function ChatPrompt({ onSubmit, disabled }: ChatPromptProps) {
  const [value, setValue] = useState("");
  const textareaRef = useRef<HTMLTextAreaElement>(null);

  const resize = useCallback(() => {
    const el = textareaRef.current;
    if (!el) return;
    el.style.height = "auto";
    el.style.height = `${Math.min(el.scrollHeight, 160)}px`;
  }, []);

  const submit = useCallback(() => {
    const trimmed = value.trim();
    if (!trimmed || disabled) return;
    onSubmit(trimmed);
    setValue("");
    if (textareaRef.current) {
      textareaRef.current.style.height = "auto";
    }
  }, [value, disabled, onSubmit]);

  return (
    <div className={styles.wrap}>
      <div className={styles.inner}>
        <p className={styles.hint}>
          Describe the podcast episode you want to create, or select a paper from
          the feed.
        </p>
        <form
          className={styles.form}
          onSubmit={(e) => {
            e.preventDefault();
            submit();
          }}
        >
          <textarea
            ref={textareaRef}
            className={styles.textarea}
            rows={1}
            placeholder="Message Podkaster…"
            value={value}
            disabled={disabled}
            onChange={(e) => {
              setValue(e.target.value);
              resize();
            }}
            onKeyDown={(e) => {
              if (e.key === "Enter" && !e.shiftKey) {
                e.preventDefault();
                submit();
              }
            }}
          />
          <button
            type="submit"
            className={styles.send}
            disabled={disabled || !value.trim()}
            aria-label="Send"
          >
            ↑
          </button>
        </form>
      </div>
    </div>
  );
}

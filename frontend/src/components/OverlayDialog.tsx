import { useEffect, useRef, type ReactNode } from "react";
import { sharedOverlayStack } from "../overlayStack";

interface OverlayDialogProps {
  id: string;
  title: string;
  open: boolean;
  onClose: () => void;
  children: ReactNode;
}

export function OverlayDialog({ id, title, open, onClose, children }: OverlayDialogProps) {
  const closeButtonRef = useRef<HTMLButtonElement | null>(null);
  const previousFocusRef = useRef<HTMLElement | null>(null);

  useEffect(() => {
    if (!open) return;
    previousFocusRef.current =
      document.activeElement instanceof HTMLElement ? document.activeElement : null;

    const unregister = sharedOverlayStack.push({ id, onClose });
    closeButtonRef.current?.focus();

    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape" && sharedOverlayStack.isTopmost(id)) {
        event.preventDefault();
        sharedOverlayStack.handleEscape();
      }
    };
    window.addEventListener("keydown", onKeyDown);

    return () => {
      window.removeEventListener("keydown", onKeyDown);
      unregister();
      previousFocusRef.current?.focus();
    };
  }, [id, open, onClose]);

  if (!open) return null;

  return (
    <div className="overlay-backdrop" role="presentation">
      <div
        className="overlay-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby={`${id}-title`}
      >
        <div className="overlay-header">
          <h2 id={`${id}-title`}>{title}</h2>
          <button
            ref={closeButtonRef}
            id={`${id}-close`}
            type="button"
            onClick={onClose}
          >
            Close
          </button>
        </div>
        <div className="overlay-body">{children}</div>
      </div>
    </div>
  );
}

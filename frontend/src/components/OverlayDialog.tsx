import { X } from "lucide-react";
import { useEffect, useRef, type ReactNode } from "react";
import { sharedOverlayStack } from "../overlayStack";

interface OverlayDialogProps {
  id: string;
  title: string;
  open: boolean;
  onClose: () => void;
  footer?: ReactNode;
  children: ReactNode;
}

const FOCUSABLE_SELECTOR =
  'button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

export function OverlayDialog({
  id,
  title,
  open,
  onClose,
  footer,
  children,
}: OverlayDialogProps) {
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const closeButtonRef = useRef<HTMLButtonElement | null>(null);
  const previousFocusRef = useRef<HTMLElement | null>(null);

  useEffect(() => {
    if (!open) return;
    previousFocusRef.current =
      document.activeElement instanceof HTMLElement ? document.activeElement : null;

    const unregister = sharedOverlayStack.push({ id, onClose });
    closeButtonRef.current?.focus();

    const onKeyDown = (event: KeyboardEvent) => {
      if (!sharedOverlayStack.isTopmost(id)) return;
      if (event.key === "Escape") {
        event.preventDefault();
        sharedOverlayStack.handleEscape();
        return;
      }
      if (event.key === "Tab" && dialogRef.current) {
        const focusables = Array.from(
          dialogRef.current.querySelectorAll<HTMLElement>(FOCUSABLE_SELECTOR),
        );
        if (focusables.length === 0) return;
        const first = focusables[0];
        const last = focusables[focusables.length - 1];
        if (event.shiftKey && document.activeElement === first) {
          event.preventDefault();
          last.focus();
        } else if (!event.shiftKey && document.activeElement === last) {
          event.preventDefault();
          first.focus();
        }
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
        ref={dialogRef}
        id={id}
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
            className="btn btn-ghost btn-icon btn-sm"
            aria-label="Close"
            onClick={onClose}
          >
            <X aria-hidden="true" />
          </button>
        </div>
        <div className="overlay-body">{children}</div>
        {footer && <div className="overlay-footer">{footer}</div>}
      </div>
    </div>
  );
}

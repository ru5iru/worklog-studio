import {
  AlertCircle,
  AlertTriangle,
  CheckCircle2,
  Info,
  Loader2,
} from "lucide-react";
import type { ButtonHTMLAttributes, ReactNode } from "react";
import { OverlayDialog } from "../OverlayDialog";

export type ButtonVariant = "default" | "primary" | "ghost" | "danger" | "danger-solid";
export type ButtonSize = "default" | "sm" | "lg";

export interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: ButtonVariant;
  size?: ButtonSize;
  iconOnly?: boolean;
  loading?: boolean;
}

export function Button({
  variant = "default",
  size = "default",
  iconOnly = false,
  loading = false,
  disabled,
  className = "",
  type = "button",
  children,
  ...rest
}: ButtonProps) {
  const classes = [
    "btn",
    variant === "primary" ? "btn-primary" : "",
    variant === "ghost" ? "btn-ghost" : "",
    variant === "danger" ? "btn-danger" : "",
    variant === "danger-solid" ? "btn-danger-solid" : "",
    size === "sm" ? "btn-sm" : "",
    size === "lg" ? "btn-lg" : "",
    iconOnly ? "btn-icon" : "",
    className,
  ]
    .filter(Boolean)
    .join(" ");

  return (
    <button type={type} className={classes} disabled={disabled || loading} {...rest}>
      {loading && <Loader2 aria-hidden="true" />}
      {children}
    </button>
  );
}

export interface FieldProps {
  label: string;
  htmlFor: string;
  help?: string;
  error?: string;
  children: ReactNode;
}

export function Field({ label, htmlFor, help, error, children }: FieldProps) {
  return (
    <div className="field">
      <label className="field-label" htmlFor={htmlFor}>
        {label}
      </label>
      {children}
      {error ? (
        <span className="field-error" role="alert">
          {error}
        </span>
      ) : help ? (
        <span className="field-help">{help}</span>
      ) : null}
    </div>
  );
}

export interface SegmentedOption<T extends string> {
  value: T;
  label: string;
  count?: number;
  id?: string;
}

export interface SegmentedControlProps<T extends string> {
  ariaLabel: string;
  value: T;
  options: Array<SegmentedOption<T>>;
  onChange: (next: T) => void;
}

export function SegmentedControl<T extends string>({
  ariaLabel,
  value,
  options,
  onChange,
}: SegmentedControlProps<T>) {
  return (
    <div className="seg" role="group" aria-label={ariaLabel}>
      {options.map((opt) => (
        <button
          key={opt.value}
          id={opt.id}
          type="button"
          className="seg-btn"
          aria-pressed={value === opt.value}
          onClick={() => onChange(opt.value)}
        >
          <span>{opt.label}</span>
          {typeof opt.count === "number" && <span className="count-pill">{opt.count}</span>}
        </button>
      ))}
    </div>
  );
}

export function KeyBadge({ children, className = "" }: { children: ReactNode; className?: string }) {
  return <span className={`key-badge ${className}`.trim()}>{children}</span>;
}

export type SemanticTone = "neutral" | "accent" | "ok" | "warn" | "err";

export function StatusBadge({
  tone = "neutral",
  children,
}: {
  tone?: SemanticTone;
  children: ReactNode;
}) {
  const toneClass = tone === "neutral" ? "" : `tone-${tone}`;
  return (
    <span className={`status-badge ${toneClass}`.trim()}>
      <span className="dot" aria-hidden="true" />
      <span>{children}</span>
    </span>
  );
}

export interface PanelProps {
  id?: string;
  title?: string;
  subtitle?: string;
  actions?: ReactNode;
  children: ReactNode;
  noBodyPad?: boolean;
}

export function Panel({ id, title, subtitle, actions, children, noBodyPad = false }: PanelProps) {
  return (
    <section id={id} className="panel">
      {(title || actions) && (
        <div className="panel-header">
          <div className="panel-title-group">
            {title && <h2>{title}</h2>}
            {subtitle && <span className="panel-subtitle">{subtitle}</span>}
          </div>
          {actions && <div className="btn-row">{actions}</div>}
        </div>
      )}
      {noBodyPad ? children : <div className="panel-body">{children}</div>}
    </section>
  );
}

export type BannerTone = "info" | "ok" | "warn" | "err";

export function Banner({
  id,
  tone = "info",
  children,
}: {
  id?: string;
  tone?: BannerTone;
  children: ReactNode;
}) {
  const Icon =
    tone === "ok"
      ? CheckCircle2
      : tone === "warn"
        ? AlertTriangle
        : tone === "err"
          ? AlertCircle
          : Info;
  const role = tone === "err" || tone === "warn" ? "alert" : "status";
  return (
    <div id={id} className={`banner banner-${tone}`} role={role} aria-live="polite">
      <Icon aria-hidden="true" />
      <div>{children}</div>
    </div>
  );
}

export function EmptyState({
  icon,
  title,
  description,
  action,
}: {
  icon?: ReactNode;
  title: string;
  description?: string;
  action?: ReactNode;
}) {
  return (
    <div className="empty-state">
      {icon}
      <strong>{title}</strong>
      {description && <span>{description}</span>}
      {action}
    </div>
  );
}

export interface ConfirmDialogProps {
  id: string;
  title: string;
  open: boolean;
  onCancel: () => void;
  onConfirm: () => void;
  confirmLabel: string;
  cancelLabel?: string;
  confirmId?: string;
  cancelId?: string;
  destructive?: boolean;
  busy?: boolean;
  children: ReactNode;
}

export function ConfirmDialog({
  id,
  title,
  open,
  onCancel,
  onConfirm,
  confirmLabel,
  cancelLabel = "Cancel",
  confirmId,
  cancelId,
  destructive = false,
  busy = false,
  children,
}: ConfirmDialogProps) {
  return (
    <OverlayDialog
      id={id}
      title={title}
      open={open}
      onClose={onCancel}
      footer={
        <>
          <Button id={cancelId} variant="default" onClick={onCancel} disabled={busy}>
            {cancelLabel}
          </Button>
          <Button
            id={confirmId}
            variant={destructive ? "danger-solid" : "primary"}
            loading={busy}
            onClick={onConfirm}
          >
            {confirmLabel}
          </Button>
        </>
      }
    >
      {children}
    </OverlayDialog>
  );
}

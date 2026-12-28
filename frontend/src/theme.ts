import { emit, listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useState } from "react";
import { hasNativeRuntime } from "./bridge";

export type ThemePreference = "dark" | "light" | "system";
export type ResolvedTheme = "dark" | "light";

export const THEME_CHANGED_EVENT = "worklog://theme-changed";
export const THEME_REQUEST_EVENT = "worklog://theme-request";

export interface ThemePayload {
  preference: ThemePreference;
  resolved: ResolvedTheme;
}

export function getSystemTheme(): ResolvedTheme {
  if (typeof window !== "undefined" && typeof window.matchMedia === "function") {
    return window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
  }
  return "dark";
}

export function resolveTheme(
  preference: ThemePreference,
  systemTheme: ResolvedTheme = getSystemTheme(),
): ResolvedTheme {
  return preference === "system" ? systemTheme : preference;
}

export function applyThemeToDocument(resolved: ResolvedTheme): void {
  if (typeof document === "undefined") return;
  const root = document.documentElement;
  root.dataset.theme = resolved;
  root.classList.toggle("dark", resolved === "dark");
  root.classList.toggle("light", resolved === "light");
  root.style.colorScheme = resolved;
}

/**
 * Session-only theme state (JWD-126 stand-in; durable preference storage and
 * restart persistence are owned by JWD-043). Keeps state strictly in memory,
 * never recreates the native timer, and never issues provider network requests.
 */
export function useThemeController(role: "main" | "secondary") {
  const [preference, setPreferenceState] = useState<ThemePreference>("dark");
  const [resolved, setResolved] = useState<ResolvedTheme>(() => resolveTheme("dark"));

  const applyAndBroadcast = useCallback(
    (nextPref: ThemePreference, broadcast: boolean) => {
      const nextResolved = resolveTheme(nextPref);
      setPreferenceState(nextPref);
      setResolved(nextResolved);
      applyThemeToDocument(nextResolved);
      if (broadcast && hasNativeRuntime()) {
        void emit<ThemePayload>(THEME_CHANGED_EVENT, {
          preference: nextPref,
          resolved: nextResolved,
        });
      }
    },
    [],
  );

  // Apply initial theme on mount.
  useEffect(() => {
    applyThemeToDocument(resolved);
  }, [resolved]);

  // React to OS prefers-color-scheme changes when in "system" mode.
  useEffect(() => {
    if (typeof window === "undefined" || typeof window.matchMedia !== "function") return;
    const mq = window.matchMedia("(prefers-color-scheme: light)");
    const onChange = () => {
      if (preference === "system") {
        applyAndBroadcast("system", role === "main");
      }
    };
    mq.addEventListener("change", onChange);
    return () => mq.removeEventListener("change", onChange);
  }, [preference, role, applyAndBroadcast]);

  // Cross-window Tauri event synchronization between main and floating/child windows.
  useEffect(() => {
    if (!hasNativeRuntime()) return;
    let active = true;
    const unlisteners: Array<() => void> = [];

    void (async () => {
      if (role === "main") {
        const unReq = await listen(THEME_REQUEST_EVENT, () => {
          if (!active) return;
          void emit<ThemePayload>(THEME_CHANGED_EVENT, {
            preference,
            resolved: resolveTheme(preference),
          });
        });
        if (active) unlisteners.push(unReq);
        else unReq();
      } else {
        const unChg = await listen<ThemePayload>(THEME_CHANGED_EVENT, (event) => {
          if (!active || !event.payload) return;
          setPreferenceState(event.payload.preference);
          setResolved(event.payload.resolved);
          applyThemeToDocument(event.payload.resolved);
        });
        if (active) {
          unlisteners.push(unChg);
          void emit(THEME_REQUEST_EVENT, {});
        } else {
          unChg();
        }
      }
    })();

    return () => {
      active = false;
      for (const un of unlisteners) un();
    };
  }, [role, preference]);

  const setPreference = useCallback(
    (nextPref: ThemePreference) => {
      applyAndBroadcast(nextPref, role === "main");
    },
    [applyAndBroadcast, role],
  );

  return { preference, resolved, setPreference };
}

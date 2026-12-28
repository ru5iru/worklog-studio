import { describe, expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";

const controlsPath = resolve(import.meta.dir, "../src/components/ui/Controls.tsx");
const overlayPath = resolve(import.meta.dir, "../src/components/OverlayDialog.tsx");
const lucideNoticePath = resolve(import.meta.dir, "../public/notices/lucide-react-LICENSE.txt");

describe("JWD-127 reusable presentation controls contract", () => {
  test("Controls.tsx stays strictly presentational with zero bridge/network/storage imports", () => {
    const src = readFileSync(controlsPath, "utf-8");
    expect(src).not.toContain("../bridge");
    expect(src).not.toContain("@tauri-apps");
    expect(src).not.toContain("fetch(");
    expect(src).not.toContain("localStorage");
    expect(src).toContain("export function Button");
    expect(src).toContain("export function Field");
    expect(src).toContain("export function SegmentedControl");
    expect(src).toContain("export function KeyBadge");
    expect(src).toContain("export function StatusBadge");
    expect(src).toContain("export function Panel");
    expect(src).toContain("export function Banner");
    expect(src).toContain("export function ConfirmDialog");
  });

  test("OverlayDialog preserves topmost stack Escape handling and Tab focus containment", () => {
    const src = readFileSync(overlayPath, "utf-8");
    expect(src).toContain("sharedOverlayStack.isTopmost");
    expect(src).toContain("sharedOverlayStack.handleEscape");
    expect(src).toContain('event.key === "Tab"');
    expect(src).toContain("previousFocusRef.current?.focus()");
  });

  test("lucide-react ISC license notice is bundled locally", () => {
    expect(existsSync(lucideNoticePath)).toBe(true);
    const notice = readFileSync(lucideNoticePath, "utf-8");
    expect(notice).toContain("ISC License");
  });
});

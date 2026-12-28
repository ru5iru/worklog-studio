import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { resolveTheme } from "../src/theme";

const stylesPath = resolve(import.meta.dir, "../src/styles.css");
const mainPath = resolve(import.meta.dir, "../src/main.tsx");

describe("JWD-126 reference color, typography, and theme contract", () => {
  test("resolveTheme maps explicit and system preferences deterministically", () => {
    expect(resolveTheme("dark", "light")).toBe("dark");
    expect(resolveTheme("light", "dark")).toBe("light");
    expect(resolveTheme("system", "dark")).toBe("dark");
    expect(resolveTheme("system", "light")).toBe("light");
  });

  test("styles.css defines authoritative dark and light HSL token channels", () => {
    const css = readFileSync(stylesPath, "utf-8");
    // Dark channels from jira-time-tracker bc99b2b
    expect(css).toContain("--background: 220.000 35.294% 6.667%;");
    expect(css).toContain("--primary: 218.212 100.000% 64.902%;");
    // Light channels from jira-time-tracker bc99b2b
    expect(css).toContain("--background: 220.000 33.333% 96.471%;");
    expect(css).toContain("--primary: 221.212 83.193% 53.333%;");
    // JetBrains Mono & IBM Plex Sans local font stacks, no IBM Plex Mono or remote URLs
    expect(css).toContain('"IBM Plex Sans"');
    expect(css).toContain('"JetBrains Mono"');
    expect(css).not.toContain("IBM Plex Mono");
    expect(css).not.toMatch(/https?:\/\//i);
    expect(css).toContain("prefers-reduced-motion: reduce");
  });

  test("main.tsx bundles IBM Plex Sans and JetBrains Mono locally without remote assets", () => {
    const mainTsx = readFileSync(mainPath, "utf-8");
    expect(mainTsx).toContain("@fontsource/ibm-plex-sans/latin-400.css");
    expect(mainTsx).toContain("@fontsource/jetbrains-mono/latin-400.css");
    expect(mainTsx).toContain("@fontsource/jetbrains-mono/latin-600.css");
    expect(mainTsx).not.toContain("ibm-plex-mono");
    expect(mainTsx).not.toMatch(/https?:\/\//i);
  });
});

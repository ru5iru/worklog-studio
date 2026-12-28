import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const appPath = resolve(import.meta.dir, "../src/App.tsx");
const personalPath = resolve(import.meta.dir, "../src/components/PersonalWorkspace.tsx");
const jiraPath = resolve(import.meta.dir, "../src/components/JiraWorkspace.tsx");

describe("JWD-128..130 product copy and native timer presentation invariants", () => {
  test("product workspaces contain no raw JWD task IDs in user-facing copy", () => {
    const personal = readFileSync(personalPath, "utf-8");
    const jira = readFileSync(jiraPath, "utf-8");
    expect(personal).not.toMatch(/JWD-\d{3}/);
    expect(jira).not.toMatch(/JWD-\d{3}/);
  });

  test("main and floating timer views both synchronize theme and consume Rust elapsedWorkSecs", () => {
    const app = readFileSync(appPath, "utf-8");
    const personal = readFileSync(personalPath, "utf-8");
    expect(app).toContain('useThemeController("main")');
    expect(app).toContain('useThemeController("secondary")');
    expect(app).toContain("timer.elapsedWorkSecs");
    expect(personal).toContain("activeTimer.elapsedWorkSecs");
    expect(personal).toContain("ConfirmDialog");
    expect(personal).toContain("Save locally and quit");
    expect(personal).toContain("Pause and quit");
  });
});

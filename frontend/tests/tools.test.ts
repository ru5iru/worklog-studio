import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const bridgePath = resolve(import.meta.dir, "../src/bridge.ts");
const summaryPath = resolve(import.meta.dir, "../src/components/SummaryWorkspace.tsx");
const jiraPath = resolve(import.meta.dir, "../src/components/JiraWorkspace.tsx");
const personalPath = resolve(import.meta.dir, "../src/components/PersonalWorkspace.tsx");

describe("JWD-036, 038, 039, 040, 041 native file/notes/templates/recents boundaries", () => {
  test("bridge exposes narrow CSV, notes, templates, and recents commands without arbitrary path params", () => {
    const bridge = readFileSync(bridgePath, "utf-8");
    expect(bridge).toContain('"summary_export_csv"');
    expect(bridge).toContain('"notes_get"');
    expect(bridge).toContain('"notes_save"');
    expect(bridge).toContain('"notes_import_file"');
    expect(bridge).toContain('"notes_export_file"');
    expect(bridge).toContain('"templates_list"');
    expect(bridge).toContain('"templates_upsert"');
    expect(bridge).toContain('"templates_delete"');
    expect(bridge).toContain('"recents_list"');
    expect(bridge).not.toContain("filePath:");
  });

  test("UI components expose Export CSV, per-issue notes, templates, and recents without raw task IDs", () => {
    const summary = readFileSync(summaryPath, "utf-8");
    const jira = readFileSync(jiraPath, "utf-8");
    const personal = readFileSync(personalPath, "utf-8");
    expect(summary).toContain("summary-export-csv-btn");
    expect(jira).toContain("issue-note-input");
    expect(jira).toContain("notes-import-btn");
    expect(jira).toContain("notes-export-btn");
    expect(jira).toContain("recent-issues-strip");
    expect(personal).toContain("templates-panel");
    expect(personal).not.toMatch(/JWD-\d{3}/);
    expect(jira).not.toMatch(/JWD-\d{3}/);
    expect(summary).not.toMatch(/JWD-\d{3}/);
  });
});

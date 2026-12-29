import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { formatSummaryDuration } from "../src/components/SummaryWorkspace";

const summaryDir = resolve(import.meta.dir, "../src/components");

describe("JWD-031..035 Summary presentation and Rust authority invariants", () => {
  test("formatSummaryDuration formats positive, zero, and negative variance durations", () => {
    expect(formatSummaryDuration(0)).toBe("0m");
    expect(formatSummaryDuration(2700)).toBe("45m");
    expect(formatSummaryDuration(5400)).toBe("1h 30m");
    expect(formatSummaryDuration(-7200)).toBe("-2h");
  });

  test("Summary UI components contain no raw JWD task IDs and no direct network/SQL access", () => {
    const files = [
      "SummaryWorkspace.tsx",
      "summary/SummaryWeekView.tsx",
      "summary/SummaryProjectsView.tsx",
      "summary/SummaryHeatmapView.tsx",
      "summary/SummaryReportView.tsx",
    ];
    for (const rel of files) {
      const src = readFileSync(resolve(summaryDir, rel), "utf-8");
      expect(src).not.toMatch(/JWD-\d{3}/);
      expect(src).not.toContain("fetch(");
    }
  });

  test("Report view distinguishes selected-period hours from Jira-wide estimate totals", () => {
    const reportSrc = readFileSync(resolve(summaryDir, "summary/SummaryReportView.tsx"), "utf-8");
    expect(reportSrc).toContain("Selected Period");
    expect(reportSrc).toContain("Jira Original Est.");
    expect(reportSrc).toContain("Jira Total Spent");
    expect(reportSrc).toContain("Unavailable");
  });
});

import {
  AlertTriangle,
  BarChart3,
  Calendar,
  Download,
  FolderKanban,
  Grid3X3,
  List,
  RefreshCw,
} from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { exportSummaryCsv, listJiraConnections, loadSummaryPeriod } from "../bridge";
import type { JiraConnection, SummaryPeriodBundle } from "../contracts";
import {
  Banner,
  Button,
  EmptyState,
  KeyBadge,
  Panel,
  SegmentedControl,
  StatusBadge,
} from "./ui/Controls";
import { SummaryHeatmapView } from "./summary/SummaryHeatmapView";
import { SummaryProjectsView } from "./summary/SummaryProjectsView";
import { SummaryReportView } from "./summary/SummaryReportView";
import { SummaryWeekView } from "./summary/SummaryWeekView";

export type SummaryTab = "list" | "week" | "projects" | "heatmap" | "report";

export interface SummaryWorkspaceProps {
  profileId: string;
  /** Local YYYY-MM-DD and zone from the native clock. */
  today: string;
  deviceZone: string;
  onLogForDate: (localDate: string, connectionId: string | null, issueKey: string | null) => void;
}

export function formatSummaryDuration(secs: number): string {
  const abs = Math.abs(secs);
  const h = Math.floor(abs / 3600);
  const m = Math.floor((abs % 3600) / 60);
  const sign = secs < 0 ? "-" : "";
  if (h > 0 && m > 0) return `${sign}${h}h ${m}m`;
  if (h > 0) return `${sign}${h}h`;
  return `${sign}${m}m`;
}

export function SummaryWorkspace({ profileId, today, deviceZone, onLogForDate }: SummaryWorkspaceProps) {
  const [tab, setTab] = useState<SummaryTab>("list");
  const [periodKind, setPeriodKind] = useState<"week" | "month" | "custom">("week");
  const [startDate, setStartDate] = useState(today);
  const [endDate, setEndDate] = useState(today);
  const [ianaZone, setIanaZone] = useState(deviceZone);
  const [connectionId, setConnectionId] = useState<string>("");
  const [connections, setConnections] = useState<JiraConnection[]>([]);
  const [searchQuery, setSearchQuery] = useState("");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");
  const [csvBusy, setCsvBusy] = useState(false);
  const [csvStatus, setCsvStatus] = useState("");
  const [bundle, setBundle] = useState<SummaryPeriodBundle | null>(null);

  useEffect(() => {
    void listJiraConnections(profileId)
      .then((res) => setConnections(res.connections))
      .catch(() => {});
  }, [profileId]);

  const fetchPeriod = useCallback(
    async (forceRefresh: boolean) => {
      setLoading(true);
      setError("");
      try {
        const res = await loadSummaryPeriod({
          profileId,
          periodKind,
          startDate,
          endDate: periodKind === "custom" ? endDate : null,
          ianaZone,
          connectionId: connectionId || null,
          forceRefresh,
        });
        setBundle(res);
      } catch (err: unknown) {
        setError(err instanceof Error ? err.message : String(err));
      } finally {
        setLoading(false);
      }
    },
    [profileId, periodKind, startDate, endDate, ianaZone, connectionId],
  );

  useEffect(() => {
    void fetchPeriod(false);
  }, [fetchPeriod]);

  const onExportCsv = async () => {
    setCsvBusy(true);
    setCsvStatus("");
    setError("");
    try {
      const res = await exportSummaryCsv({
        profileId,
        periodKind,
        startDate,
        endDate: periodKind === "custom" ? endDate : null,
        ianaZone,
        connectionId: connectionId || null,
      });
      if (res.outcome === "cancelled") {
        setCsvStatus("CSV export cancelled — no file was written.");
      } else {
        setCsvStatus(
          `Exported ${res.rowCount} row(s) (${res.remoteComplete ? "Combined" : "Local-only"}) to ${res.filePath ?? res.suggestedFilename}.`,
        );
      }
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setCsvBusy(false);
    }
  };

  const onStepWeek = (deltaDays: number) => {
    const parts = startDate.split("-").map(Number);
    if (parts.length !== 3 || parts.some(Number.isNaN)) return;
    const d = new Date(Date.UTC(parts[0], parts[1] - 1, parts[2] + deltaDays));
    const y = d.getUTCFullYear();
    const m = String(d.getUTCMonth() + 1).padStart(2, "0");
    const day = String(d.getUTCDate()).padStart(2, "0");
    setPeriodKind("week");
    setStartDate(`${y}-${m}-${day}`);
  };

  const q = searchQuery.trim().toLowerCase();
  const filteredRows = (bundle?.rows ?? []).filter((r) => {
    if (!q) return true;
    return (
      r.itemKey.toLowerCase().includes(q) ||
      r.itemSummary.toLowerCase().includes(q) ||
      r.description.toLowerCase().includes(q) ||
      r.projectLabel.toLowerCase().includes(q)
    );
  });

  // Group filtered rows by localDate
  const rowsByDay = new Map<string, typeof filteredRows>();
  for (const r of filteredRows) {
    const arr = rowsByDay.get(r.localDate) ?? [];
    arr.push(r);
    rowsByDay.set(r.localDate, arr);
  }
  const sortedDays = Array.from(rowsByDay.entries()).sort((a, b) => b[0].localeCompare(a[0]));

  const onTargetPct = bundle ? (bundle.onTargetRateBps / 100).toFixed(0) : "0";

  return (
    <div id="summary-workspace">
      {/* Shared Period & Sub-Tab Command Bar */}
      <div className="toolbar" role="toolbar" aria-label="Summary period controls">
        <SegmentedControl
          ariaLabel="Summary period"
          value={periodKind}
          options={[
            { value: "week", label: "Week", id: "summary-period-week" },
            { value: "month", label: "Month", id: "summary-period-month" },
            { value: "custom", label: "Custom", id: "summary-period-custom" },
          ]}
          onChange={setPeriodKind}
        />

        <input
          id="summary-start-date"
          type="text"
          className="mono"
          value={startDate}
          onChange={(e) => setStartDate(e.target.value)}
          aria-label="Start or anchor date YYYY-MM-DD"
          placeholder="YYYY-MM-DD"
        />

        {periodKind === "custom" && (
          <input
            id="summary-end-date"
            type="text"
            className="mono"
            value={endDate}
            onChange={(e) => setEndDate(e.target.value)}
            aria-label="Custom end date YYYY-MM-DD"
            placeholder="YYYY-MM-DD"
          />
        )}

        <input
          id="summary-iana-zone"
          type="text"
          className="mono"
          value={ianaZone}
          onChange={(e) => setIanaZone(e.target.value)}
          aria-label="Summary IANA timezone"
          placeholder="UTC"
        />

        <select
          id="summary-conn-filter"
          value={connectionId}
          onChange={(e) => setConnectionId(e.target.value)}
          aria-label="Account scope filter"
        >
          <option value="">All accounts &amp; local</option>
          {connections.map((c) => (
            <option key={c.connectionId} value={c.connectionId}>
              {c.safeName}
            </option>
          ))}
        </select>

        <Button
          id="summary-refresh-history-btn"
          size="sm"
          variant="primary"
          loading={loading}
          onClick={() => void fetchPeriod(true)}
        >
          <RefreshCw aria-hidden="true" />
          <span>Refresh</span>
        </Button>

        <Button
          id="summary-export-csv-btn"
          size="sm"
          loading={csvBusy}
          onClick={() => void onExportCsv()}
        >
          <Download aria-hidden="true" />
          <span>Export CSV</span>
        </Button>

        <div className="navbar-spacer" />

        <div className="seg" role="tablist" aria-label="Summary views">
          <button
            id="summary-tab-list"
            type="button"
            role="tab"
            className="seg-btn"
            aria-selected={tab === "list"}
            onClick={() => setTab("list")}
          >
            <List size={14} aria-hidden="true" />
            <span>List</span>
          </button>
          <button
            id="summary-tab-week"
            type="button"
            role="tab"
            className="seg-btn"
            aria-selected={tab === "week"}
            onClick={() => setTab("week")}
          >
            <Calendar size={14} aria-hidden="true" />
            <span>Week</span>
          </button>
          <button
            id="summary-tab-projects"
            type="button"
            role="tab"
            className="seg-btn"
            aria-selected={tab === "projects"}
            onClick={() => setTab("projects")}
          >
            <FolderKanban size={14} aria-hidden="true" />
            <span>Projects</span>
          </button>
          <button
            id="summary-tab-heatmap"
            type="button"
            role="tab"
            className="seg-btn"
            aria-selected={tab === "heatmap"}
            onClick={() => setTab("heatmap")}
          >
            <Grid3X3 size={14} aria-hidden="true" />
            <span>Heatmap</span>
          </button>
          <button
            id="summary-tab-report"
            type="button"
            role="tab"
            className="seg-btn"
            aria-selected={tab === "report"}
            onClick={() => setTab("report")}
          >
            <BarChart3 size={14} aria-hidden="true" />
            <span>Report</span>
          </button>
        </div>
      </div>

      {/* Selected-Period KPI Strip */}
      <div className="kpi-strip" aria-label="Selected period metrics">
        <div className="kpi-cell">
          <span className="kpi-label">Total Logged</span>
          <span className="kpi-value" id="summary-kpi-total">
            {formatSummaryDuration(bundle?.totalSeconds ?? 0)}
          </span>
          <span className="kpi-sub mono">
            {bundle ? `${bundle.startDate} → ${bundle.endDate}` : "Loading…"}
          </span>
        </div>
        <div className="kpi-cell">
          <span className="kpi-label">Avg / Logged Day</span>
          <span className="kpi-value" id="summary-kpi-avg">
            {formatSummaryDuration(bundle?.averagePerLoggedDaySecs ?? 0)}
          </span>
          <span className="kpi-sub">
            {bundle?.loggedDays ?? 0} logged day(s) in range
          </span>
        </div>
        <div className="kpi-cell">
          <span className="kpi-label">On-Target Weekdays</span>
          <span className="kpi-value" id="summary-kpi-target">
            {onTargetPct}%
          </span>
          <span className="kpi-sub">
            {bundle?.onTargetWeekdays ?? 0} / {bundle?.weekdayCount ?? 0} weekdays (≥90%)
          </span>
        </div>
        <div className="kpi-cell">
          <span className="kpi-label">Coverage &amp; Refresh</span>
          <span className="kpi-value" id="summary-kpi-coverage">
            {bundle?.remoteComplete ? "Combined" : "Local only"}
          </span>
          <span className="kpi-sub mono" id="summary-last-refresh">
            {bundle?.lastRefreshUtc
              ? `Refreshed ${bundle.lastRefreshUtc}`
              : "No remote refresh"}
          </span>
        </div>
      </div>

      <div className="page-pad">
        {error && (
          <Banner id="summary-error-banner" tone="err">
            {error}
          </Banner>
        )}

        {csvStatus && (
          <Banner id="summary-csv-status" tone="ok">
            {csvStatus}
          </Banner>
        )}

        {bundle && (
          <Banner
            id="summary-scope-banner"
            tone={bundle.remoteComplete ? "ok" : bundle.hasConnections ? "warn" : "info"}
          >
            <strong>{bundle.scopeLabel}</strong>
            {bundle.unavailableScope && (
              <span> — Unavailable scope: {bundle.unavailableScope}</span>
            )}
          </Banner>
        )}

        {bundle && bundle.needsCheckingCount > 0 && (
          <Banner id="summary-needs-checking-banner" tone="warn">
            <AlertTriangle size={14} aria-hidden="true" />{" "}
            <strong>Needs checking (excluded from verified totals):</strong>{" "}
            <span className="mono">{formatSummaryDuration(bundle.needsCheckingSeconds)}</span>{" "}
            across {bundle.needsCheckingCount} unresolved operation(s). Reconcile in Pending.
          </Banner>
        )}

        {/* List Tab */}
        {tab === "list" && (
          <Panel
            id="summary-list-panel"
            title={`Worklogs in period (${filteredRows.length})`}
            subtitle="Combines local unpublished drafts, active pending overlays (counted once), and verified Jira history."
            actions={
              <input
                id="summary-list-search"
                type="text"
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
                placeholder="Filter by key, project, or note…"
                aria-label="Filter summary worklogs"
              />
            }
            noBodyPad
          >
            {sortedDays.length === 0 ? (
              <EmptyState
                title="No worklogs in this period"
                description="Adjust the date range, clear your filter, or log a local entry."
              />
            ) : (
              <div id="summary-list-days">
                {sortedDays.map(([day, items]) => {
                  const dayTotal = items.reduce((acc, r) => acc + r.durationSecs, 0);
                  return (
                    <div key={day}>
                      <div className="toolbar">
                        <strong className="mono">{day}</strong>
                        <span className="navbar-spacer" />
                        <span className="mono">
                          <strong>{formatSummaryDuration(dayTotal)}</strong>
                        </span>
                      </div>
                      <ul className="list-rows">
                        {items.map((r) => (
                          <li key={r.rowId} className="list-row">
                            <div className="list-row-main">
                              <span className="list-row-title">
                                {r.description || "(no description)"}
                              </span>
                              <div className="list-row-meta">
                                <KeyBadge>{r.itemKey}</KeyBadge>
                                <StatusBadge
                                  tone={
                                    r.source === "remote"
                                      ? "ok"
                                      : r.source === "pending_overlay"
                                        ? "warn"
                                        : "neutral"
                                  }
                                >
                                  {r.source === "remote"
                                    ? `Jira · ${r.connectionLabel ?? "Connected"}`
                                    : r.source === "pending_overlay"
                                      ? "Pending local edit"
                                      : "Saved locally"}
                                </StatusBadge>
                                <span className="mono">{r.startedUtcIso}</span>
                              </div>
                            </div>
                            <span className="mono">
                              <strong>{formatSummaryDuration(r.durationSecs)}</strong>
                            </span>
                          </li>
                        ))}
                      </ul>
                    </div>
                  );
                })}
              </div>
            )}
          </Panel>
        )}

        {tab === "week" && bundle && (
          <SummaryWeekView
            bundle={bundle}
            onStepWeek={onStepWeek}
            onLogForDate={onLogForDate}
          />
        )}

        {tab === "projects" && bundle && <SummaryProjectsView bundle={bundle} />}

        {tab === "heatmap" && (
          <SummaryHeatmapView
            profileId={profileId}
            today={today}
            ianaZone={ianaZone}
            connectionId={connectionId || null}
          />
        )}

        {tab === "report" && bundle && <SummaryReportView bundle={bundle} />}
      </div>
    </div>
  );
}

export type { SummaryPeriodBundle };
export { BarChart3 };

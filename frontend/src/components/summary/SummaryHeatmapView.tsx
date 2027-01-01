import { ChevronLeft, ChevronRight, RefreshCw } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { loadSummaryHeatmap } from "../../bridge";
import type { HeatmapDayCell, SummaryHeatmap } from "../../contracts";
import { formatSummaryDuration } from "../SummaryWorkspace";
import { Banner, Button, Panel, SegmentedControl, StatusBadge } from "../ui/Controls";

interface SummaryHeatmapViewProps {
  today: string;
  profileId: string;
  ianaZone: string;
  connectionId: string | null;
}

const MONTH_NAMES = [
  "Jan", "Feb", "Mar", "Apr", "May", "Jun",
  "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

function shiftAnchor(year: number, month: number, delta: number): { year: number; month: number } {
  const total = year * 12 + (month - 1) + delta;
  const nextYear = Math.floor(total / 12);
  const nextMonth = ((total % 12) + 12) % 12 + 1;
  return { year: nextYear, month: nextMonth };
}

export function SummaryHeatmapView({
  profileId,
  today,
  ianaZone,
  connectionId,
}: SummaryHeatmapViewProps) {
  const [anchor, setAnchor] = useState(() => ({
    year: Number(today.slice(0, 4)),
    month: Number(today.slice(5, 7)),
  }));
  const [mode, setMode] = useState<"hours" | "issues">("hours");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");
  const [heatmap, setHeatmap] = useState<SummaryHeatmap | null>(null);
  const [selectedDay, setSelectedDay] = useState<HeatmapDayCell | null>(null);

  const fetchHeatmap = useCallback(
    async (forceRefresh: boolean) => {
      setLoading(true);
      setError("");
      try {
        const res = await loadSummaryHeatmap({
          profileId,
          anchorYear: anchor.year,
          anchorMonth: anchor.month,
          ianaZone,
          connectionId,
          forceRefresh,
        });
        setHeatmap(res);
      } catch (err: unknown) {
        setError(err instanceof Error ? err.message : String(err));
      } finally {
        setLoading(false);
      }
    },
    [profileId, anchor.year, anchor.month, ianaZone, connectionId],
  );

  useEffect(() => {
    void fetchHeatmap(false);
  }, [fetchHeatmap]);

  return (
    <Panel
      id="summary-heatmap-panel"
      title="Independent three-month heatmap"
      subtitle="Moving this three-month window does not change the selected Summary period."
      actions={
        <div className="btn-row">
          <SegmentedControl
            ariaLabel="Heatmap display mode"
            value={mode}
            options={[
              { value: "hours", label: "Hours", id: "heatmap-mode-hours" },
              { value: "issues", label: "Distinct issues", id: "heatmap-mode-issues" },
            ]}
            onChange={setMode}
          />
          <Button
            id="heatmap-prev-btn"
            size="sm"
            variant="ghost"
            onClick={() => setAnchor((a) => shiftAnchor(a.year, a.month, -1))}
            aria-label="Previous heatmap month"
          >
            <ChevronLeft aria-hidden="true" />
          </Button>
          <span className="mono detail-text" id="heatmap-anchor-label">
            {MONTH_NAMES[anchor.month - 1]} {anchor.year}
          </span>
          <Button
            id="heatmap-next-btn"
            size="sm"
            variant="ghost"
            onClick={() => setAnchor((a) => shiftAnchor(a.year, a.month, 1))}
            aria-label="Next heatmap month"
          >
            <ChevronRight aria-hidden="true" />
          </Button>
          <Button
            id="heatmap-refresh-btn"
            size="sm"
            loading={loading}
            onClick={() => void fetchHeatmap(true)}
          >
            <RefreshCw aria-hidden="true" />
            <span>Retry / Refresh</span>
          </Button>
        </div>
      }
    >
      {error && (
        <Banner id="heatmap-error-banner" tone="err">
          {error}
        </Banner>
      )}
      {heatmap && (
        <Banner
          id="heatmap-scope-banner"
          tone={heatmap.remoteComplete ? "ok" : heatmap.unavailableScope ? "warn" : "info"}
        >
          <strong>{heatmap.scopeLabel}</strong>
          {heatmap.unavailableScope && <span> — {heatmap.unavailableScope}</span>}
        </Banner>
      )}

      {heatmap && (
        <div className="hm-months-grid" id="heatmap-months-grid">
          {heatmap.months.map((m) => (
            <div key={`${m.year}-${m.month}`} className="hm-month-card">
              <div className="hm-month-title">
                {MONTH_NAMES[m.month - 1]} {m.year}
              </div>
              <div className="hm-dow-row" aria-hidden="true">
                <span>M</span>
                <span>T</span>
                <span>W</span>
                <span>T</span>
                <span>F</span>
                <span>S</span>
                <span>S</span>
              </div>
              <div className="hm-days-grid">
                {Array.from({ length: m.firstWeekdayMon0 }).map((_, idx) => (
                  <span key={`pad-${idx}`} aria-hidden="true" />
                ))}
                {m.days.map((d) => {
                  const lvl = mode === "hours" ? d.hoursLevel : d.issuesLevel;
                  const lvlClass = lvl === "0" ? "" : `lvl-${lvl}`;
                  const isSel = selectedDay?.localDate === d.localDate;
                  return (
                    <button
                      key={d.localDate}
                      type="button"
                      className={`hm-cell ${lvlClass} ${isSel ? "selected" : ""}`}
                      data-heatmap-date={d.localDate}
                      aria-label={`${d.localDate}: ${formatSummaryDuration(d.totalSeconds)}, ${d.distinctIssues} issues`}
                      onClick={() => setSelectedDay(d)}
                    >
                      {d.dayOfMonth}
                    </button>
                  );
                })}
              </div>
            </div>
          ))}
        </div>
      )}

      <div id="heatmap-day-detail" role="status" aria-live="polite">
        {selectedDay ? (
          <Banner tone="info">
            <strong className="mono">{selectedDay.localDate}</strong> — Logged:{" "}
            <strong className="mono">{formatSummaryDuration(selectedDay.totalSeconds)}</strong> ·
            Distinct issues: <strong className="mono">{selectedDay.distinctIssues}</strong>{" "}
            <StatusBadge tone={selectedDay.hoursLevel === "goal" ? "ok" : "neutral"}>
              {mode === "hours" ? `Hours tier: ${selectedDay.hoursLevel}` : `Issues tier: ${selectedDay.issuesLevel}`}
            </StatusBadge>
          </Banner>
        ) : (
          <span className="detail-text">
            Select or tab to any calendar day cell to inspect its logged duration and distinct issue count.
          </span>
        )}
      </div>
    </Panel>
  );
}

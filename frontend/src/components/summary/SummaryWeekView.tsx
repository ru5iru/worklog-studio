import { ChevronLeft, ChevronRight } from "lucide-react";
import type { SummaryPeriodBundle } from "../../contracts";
import { formatSummaryDuration } from "../SummaryWorkspace";
import { Button, EmptyState, KeyBadge, Panel } from "../ui/Controls";

interface SummaryWeekViewProps {
  bundle: SummaryPeriodBundle;
  onStepWeek: (deltaDays: number) => void;
  onLogForDate: (localDate: string, connectionId: string | null, issueKey: string | null) => void;
}

export function SummaryWeekView({ bundle, onStepWeek, onLogForDate }: SummaryWeekViewProps) {
  const dates = bundle.weekDates;
  const rows = bundle.weekRows;
  const dayTotals = bundle.weekDayTotals;

  return (
    <Panel
      id="summary-week-panel"
      title="Weekly worklog grid"
      subtitle="Click any day cell to pre-fill a local worklog draft for that date (zero provider calls)."
      actions={
        <div className="btn-row">
          <Button
            id="week-prev-btn"
            size="sm"
            variant="ghost"
            onClick={() => onStepWeek(-7)}
            aria-label="Previous week"
          >
            <ChevronLeft aria-hidden="true" />
            <span>Prev week</span>
          </Button>
          <span className="mono detail-text">
            {bundle.startDate} → {bundle.endDate}
          </span>
          <Button
            id="week-next-btn"
            size="sm"
            variant="ghost"
            onClick={() => onStepWeek(7)}
            aria-label="Next week"
          >
            <span>Next week</span>
            <ChevronRight aria-hidden="true" />
          </Button>
        </div>
      }
      noBodyPad
    >
      {rows.length === 0 ? (
        <EmptyState
          title="No entries in this week"
          description="Select a date below to log a local entry for this range."
          action={
            dates.length > 0 ? (
              <Button
                id="week-empty-log-btn"
                size="sm"
                variant="primary"
                onClick={() => onLogForDate(dates[0], null, null)}
              >
                Log locally for {dates[0]}
              </Button>
            ) : undefined
          }
        />
      ) : (
        <div className="table-scroll">
          <table className="summary-table" id="summary-week-table">
            <thead>
              <tr>
                <th>Issue / Local Project</th>
                {dates.map((d) => (
                  <th key={d} className="center mono">
                    {d.slice(5)}
                  </th>
                ))}
                <th className="num">Total</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((row) => (
                <tr key={`${row.connectionId ?? "local"}:${row.itemKey}`}>
                  <td>
                    <KeyBadge>{row.itemKey}</KeyBadge>{" "}
                    <span className="detail-text">{row.itemSummary}</span>
                  </td>
                  {dates.map((d, idx) => {
                    const secs = row.daySeconds[idx] ?? 0;
                    return (
                      <td key={d} className="center">
                        <button
                          type="button"
                          className={`week-cell-btn ${secs > 0 ? "has-hours" : ""}`}
                          data-week-cell={`${row.itemKey}:${d}`}
                          onClick={() =>
                            onLogForDate(d, row.connectionId, row.connectionId ? row.itemKey : null)
                          }
                          title={`Log work for ${row.itemKey} on ${d}`}
                        >
                          {secs > 0 ? formatSummaryDuration(secs) : "—"}
                        </button>
                      </td>
                    );
                  })}
                  <td className="num">
                    <strong>{formatSummaryDuration(row.totalSeconds)}</strong>
                  </td>
                </tr>
              ))}
            </tbody>
            <tfoot>
              <tr>
                <td>Daily total</td>
                {dates.map((d, idx) => (
                  <td key={d} className="center mono">
                    {formatSummaryDuration(dayTotals[idx] ?? 0)}
                  </td>
                ))}
                <td className="num" id="week-grand-total">
                  {formatSummaryDuration(bundle.totalSeconds)}
                </td>
              </tr>
            </tfoot>
          </table>
        </div>
      )}
    </Panel>
  );
}

import type { SummaryPeriodBundle } from "../../contracts";
import { formatSummaryDuration } from "../SummaryWorkspace";
import { Banner, EmptyState, KeyBadge, Panel, StatusBadge } from "../ui/Controls";

interface SummaryReportViewProps {
  bundle: SummaryPeriodBundle;
}

export function SummaryReportView({ bundle }: SummaryReportViewProps) {
  const rows = bundle.reportRows;

  return (
    <Panel
      id="summary-report-panel"
      title={`Estimate report (${rows.length} items in selected period)`}
      subtitle="Row membership comes from the selected period; Original, Jira Total Spent, Remaining, and Variance reflect Jira-wide issue totals (never substituted with selected-period hours)."
      noBodyPad
    >
      <div className="toolbar">
        <Banner tone="info">
          <strong>Scope separation:</strong> Selected-period hours cover{" "}
          <span className="mono">
            {bundle.startDate} → {bundle.endDate}
          </span>
          . Jira estimate columns reflect lifetime issue totals fetched on demand; local-only or
          offline items are explicitly marked Unavailable.
        </Banner>
      </div>

      {rows.length === 0 ? (
        <EmptyState
          title="No report rows in this period"
          description="No verified worklogs fall inside the selected range."
        />
      ) : (
        <div className="table-scroll">
          <table className="summary-table" id="summary-report-table">
            <thead>
              <tr>
                <th>Issue / Item</th>
                <th>Account / Scope</th>
                <th className="num">Selected Period</th>
                <th className="num">Jira Original Est.</th>
                <th className="num">Jira Total Spent</th>
                <th className="num">Jira Remaining</th>
                <th className="num">Jira Variance</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((r) => (
                <tr key={`${r.connectionId ?? "local"}:${r.itemKey}`} data-report-row={r.itemKey}>
                  <td>
                    <KeyBadge>{r.itemKey}</KeyBadge>{" "}
                    <span className="detail-text">{r.itemSummary}</span>
                  </td>
                  <td>
                    {r.estimatesAvailable ? (
                      <StatusBadge tone="ok">
                        {r.connectionLabel ?? "Jira"} (Jira-wide)
                      </StatusBadge>
                    ) : (
                      <StatusBadge tone="neutral">Unavailable (local / offline)</StatusBadge>
                    )}
                  </td>
                  <td className="num">{formatSummaryDuration(r.selectedPeriodSeconds)}</td>
                  <td className="num">
                    {r.estimatesAvailable
                      ? r.originalEstimateSecs !== null
                        ? formatSummaryDuration(r.originalEstimateSecs)
                        : "0m"
                      : "Unavailable"}
                  </td>
                  <td className="num">
                    {r.estimatesAvailable
                      ? r.jiraTotalSpentSecs !== null
                        ? formatSummaryDuration(r.jiraTotalSpentSecs)
                        : "0m"
                      : "Unavailable"}
                  </td>
                  <td className="num">
                    {r.estimatesAvailable
                      ? r.remainingEstimateSecs !== null
                        ? formatSummaryDuration(r.remainingEstimateSecs)
                        : "0m"
                      : "Unavailable"}
                  </td>
                  <td
                    className={`num ${
                      r.varianceSecs !== null
                        ? r.varianceSecs > 0
                          ? "variance-over"
                          : "variance-under"
                        : ""
                    }`}
                  >
                    {r.estimatesAvailable && r.varianceSecs !== null
                      ? `${r.varianceSecs > 0 ? "+" : ""}${formatSummaryDuration(r.varianceSecs)}`
                      : "Unavailable"}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </Panel>
  );
}

import { useState } from "react";
import type { SummaryPeriodBundle } from "../../contracts";
import { formatSummaryDuration } from "../SummaryWorkspace";
import { EmptyState, KeyBadge, Panel } from "../ui/Controls";

interface SummaryProjectsViewProps {
  bundle: SummaryPeriodBundle;
}

export function SummaryProjectsView({ bundle }: SummaryProjectsViewProps) {
  const [expandedProject, setExpandedProject] = useState<string | null>(null);
  const projects = bundle.projects;
  const maxSecs = projects.reduce((m, p) => Math.max(m, p.totalSeconds), 0);

  return (
    <Panel
      id="summary-projects-panel"
      title={`Project totals (${projects.length})`}
      subtitle={`Reconciles with selected-period total (${formatSummaryDuration(bundle.totalSeconds)}). Unassigned or missing project metadata is explicitly labelled.`}
      noBodyPad
    >
      {projects.length === 0 ? (
        <EmptyState
          title="No project totals in this period"
          description="No verified local or Jira worklogs fall inside the selected date range."
        />
      ) : (
        <div id="summary-projects-list">
          {projects.map((p) => {
            const pct = maxSecs > 0 ? Math.round((p.totalSeconds / maxSecs) * 100) : 0;
            const isExpanded = expandedProject === p.projectKey;
            return (
              <div key={p.projectKey}>
                <button
                  type="button"
                  className="proj-bar-row"
                  aria-expanded={isExpanded}
                  data-project-row={p.projectKey}
                  onClick={() => setExpandedProject(isExpanded ? null : p.projectKey)}
                >
                  <div>
                    <KeyBadge>{p.projectLabel}</KeyBadge>
                    <div className="detail-text">{p.entryCount} entries</div>
                  </div>
                  <div className="proj-bar-track" aria-hidden="true">
                    <div className="proj-bar-fill" style={{ width: `${pct}%` }} />
                  </div>
                  <div className="mono" style={{ textAlign: "right" }}>
                    <strong>{formatSummaryDuration(p.totalSeconds)}</strong>
                  </div>
                </button>
                {isExpanded && p.items.length > 0 && (
                  <ul className="list-rows">
                    {p.items.map((it) => (
                      <li key={it.itemKey} className="list-row">
                        <div className="list-row-main">
                          <span className="list-row-title">
                            <KeyBadge>{it.itemKey}</KeyBadge> {it.itemSummary}
                          </span>
                        </div>
                        <span className="mono">{formatSummaryDuration(it.totalSeconds)}</span>
                      </li>
                    ))}
                  </ul>
                )}
              </div>
            );
          })}
        </div>
      )}
    </Panel>
  );
}

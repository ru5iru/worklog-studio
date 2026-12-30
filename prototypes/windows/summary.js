/* JWD-147: Summary range/KPIs, List, Week, Projects, independent Heatmap, Estimate Report & CSV proxy. */
(() => {
'use strict';
const { el, go, button: b, link, actions, note, field, select, panel, dialog, back } = window.prototypeUI;
const F = window.prototypeSummaryFixtures;
const S = window.prototypeScreens;

const initial = () => ({
  range: 'week',
  zone: 'Asia/Colombo',
  account: 'all',
  filter: '',
  heatmapShifted: false,
  heatmapMetric: 'hours',
  selectedDay: '2026-12-30',
  csvScope: 'combined'
});
let state = initial();
(window.prototypeResetters ||= []).push(() => { state = initial(); });

function summaryTabs(root, activeId) {
  const nav = el('div', '', 'actions section-tabs');
  for (const [id, label] of [
    ['UI-040', 'Overview'],
    ['UI-041', 'List'],
    ['UI-042', 'Week'],
    ['UI-043', 'Projects'],
    ['UI-044', 'Heatmap'],
    ['UI-045', 'Estimate Report'],
    ['UI-046', 'Export CSV']
  ]) {
    const btn = link(label, id);
    if (id === activeId) btn.setAttribute('aria-pressed', 'true');
    nav.append(btn);
  }
  root.append(nav);
}

function scopeHeader(root, f) {
  const p = F.period[f === 'dst' ? 'dst' : state.range] || F.period.week;
  const h = el('div', '', 'entry-heading');
  h.append(el('h2', 'Summary | ' + p.label), el('span', f === 'offline' || f === 'local-only' ? p.localOnly + ' (local only)' : p.total, 'entry-total'));
  root.append(h);
  const meta = el('p', 'Zone: ' + (f === 'dst' ? 'America/New_York' : state.zone) + ' | ' + p.coverage + ' | Unresolved: ' + p.unknown, 'help');
  root.append(meta);
}

S['UI-040'] = {
  layoutReviewed: true,
  status: () => 'Summary | shared period scope | unknown totals separate',
  scenarios: [
    ['normal', 'Complete week (year boundary)'],
    ['month', 'Complete month'],
    ['dst', 'DST fall-back week'],
    ['loading', 'Refreshing Jira history'],
    ['offline', 'Offline (local-only fallback)'],
    ['incomplete', 'Incomplete Jira coverage'],
    ['empty', 'No worklogs in range']
  ],
  render(root, f) {
    if (f === 'month') state.range = 'month';
    else if (f === 'normal') state.range = 'week';
    summaryTabs(root, 'UI-040');
    scopeHeader(root, f);

    const controls = el('div', '', 'issue-controls');
    select(controls, 'sum-range', 'Period', [['week', 'Week (28 Dec – 3 Jan)'], ['month', 'Month (Dec 2026)']], state.range, v => { state.range = v; go('UI-040', v === 'month' ? 'month' : 'normal'); });
    select(controls, 'sum-account', 'Account scope', [['all', 'All connected + Local'], ['work', 'Work Jira + Local'], ['local', 'Local only']], state.account, v => { state.account = v; go('UI-040', v === 'local' ? 'offline' : 'normal'); });
    root.append(controls);

    if (f === 'loading') { note(root, 'Refreshing selected-period Jira worklogs on demand...'); return; }
    if (f === 'offline') note(root, 'Offline: Jira history is unavailable. Showing local-only totals; do not interpret as combined total.');
    if (f === 'incomplete') note(root, 'Incomplete Jira coverage: 1 of 2 accounts failed to refresh. Totals are partial until refreshed.', true);
    if (f === 'empty') { note(root, 'No confirmed or local worklogs in this period.'); root.append(link('Log work in Today', 'UI-006')); return; }

    const kpis = el('div', '', 'summary-strip');
    for (const [k, v] of [
      ['Selected period total', f === 'offline' ? F.period.week.localOnly : F.period[state.range].total],
      ['Unresolved / Needs checking', F.period.week.unknown],
      ['Heatmap window', 'Independent 3-month window'],
      ['Estimate report', 'Jira-wide totals']
    ]) {
      const box = el('section', '', 'block');
      box.append(el('h3', k), el('p', v));
      kpis.append(box);
    }
    root.append(kpis);
    const detail=el('section','','summary-detail');
    S['UI-041'].render(detail,f==='offline'?'local-only':'normal');
    detail.querySelector('.section-tabs')?.remove();
    detail.querySelector('.entry-heading')?.remove();
    detail.querySelector(':scope > .help')?.remove();
    root.append(detail);
  }
};

S['UI-041'] = {
  layoutReviewed: true,
  status: () => 'Summary List | context preserved across edit/stage returns',
  scenarios: [
    ['normal', 'Combined date-grouped list'],
    ['local-only', 'Local-only fallback'],
    ['no-results', 'Filtered empty result'],
    ['empty', 'Empty list']
  ],
  render(root, f) {
    summaryTabs(root, 'UI-041');
    scopeHeader(root, f);
    const filter = field(root, 'sum-list-filter', 'Filter list', f === 'no-results' ? 'zzz-no-match' : state.filter, v => { state.filter = v; });
    if (f === 'empty') { note(root, 'No worklogs in the selected period.'); return; }
    if (f === 'no-results') { note(root, 'No rows match "' + filter.value + '". Clear the filter to restore the period list.'); return; }
    if (f === 'local-only') note(root, 'Local-only scope active. Jira fetched rows are excluded.');

    for (const grp of F.listGroups) {
      const rows = f === 'local-only' ? grp.rows.filter(r => r.editable === 'local') : grp.rows;
      if (!rows.length) continue;
      root.append(el('h3', grp.date + ' | ' + (f === 'local-only' ? '1h 15m (local)' : grp.total)));
      const ul = el('ul', '', 'entry-list');
      for (const r of rows) {
        const li = el('li', '', 'entry-item');
        const head = el('div', '', 'row');
        head.append(el('strong', r.key + ' | ' + r.description), el('strong', r.duration));
        li.append(head, el('p', r.source + ' | ' + r.account + ' | ' + r.start, 'help'));
        if (r.editable === 'local') {
          li.append(actions(link('Edit local entry', 'UI-006')));
        } else if (r.editable === 'remote') {
          li.append(actions(b('Stage edit via Pending', () => {
            window.prototypeMaintenanceContext?.fromSummary('UI-041', f);
            go('UI-030', 'normal');
          })));
        } else {
          li.append(el('p', 'Read-only: authored by another Jira user.', 'help'));
        }
        ul.append(li);
      }
      root.append(ul);
    }
    root.append(actions(link('Log new local entry', 'UI-006'), link('Export CSV', 'UI-046')));
  }
};

S['UI-042'] = {
  layoutReviewed: true,
  status: () => 'Summary Week | Monday–Sunday grid hands date + zone to Quick Entry',
  scenarios: [
    ['normal', 'Monday–Sunday grid'],
    ['empty', 'Empty week']
  ],
  render(root, f) {
    summaryTabs(root, 'UI-042');
    scopeHeader(root, f);
    if (f === 'empty') { note(root, 'No entries logged in this week. Select any day to log locally.'); return; }
    const ul = el('ul', '', 'entry-list');
    for (const row of F.weekGrid.rows) {
      const li = el('li', '', 'entry-item');
      const head = el('div', '', 'row');
      head.append(el('strong', row.label), el('strong', row.total));
      li.append(head);
      const cells = el('div', '', 'actions');
      row.cells.forEach((val, idx) => {
        const dayLabel = F.weekGrid.days[idx];
        const iso = F.weekGrid.isoDates[idx];
        const cell = b(dayLabel + ': ' + val, () => {
          window.prototypeIssueEntry = { context: row.label + ' | ' + iso + ' (' + state.zone + ')', description: 'Logged from Summary Week (' + iso + ' ' + state.zone + ')' };
          go('UI-006', 'from-issue');
        });
        cells.append(cell);
      });
      li.append(cells);
      ul.append(li);
    }
    root.append(ul, el('p', 'Selecting a day cell opens Quick Entry (UI-006) prefilled with that exact local date and IANA timezone (' + state.zone + ').', 'help'));
  }
};

S['UI-043'] = {
  layoutReviewed: true,
  status: () => 'Summary Projects | local, unassigned and provider identity kept separate',
  scenarios: [
    ['normal', 'Combined project distribution'],
    ['partial', 'Partial source coverage'],
    ['empty', 'No project hours']
  ],
  render(root, f) {
    summaryTabs(root, 'UI-043');
    scopeHeader(root, f);
    if (f === 'empty') { note(root, 'No project hours in this selected period.'); return; }
    if (f === 'partial') note(root, 'Partial source coverage: Personal Jira unavailable; showing Work Jira + Local only.', true);

    const ul = el('ul', '', 'entry-list');
    for (const proj of F.projects) {
      const li = el('li', '', 'entry-item');
      const head = el('div', '', 'row');
      head.append(el('strong', proj.name + ' (' + proj.share + ')'), el('strong', proj.total));
      li.append(head, el('p', proj.source + ' | ' + proj.entries + ' entries', 'help'));
      if (proj.id === 'PROJ-EX') {
        li.append(actions(b('Stage remote edit', () => { window.prototypeMaintenanceContext?.fromSummary('UI-043', f); go('UI-030'); }), link('Log local entry', 'UI-006')));
      } else {
        li.append(actions(link('Log local entry', 'UI-006')));
      }
      ul.append(li);
    }
    root.append(ul);
  }
};

S['UI-044'] = {
  layoutReviewed: true,
  status: () => 'Heatmap | independent 3-month anchor (does not alter Summary period)',
  scenarios: [
    ['normal', 'Hours metric (Oct–Dec 2026)'],
    ['issues', 'Distinct issues metric'],
    ['shifted', 'Previous 3-month anchor (Summary period unchanged)']
  ],
  render(root, f) {
    summaryTabs(root, 'UI-044');
    if (f === 'issues') state.heatmapMetric = 'issues';
    else if (f === 'normal') state.heatmapMetric = 'hours';
    if (f === 'shifted') state.heatmapShifted = true;
    else if (f === 'normal') state.heatmapShifted = false;

    const p = panel(root, 'Activity Heatmap', state.heatmapShifted ? F.heatmap.prevAnchor : F.heatmap.anchor);
    note(p, 'Heatmap uses its own independent 3-month anchor. Navigating Heatmap never changes the Summary period (' + F.period[state.range].label + ').');
    p.append(actions(
      b('Metric: Hours', () => { state.heatmapMetric = 'hours'; go('UI-044', 'normal'); }),
      b('Metric: Distinct issues', () => { state.heatmapMetric = 'issues'; go('UI-044', 'issues'); }),
      b(state.heatmapShifted ? 'Return to Oct–Dec 2026' : 'Shift anchor back 3 months', () => { state.heatmapShifted = !state.heatmapShifted; go('UI-044', state.heatmapShifted ? 'shifted' : 'normal'); })
    ));
    const cells = el('div', '', 'actions');
    for (const day of F.heatmap.days) {
      const btn = b(day.date + ' | ' + (state.heatmapMetric === 'hours' ? day.hours : day.issues + ' issues'), () => { state.selectedDay = day.date; go('UI-044', f); });
      btn.setAttribute('aria-pressed', String(state.selectedDay === day.date));
      cells.append(btn);
    }
    const sel = F.heatmap.days.find(d => d.date === state.selectedDay) || F.heatmap.days[2];
    p.append(cells, el('p', 'Selected day detail: ' + sel.date + ' — ' + sel.hours + ' across ' + sel.issues + ' distinct issues.', 'help'));
  }
};

S['UI-045'] = {
  layoutReviewed: true,
  status: () => 'Estimate Report | explicitly Jira-wide estimate/spent vs selected period',
  scenarios: [
    ['normal', 'Jira-wide estimates vs selected period'],
    ['offline', 'Offline (Jira estimates unavailable)'],
    ['unsupported', 'Time tracking disabled on Jira site']
  ],
  render(root, f) {
    summaryTabs(root, 'UI-045');
    const p = panel(root, 'Estimate Report', 'Explicitly contrasts Jira-wide total spent/estimate against your selected-period personal hours (' + F.period[state.range].label + ').');
    if (f === 'offline') { note(p, 'Offline: Jira-wide estimates cannot be fetched. Local selected-period hours remain available in List/Week.'); return; }
    if (f === 'unsupported') { note(p, 'Time tracking estimates are disabled on this sample Jira site. Variance is unavailable.'); return; }

    const ul = el('ul', '', 'entry-list');
    for (const r of F.estimateReport) {
      const li = el('li', '', 'entry-item');
      const head = el('div', '', 'row');
      head.append(el('strong', r.key + ' | ' + r.title), el('strong', r.variance));
      li.append(head, el('p', 'Selected period: ' + r.periodHours + ' | Jira-wide spent: ' + r.jiraSpent + ' | Original estimate: ' + r.jiraEstimate, 'help'));
      ul.append(li);
    }
    p.append(ul);
  }
};

S['UI-046'] = {
  layoutReviewed: true,
  status: () => 'CSV export preview | simulated Windows Save dialog only',
  scenarios: [
    ['normal', 'Combined period CSV scope'],
    ['local-only', 'Local-only fallback CSV scope'],
    ['picker', 'Windows Save picker proxy'],
    ['exported', 'Simulated CSV export complete'],
    ['cancelled', 'Picker cancelled'],
    ['write-error', 'Write failed']
  ],
  render(root, f) {
    const d = dialog(root, 'Export Summary CSV', () => back('UI-040', 'normal', 'screen'));
    const isLocal = f === 'local-only' || state.csvScope === 'local';
    const filename = isLocal ? 'worklogs-local-only-2026-12-28-to-2027-01-03.csv' : 'worklogs-2026-12-28-to-2027-01-03.csv';
    d.append(el('p', 'Selected period: ' + F.period[state.range].label + ' | Zone: ' + state.zone + ' | Filename: ' + filename, 'help'));
    d.append(el('p', 'Needs checking rows (20m) are excluded. Leading spreadsheet formula characters (=, +, -, @) are neutralized.', 'help'));

    if (f === 'picker') {
      d.append(el('section', 'Windows Save File Picker proxy: C:\\Samples\\' + filename, 'os-proxy'), actions(link('Simulate Save', 'UI-046', 'exported'), link('Simulate write error', 'UI-046', 'write-error'), link('Cancel picker', 'UI-046', 'cancelled')));
      return;
    }
    if (f === 'exported') { note(d, 'Prepared CSV export succeeded: C:\\Samples\\' + filename + ' (scope: ' + (isLocal ? 'local-only' : 'combined') + '). This HTML prototype wrote no file.'); d.append(link('Back to Summary', 'UI-040')); return; }
    if (f === 'cancelled') { note(d, 'Save picker cancelled. No file was written.'); d.append(link('Back to Summary', 'UI-040')); return; }
    if (f === 'write-error') { note(d, 'File write failed in this sample (permission denied). Summary view remains unchanged.', true); d.append(link('Retry picker', 'UI-046', 'picker')); return; }

    select(d, 'csv-scope', 'Export scope', [['combined', 'Combined (Jira + Local)'], ['local', 'Local only (explicit local-only filename)']], isLocal ? 'local' : 'combined', v => { state.csvScope = v; go('UI-046', v === 'local' ? 'local-only' : 'normal'); });
    d.append(actions(link('Choose save location (preview)', 'UI-046', 'picker'), link('Cancel', 'UI-040')));
  }
};
})();

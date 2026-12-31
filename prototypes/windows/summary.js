/* JWD-147: Summary command row, 4-KPI strip, Week table, List view, Projects drilldown, 3-month Heatmap, Estimate Report & CSV proxy. */
(() => {
'use strict';
const { el, go, button: b, link, actions, note, field, select, dialog, back } = window.prototypeUI;
const F = window.prototypeSummaryFixtures;
const S = window.prototypeScreens;

const initial = () => ({
  preset: 'thisweek',
  customFrom: '2026-12-28',
  customTo: '2026-12-31',
  account: 'all',
  query: '',
  expandedProject: 'EX',
  heatmapWindow: 'current',
  heatmapMode: 'hours',
  heatmapDay: '2026-12-30',
  reportFilter: 'all',
  reportSortCol: 'variance',
  reportSortDir: 'descending',
  csvScope: 'combined',
  weekModal: null
});
let state = initial();
(window.prototypeResetters ||= []).push(() => { state = initial(); });

const activePeriod = f => F.periods[f === 'dst' ? 'dst' : f === 'month' ? 'thismonth' : state.preset] || F.periods.thisweek;

function renderCommandAndKpis(root, activeId, f) {
  const p = activePeriod(f);
  const offline = f === 'offline' || f === 'local-only' || state.account === 'local';

  // Canonical jira-time-tracker command row: Period chips + Date stepper + View tabs + Account scope + Tools
  const cmd = el('div', '', 'summary-command-row');

  const chips = el('div', '', 'chip-group');
  chips.setAttribute('aria-label', 'Date period');
  for (const [val, label] of F.presets) {
    const btn = b(label, () => { state.preset = val; go(activeId, val === 'thismonth' && activeId === 'UI-040' ? 'month' : 'normal'); });
    btn.className = 'chip' + (state.preset === val ? ' active' : '');
    btn.setAttribute('aria-pressed', String(state.preset === val));
    chips.append(btn);
  }
  cmd.append(chips);

  const stepper = el('div', '', 'summary-date-stepper');
  const prevBtn = b('‹', () => { state.preset = 'lastweek'; go(activeId, 'normal'); });
  prevBtn.setAttribute('aria-label', 'Previous period');
  prevBtn.disabled = !['thisweek', 'lastweek'].includes(state.preset);
  const nextBtn = b('›', () => { state.preset = 'thisweek'; go(activeId, 'normal'); });
  nextBtn.setAttribute('aria-label', 'Next period');
  nextBtn.disabled = !['thisweek', 'lastweek'].includes(state.preset);
  stepper.append(prevBtn, el('b', p.rangeLabel), nextBtn);
  if (state.preset === 'lastweek') {
    const todayBtn = b('Today', () => { state.preset = 'thisweek'; go(activeId, 'normal'); });
    todayBtn.className = 'btn-ghost';
    stepper.append(todayBtn);
  }
  cmd.append(stepper);

  const tabs = el('div', '', 'section-tabs summary-view-tabs');
  tabs.setAttribute('role', 'tablist');
  tabs.setAttribute('aria-label', 'Summary views');
  for (const [id, label] of [
    ['UI-042', 'Week View'],
    ['UI-041', 'List View'],
    ['UI-043', 'Projects'],
    ['UI-044', 'Heatmap'],
    ['UI-045', 'Report']
  ]) {
    const isCurrent = id === activeId || (activeId === 'UI-040' && id === 'UI-042');
    const tab = link(label, id);
    tab.setAttribute('role', 'tab');
    tab.setAttribute('aria-selected', String(isCurrent));
    tab.setAttribute('aria-pressed', String(isCurrent));
    tabs.append(tab);
  }
  cmd.append(tabs);

  const tools = el('div', '', 'summary-tools');
  const accSel = el('select');
  accSel.id = 'sum-account-inline';
  accSel.setAttribute('aria-label', 'Account scope');
  for (const [v, t] of [['all', 'All + Local'], ['work', 'Work Jira + Local'], ['local', 'Local only']]) {
    const o = el('option', t); o.value = v; accSel.append(o);
  }
  accSel.value = offline ? 'local' : state.account;
  accSel.addEventListener('change', () => {
    state.account = accSel.value;
    go(activeId, accSel.value === 'local' ? (activeId === 'UI-041' ? 'local-only' : 'offline') : 'normal');
  });
  const csvBtn = link('Export CSV', 'UI-046', offline ? 'local-only' : 'normal', 'download');
  const refBtn = b('Refresh', () => go(activeId, 'normal'), false, 'refresh');
  refBtn.setAttribute('aria-label', 'Refresh worklogs');
  tools.append(accSel, csvBtn, refBtn);
  cmd.append(tools);
  root.append(cmd);

  if (state.preset === 'custom') {
    const dates = el('div', '', 'summary-dates');
    field(dates, 'sum-from', 'From', state.customFrom, v => { state.customFrom = v; }, 'date');
    field(dates, 'sum-to', 'To', state.customTo, v => { state.customTo = v; }, 'date');
    root.append(dates);
  }

  // Canonical 4-KPI strip (with Worklog Studio explicit Needs checking & coverage line)
  const kpis = el('div', '', 'summary-kpis');
  kpis.setAttribute('aria-label', 'Period totals');
  const loading = f === 'loading';
  const cards = [
    [p.title + ' total', loading ? '—' : (offline ? p.localOnly : p.total), offline ? 'Local-only fallback · Jira excluded' : p.loggedDays],
    ['Average / logged day', loading ? '—' : (offline ? '1h 25m' : p.average), p.streak],
    ['Top issue', loading ? '—' : (offline ? 'LOCAL' : p.topIssue), offline ? '3h 00m logged' : p.topIssueSub],
    ['Target completion', loading ? '—' : (offline ? '0 / 5' : p.targetRatio), p.targetSub]
  ];
  for (const [label, val, sub] of cards) {
    const card = el('div', '', 'summary-kpi');
    card.append(el('span', label, 'stat-label'), el('strong', val), el('span', sub, 'stat-sub'));
    kpis.append(card);
  }
  root.append(kpis);
  root.append(el('p', 'Zone: ' + p.zone + ' · ' + p.coverage + ' · Unresolved: ' + p.unknown, 'summary-scope-bar'));
}

function renderWeekBody(root, f) {
  if (f === 'empty') {
    note(root, 'No worklogs in this period. Select a day or open Quick Entry to log work locally.');
    root.append(actions(link('Log work locally', 'UI-006'), link('Find an issue', 'UI-020')));
    return;
  }
  const offline = f === 'offline' || f === 'local-only' || state.account === 'local';
  const rows = offline ? F.weekGrid.rows.filter(r => r.editable === 'local') : F.weekGrid.rows;
  const wrap = el('div', '', 'summary-table-wrap');
  wrap.setAttribute('role', 'region');
  wrap.setAttribute('aria-label', 'Issue time by day');
  wrap.tabIndex = 0;

  const table = el('table', '', 'week-table');
  const thead = el('thead');
  const hrow = el('tr');
  hrow.append(el('th', 'Issue'));
  for (const d of F.weekGrid.days) {
    const th = el('th', '', 'day' + (d.weekend ? ' weekend' : ''));
    th.append(el('div', d.num, 'dnum'), el('div', d.dow, 'ddow'));
    hrow.append(th);
  }
  hrow.append(el('th', 'Total', 'total'));
  thead.append(hrow);
  table.append(thead);

  const tbody = el('tbody');
  for (const row of rows) {
    const tr = el('tr');
    const th = el('th');
    th.scope = 'row';
    const ic = el('div', '', 'issue-cell');
    ic.append(el('span', row.key, 'key-badge'), el('span', row.summary, 'ttl'));
    th.append(ic);
    tr.append(th);
    row.cells.forEach((val, idx) => {
      const day = F.weekGrid.days[idx];
      const td = el('td', '', 'day' + (val ? ' has' : '') + (day.weekend ? ' weekend' : ''));
      const btn = b(val || '+', () => {
        if (val) {
          openDayDetailModal(root, row, day, val);
        } else {
          window.prototypeIssueEntry = { context: row.account + ' | ' + row.key + ' | ' + day.iso + ' (' + activePeriod(f).zone + ')', description: '' };
          go('UI-006', 'from-issue');
        }
      });
      btn.className = 'summary-day-button';
      btn.setAttribute('aria-label', (val ? 'Inspect ' : 'Log time for ') + row.key + ', ' + day.iso + (val ? ', ' + val : ''));
      td.append(btn);
      tr.append(td);
    });
    tr.append(el('td', row.total, 'total'));
    tbody.append(tr);
  }

  // Daily target progress row (canonical jira-time-tracker)
  const targetRow = el('tr', '', 'target-row');
  targetRow.append(el('th', 'Daily target'));
  for (const d of F.weekGrid.days) {
    const td = el('td');
    const prog = el('progress');
    prog.max = 100;
    prog.value = offline ? Math.round(d.pct * 0.3) : d.pct;
    prog.setAttribute('aria-label', 'Target ' + d.iso);
    prog.title = d.total + ' / 8h 00m';
    td.append(prog);
    targetRow.append(td);
  }
  targetRow.append(el('td', ''));
  tbody.append(targetRow);

  // Totals footer row
  const foot = el('tr', '', 'foot');
  foot.append(el('th', 'Total'));
  for (const d of F.weekGrid.days) {
    foot.append(el('td', offline && d.total !== '0m' ? '1h 00m' : d.total, 'day'));
  }
  foot.append(el('td', offline ? '3h 00m' : F.weekGrid.grandTotal, 'total'));
  tbody.append(foot);

  table.append(tbody);
  wrap.append(table);
  root.append(wrap);
}

function openDayDetailModal(root, row, day, val) {
  const d = dialog(root, row.key + ' · ' + day.iso, () => {});
  d.append(el('p', row.account + ' | ' + row.summary + ' | ' + val + ' logged (' + activePeriod('normal').zone + ')', 'help'));
  const entry = el('div', '', 'wl-entry');
  entry.append(el('div', row.key + ' — ' + val, 'wl-row1'), el('p', 'Worklog staged/fetched on ' + day.iso + '. Edits to Jira rows stage locally in Pending.', 'help'));
  const act = row.editable === 'local'
    ? actions(link('Edit local entry', 'UI-006'), link('Remove local entry', 'UI-010'))
    : actions(
        b('Stage edit', () => { window.prototypeMaintenanceContext?.fromSummary('UI-042', 'normal'); go('UI-030'); }),
        link('Duplicate', 'UI-031'),
        link('Split', 'UI-032'),
        b('Log more on ' + day.iso, () => { window.prototypeIssueEntry = { context: row.account + ' | ' + row.key + ' | ' + day.iso, description: '' }; go('UI-006', 'from-issue'); }, true)
      );
  d.append(entry, act);
}

S['UI-040'] = {
  layoutReviewed: true,
  status: () => 'Summary | shared period scope | unknown totals separate',
  scenarios: [
    ['normal', 'This Week (year boundary)'],
    ['month', 'This Month'],
    ['dst', 'DST fall-back week'],
    ['loading', 'Refreshing Jira history'],
    ['offline', 'Offline (local-only fallback)'],
    ['incomplete', 'Incomplete Jira coverage'],
    ['empty', 'No worklogs in range']
  ],
  render(root, f) {
    if (f === 'month') state.preset = 'thismonth';
    else if (f === 'normal') state.preset = 'thisweek';
    renderCommandAndKpis(root, 'UI-040', f);
    if (f === 'loading') { note(root, 'Loading Dec 2026, Jan 2027 worklogs on demand...'); return; }
    if (f === 'offline') note(root, 'Offline: Jira history is unavailable. Showing local-only totals; do not interpret as combined total.');
    if (f === 'incomplete') note(root, 'Incomplete Jira coverage: 1 of 2 accounts failed to refresh. Totals are partial until refreshed.', true);
    renderWeekBody(root, f);
  }
};

S['UI-041'] = {
  layoutReviewed: true,
  status: () => 'Summary List | date-grouped worklogs preserving context across returns',
  scenarios: [
    ['normal', 'Combined date-grouped list'],
    ['local-only', 'Local-only fallback'],
    ['no-results', 'Filtered empty result'],
    ['empty', 'Empty list']
  ],
  render(root, f) {
    renderCommandAndKpis(root, 'UI-041', f);
    const searchWrap = el('div', '', 'summary-search');
    const qInput = field(searchWrap, 'sum-list-filter', 'Search worklogs', f === 'no-results' ? 'zzz-no-match' : state.query, v => { state.query = v; paint(); }, 'search');
    qInput.placeholder = 'Search worklogs by issue key, summary or description…';
    root.append(searchWrap);

    if (f === 'empty') { note(root, 'No worklogs in this period.'); root.append(link('Log work locally', 'UI-006')); return; }
    if (f === 'local-only') note(root, 'Local-only scope active. Jira fetched rows are excluded.');

    const container = el('div');
    root.append(container);
    function paint() {
      container.replaceChildren();
      const term = qInput.value.trim().toLowerCase();
      let rendered = 0;
      for (const grp of F.listGroups) {
        const rows = grp.rows.filter(r => {
          if ((f === 'local-only' || state.account === 'local') && r.editable !== 'local') return false;
          return !term || (r.key + ' ' + r.title + ' ' + r.description + ' ' + r.account).toLowerCase().includes(term);
        });
        if (!rows.length) continue;
        rendered += rows.length;
        const sec = el('section', '', 'day-group');
        const dh = el('div', '', 'day-header');
        dh.append(el('span', grp.label), el('span', f === 'local-only' ? grp.localTotal : grp.total, 'day-total'));
        sec.append(dh);
        for (const r of rows) {
          const art = el('article', '', 'wl-entry');
          const r1 = el('div', '', 'wl-row1');
          r1.append(el('span', r.key, 'key-badge'), el('div', r.title, 'wl-title'), el('span', r.duration, 'wl-dur'));
          const r2 = el('div', '', 'wl-row2');
          r2.append(el('span', r.timeRange + ' · ' + r.source, 'wl-meta'), el('span', r.description, 'wl-desc'));
          if (r.editable === 'local') {
            const rem = link('Remove', 'UI-010', 'normal', 'trash'); rem.className = 'btn-danger';
            r2.append(actions(link('Edit', 'UI-006', 'normal', 'edit'), rem));
          } else if (r.editable === 'remote') {
            r2.append(actions(
              b('Stage edit', () => { window.prototypeMaintenanceContext?.fromSummary('UI-041', f); go('UI-030'); }, false, 'edit'),
              link('Duplicate', 'UI-031', 'normal', 'copy'),
              link('Split', 'UI-032', 'normal', 'split')
            ));
          } else {
            r2.append(el('span', 'Read-only (other author)', 'local-tag'));
          }
          art.append(r1, r2);
          sec.append(art);
        }
        container.append(sec);
      }
      if (!rendered) {
        note(container, 'No worklogs matching "' + qInput.value + '". Clear search to restore the period list.');
        container.append(b('Clear search', () => { qInput.value = ''; state.query = ''; paint(); }));
      }
    }
    paint();
  }
};

S['UI-042'] = {
  layoutReviewed: true,
  status: () => 'Summary Week | Monday–Sunday table with daily target bars',
  scenarios: [
    ['normal', 'Monday–Sunday grid'],
    ['empty', 'Empty week']
  ],
  render(root, f) {
    renderCommandAndKpis(root, 'UI-042', f);
    renderWeekBody(root, f);
  }
};

S['UI-043'] = {
  layoutReviewed: true,
  status: () => 'Summary Projects | expandable allocation bars with issue drilldown',
  scenarios: [
    ['normal', 'Expandable project allocation'],
    ['partial', 'Partial source coverage'],
    ['empty', 'No project hours']
  ],
  render(root, f) {
    renderCommandAndKpis(root, 'UI-043', f);
    if (f === 'empty') { note(root, 'No project hours in this period.'); return; }
    if (f === 'partial') note(root, 'Partial source coverage: Personal Jira unavailable; showing Work Jira + Local only.', true);

    const wrap = el('div', '', 'summary-projects');
    for (const proj of F.projects) {
      const sec = el('section', '', 'proj-section');
      const isOpen = state.expandedProject === proj.key;
      const rowBtn = b('', () => { state.expandedProject = isOpen ? null : proj.key; go('UI-043', f); });
      rowBtn.className = 'proj-row';
      rowBtn.setAttribute('aria-expanded', String(isOpen));
      const prog = el('progress');
      prog.max = 100;
      prog.value = proj.pct;
      prog.setAttribute('aria-label', proj.key + ' allocation');
      rowBtn.append(
        el('span', (isOpen ? '▾ ' : '▸ ') + proj.key, 'proj-key'),
        prog,
        el('span', proj.total + ' (' + proj.pct + '%)', 'proj-meta')
      );
      sec.append(rowBtn);
      if (isOpen) {
        const drill = el('div', '', 'proj-drilldown');
        for (const iss of proj.issues) {
          const dr = el('div', '', 'proj-drill-row');
          dr.append(el('span', iss.key, 'key-badge'), el('span', iss.summary, 'proj-drill-title'), el('span', iss.duration, 'proj-drill-dur'));
          dr.append(iss.editable === 'remote'
            ? actions(b('Stage edit', () => { window.prototypeMaintenanceContext?.fromSummary('UI-043', f); go('UI-030'); }, false, 'edit'), link('Log', 'UI-006', 'normal', 'plus'))
            : actions(link('Log', 'UI-006', 'normal', 'plus')));
          drill.append(dr);
        }
        sec.append(drill);
      }
      wrap.append(sec);
    }
    wrap.append(el('p', 'Total logged: 14h 30m across 2 project scopes (Work Jira · EX and Local workspace).', 'help'));
    root.append(wrap);
  }
};

S['UI-044'] = {
  layoutReviewed: true,
  status: () => 'Heatmap | independent 3-month calendar grid (does not alter Summary period)',
  scenarios: [
    ['normal', 'By Hours (Oct–Dec 2026)'],
    ['issues', 'By Issues (distinct issues / day)'],
    ['shifted', 'Previous 3-month window (Jul–Sep 2026)']
  ],
  render(root, f) {
    renderCommandAndKpis(root, 'UI-044', f);
    if (f === 'issues') state.heatmapMode = 'issues';
    else if (f === 'normal') state.heatmapMode = 'hours';
    if (f === 'shifted') state.heatmapWindow = 'previous';
    else if (f === 'normal') state.heatmapWindow = 'current';

    const win = F.heatmap.windows[state.heatmapWindow];
    const bar = el('div', '', 'heatmap-toolbar');
    bar.append(el('span', 'Independent three-month window · ' + win.label + ' (Summary period unchanged)', 'help'));
    const nav = el('div', '', 'actions');
    nav.append(
      b('‹ Prev', () => { state.heatmapWindow = 'previous'; go('UI-044', 'shifted'); }),
      b('Today', () => { state.heatmapWindow = 'current'; go('UI-044', 'normal'); }),
      b('By Hours', () => { state.heatmapMode = 'hours'; go('UI-044', 'normal'); }),
      b('By Issues', () => { state.heatmapMode = 'issues'; go('UI-044', 'issues'); })
    );
    bar.append(nav);
    root.append(bar);

    const gridWrap = el('div', '', 'hm-months-wrap');
    for (const m of win.months) {
      const sec = el('section', '', 'hm-month-block');
      sec.append(el('h3', m.title, 'hm-month-title'));
      const dows = el('div', '', 'hm-dow-headers');
      for (const d of ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun']) dows.append(el('span', d));
      sec.append(dows);
      const grid = el('div', '', 'hm-grid');
      for (let i = 0; i < m.offset; i++) grid.append(el('span', '', 'hm-cell hm-empty'));
      for (let day = 1; day <= m.days; day++) {
        const iso = m.ym + '-' + String(day).padStart(2, '0');
        const lvl = m.levels[day] || 'hm-0';
        const cell = b(String(day), () => { state.heatmapDay = iso; go('UI-044', f); });
        cell.className = 'hm-cell ' + lvl + (m.today === day ? ' hm-today' : '');
        cell.setAttribute('aria-pressed', String(state.heatmapDay === iso));
        cell.setAttribute('aria-label', iso + ' activity');
        grid.append(cell);
      }
      sec.append(grid);
      gridWrap.append(sec);
    }
    root.append(gridWrap);

    const legend = el('div', '', 'hm-legend');
    const labels = state.heatmapMode === 'issues'
      ? ['0', '1', '2', '3', '4', '5', '6–7', '8+']
      : ['0', '≤25%', '≤50%', '≤80%', '≤110%', '≤130%', '≤160%', '>160%'];
    const classes = ['hm-0', 'hm-low1', 'hm-low2', 'hm-low3', 'hm-goal', 'hm-over1', 'hm-over2', 'hm-over3'];
    labels.forEach((lbl, idx) => {
      const item = el('span', '', 'summary-legend-item');
      const sw = el('span', '', 'hm-cell ' + classes[idx]);
      sw.setAttribute('aria-hidden', 'true');
      item.append(sw, document.createTextNode(lbl));
      legend.append(item);
    });
    legend.append(el('span', state.heatmapMode === 'issues' ? 'distinct issues / day' : 'of 8h 00m daily target', 'help'));
    root.append(legend);

    const det = F.heatmap.dayDetails[state.heatmapDay] || { date: state.heatmapDay, logged: '0m', issues: [] };
    const detBox = el('div', '', 'summary-heatmap-detail');
    detBox.setAttribute('role', 'status');
    detBox.append(
      el('strong', det.date),
      el('span', det.logged + ' logged · ' + det.issues.length + ' issues'),
      el('span', det.issues.length ? det.issues.join(', ') : 'No worklogs')
    );
    root.append(detBox);
  }
};

S['UI-045'] = {
  layoutReviewed: true,
  status: () => 'Estimate Report | sortable Jira-wide estimate/spent table vs selected period',
  scenarios: [
    ['normal', 'Jira-wide estimates vs selected period'],
    ['offline', 'Offline (Jira estimates unavailable)'],
    ['unsupported', 'Time tracking disabled on Jira site']
  ],
  render(root, f) {
    renderCommandAndKpis(root, 'UI-045', f);
    root.append(el('p', 'Issues selected by this date range; Estimated, Logged (Jira-wide), Remaining and Variance are Jira-wide issue totals, contrasted against Period hours.', 'help'));
    if (f === 'offline') { note(root, 'Offline: Jira-wide estimates cannot be fetched. Local selected-period hours remain available in Week/List.'); return; }
    if (f === 'unsupported') { note(root, 'Time tracking estimates are disabled on this sample Jira site. Variance is unavailable.'); return; }

    const chips = el('div', '', 'chip-group report-filter-chips');
    for (const [val, lbl] of [['all', 'Show all'], ['over', 'Over estimate'], ['under', 'Under estimate'], ['none', 'No estimate']]) {
      const btn = b(lbl, () => { state.reportFilter = val; go('UI-045', f); });
      btn.className = 'chip' + (state.reportFilter === val ? ' active' : '');
      btn.setAttribute('aria-pressed', String(state.reportFilter === val));
      chips.append(btn);
    }
    root.append(chips);

    const rows = F.estimateReport.filter(r => state.reportFilter === 'all' || r.varianceKind === state.reportFilter);
    const colKeyMap = [['issue', 'Issue'], ['summary', 'Summary'], ['period', 'Period'], ['estimated', 'Estimated'], ['logged', 'Jira Logged'], ['remaining', 'Remaining'], ['status', 'Status'], ['variance', 'Variance']];
    rows.sort((a, bRow) => {
      const av = String(a[state.reportSortCol] || ''), bv = String(bRow[state.reportSortCol] || '');
      const cmp = av.localeCompare(bv, undefined, { numeric: true });
      return state.reportSortDir === 'ascending' ? cmp : -cmp;
    });
    const wrap = el('div', '', 'summary-table-wrap');
    const table = el('table', '', 'report-table');
    const thead = el('thead');
    const hr = el('tr');
    for (const [col, lbl] of colKeyMap) {
      const th = el('th');
      th.setAttribute('aria-sort', state.reportSortCol === col ? state.reportSortDir : 'none');
      const arrow = state.reportSortCol === col ? (state.reportSortDir === 'ascending' ? ' ▲' : ' ▼') : ' ↕';
      const sortBtn = b(lbl + arrow, () => {
        state.reportSortDir = state.reportSortCol === col && state.reportSortDir === 'descending' ? 'ascending' : 'descending';
        state.reportSortCol = col;
        go('UI-045', f);
      });
      sortBtn.className = 'report-sort-btn btn-ghost';
      th.append(sortBtn);
      hr.append(th);
    }
    thead.append(hr);
    table.append(thead);
    const tbody = el('tbody');
    for (const r of rows) {
      const tr = el('tr');
      const keyTd = el('th'); keyTd.scope = 'row'; keyTd.append(el('span', r.issue, 'key-badge'));
      tr.append(
        keyTd,
        el('td', r.summary, 'summary-report-title'),
        el('td', r.period, 'mono-cell'),
        el('td', r.estimated, 'mono-cell'),
        el('td', r.logged, 'mono-cell'),
        el('td', r.remaining, 'mono-cell'),
        el('td', r.status),
        (() => { const td = el('td'); td.append(el('span', r.variance, 'variance ' + r.varianceKind)); return td; })()
      );
      tbody.append(tr);
    }
    const tot = el('tr', '', 'report-summary-row');
    const th = el('th', 'Total (' + rows.length + ' issues)'); th.colSpan = 2;
    tot.append(th, el('td', '12h 30m', 'mono-cell'), el('td', '24h 00m', 'mono-cell'), el('td', '24h 30m', 'mono-cell'), el('td', '2h 00m', 'mono-cell'), el('td', ''), el('td', '+30m', 'mono-cell'));
    tbody.append(tot);
    table.append(tbody);
    wrap.append(table);
    root.append(wrap);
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
    const p = activePeriod(f);
    const isLocal = f === 'local-only' || state.csvScope === 'local';
    const filename = isLocal ? 'worklogs-local-only-2026-12-28-to-2027-01-03.csv' : 'worklogs-2026-12-28-to-2027-01-03.csv';
    d.append(el('p', 'Selected period: ' + p.rangeLabel + ' · Zone: ' + p.zone + ' · Filename: ' + filename, 'help'));
    d.append(el('p', 'Needs checking rows (20m) are excluded. Leading spreadsheet formula characters (=, +, -, @) are neutralized.', 'help'));

    if (f === 'picker') {
      d.append(el('section', 'Windows Save File Picker proxy: C:\\Samples\\' + filename, 'os-proxy'), actions(link('Simulate Save', 'UI-046', 'exported'), link('Simulate write error', 'UI-046', 'write-error'), link('Cancel picker', 'UI-046', 'cancelled')));
      return;
    }
    if (f === 'exported') { note(d, 'Prepared CSV export succeeded: C:\\Samples\\' + filename + ' (scope: ' + (isLocal ? 'local-only' : 'combined') + '). This HTML prototype wrote no file.'); d.append(link('Back to Summary', 'UI-040')); return; }
    if (f === 'cancelled') { note(d, 'Save picker cancelled. No file was written.'); d.append(link('Back to Summary', 'UI-040')); return; }
    if (f === 'write-error') { note(d, 'File write failed in this sample (permission denied). Summary view remains unchanged.', true); d.append(link('Retry picker', 'UI-046', 'picker')); return; }

    select(d, 'csv-scope', 'Export scope', [['combined', 'Combined (Jira + Local)'], ['local', 'Local only (explicit local-only filename)']], isLocal ? 'local' : 'combined', v => { state.csvScope = v; go('UI-046', v === 'local' ? 'local-only' : 'normal'); });
    const chooseBtn = link('Choose save location (preview)', 'UI-046', 'picker', 'download'); chooseBtn.className = 'primary';
    d.append(actions(chooseBtn, link('Cancel', 'UI-040')));
  }
};
})();

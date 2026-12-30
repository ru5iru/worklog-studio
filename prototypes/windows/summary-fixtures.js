/* JWD-147 synthetic Summary, Heatmap, Estimate Report and CSV fixtures; precomputed DTOs only. */
(() => {
'use strict';
window.prototypeSummaryFixtures = {
  period: {
    week: { label: '28 Dec 2026 – 3 Jan 2027 (Year boundary)', total: '14h 30m', localOnly: '4h 15m', unknown: '20m Needs checking (excluded)', coverage: 'Complete | Work Jira + Local | refreshed 30 Dec 2026, 10:25 Asia/Colombo' },
    month: { label: 'December 2026', total: '118h 45m', localOnly: '19h 30m', unknown: '20m Needs checking (excluded)', coverage: 'Complete | Work Jira + Local | refreshed 30 Dec 2026, 10:25 Asia/Colombo' },
    dst: { label: '26 Oct – 1 Nov 2026 (DST fall-back week)', total: '38h 00m', localOnly: '6h 00m', unknown: '0m', coverage: 'Complete | America/New_York (UTC-04:00 -> UTC-05:00)' }
  },
  listGroups: [
    {
      date: '2026-12-30',
      total: '5h 15m',
      rows: [
        { id: 'SUM-1', source: 'Local draft', account: 'Local workspace', key: 'Personal / Planning', start: '08:30 Asia/Colombo', duration: '1h 15m', description: 'Outlined Q1 milestones', editable: 'local' },
        { id: 'SUM-2', source: 'Jira fetched', account: 'Work Jira | alex@work.example.invalid', key: 'EX-42', start: '09:30 Asia/Colombo', duration: '2h 30m', description: 'Reviewed storage contracts', editable: 'remote' },
        { id: 'SUM-3', source: 'Jira fetched (other author)', account: 'Work Jira | sam@work.example.invalid', key: 'EX-58', start: '13:00 Asia/Colombo', duration: '1h 30m', description: 'Security checklist peer review', editable: 'readonly' }
      ]
    },
    {
      date: '2026-12-29',
      total: '3h 00m',
      rows: [
        { id: 'SUM-4', source: 'Jira fetched', account: 'Work Jira | alex@work.example.invalid', key: 'EX-58', start: '10:00 Asia/Colombo', duration: '3h 00m', description: 'Drafted backup recovery checklist', editable: 'remote' }
      ]
    }
  ],
  weekGrid: {
    days: ['Mon 28 Dec', 'Tue 29 Dec', 'Wed 30 Dec', 'Thu 31 Dec', 'Fri 1 Jan', 'Sat 2 Jan', 'Sun 3 Jan'],
    isoDates: ['2026-12-28', '2026-12-29', '2026-12-30', '2026-12-31', '2027-01-01', '2027-01-02', '2027-01-03'],
    rows: [
      { label: 'Work Jira | EX-42', cells: ['2h', '1h 30m', '2h 30m', '0m', '0m', '0m', '0m'], total: '6h 00m' },
      { label: 'Work Jira | EX-58', cells: ['1h', '3h', '1h 30m', '0m', '0m', '0m', '0m'], total: '5h 30m' },
      { label: 'Local | Personal / Planning', cells: ['1h', '45m', '1h 15m', '0m', '0m', '0m', '0m'], total: '3h 00m' }
    ]
  },
  projects: [
    { id: 'PROJ-EX', name: 'Work Jira | EX (Worklog Studio)', share: '79%', total: '11h 30m', source: 'Jira + Local', entries: 4 },
    { id: 'PROJ-LOCAL', name: 'Local | Personal / Planning', share: '21%', total: '3h 00m', source: 'Local only', entries: 3 },
    { id: 'PROJ-UNASSIGNED', name: 'Local | Unassigned', share: '0%', total: '0m', source: 'Local only', entries: 0 }
  ],
  heatmap: {
    anchor: 'Oct – Dec 2026 (Independent 3-month window)',
    prevAnchor: 'Jul – Sep 2026 (Summary period unchanged)',
    days: [
      { date: '2026-12-28', hours: '4h 00m', issues: 3, level: 3 },
      { date: '2026-12-29', hours: '5h 15m', issues: 2, level: 4 },
      { date: '2026-12-30', hours: '5h 15m', issues: 3, level: 4 },
      { date: '2026-12-31', hours: '0m', issues: 0, level: 0 }
    ]
  },
  estimateReport: [
    { key: 'EX-42', title: 'Review local workspace contracts', periodHours: '6h 00m', jiraSpent: '14h 00m', jiraEstimate: '16h 00m', variance: '2h 00m under' },
    { key: 'EX-58', title: 'Prepare backup recovery checklist', periodHours: '5h 30m', jiraSpent: '9h 30m', jiraEstimate: '8h 00m', variance: '1h 30m over' },
    { key: 'EX-99', title: 'Direct lookup verification', periodHours: '1h 00m', jiraSpent: '1h 00m', jiraEstimate: 'Not set', variance: 'Estimate missing' }
  ]
};
})();

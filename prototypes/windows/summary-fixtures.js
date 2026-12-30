/* JWD-147 synthetic Summary, Week table, Projects drilldown, 3-month Heatmap, Estimate Report & CSV fixtures. */
(() => {
'use strict';
window.prototypeSummaryFixtures = {
  presets: [
    ['thisweek', 'This Week'],
    ['lastweek', 'Last Week'],
    ['thismonth', 'This Month'],
    ['custom', 'Custom']
  ],
  periods: {
    thisweek: {
      title: 'This Week',
      rangeLabel: 'Dec 28 – Jan 3, 2027',
      zone: 'Asia/Colombo',
      total: '14h 30m',
      localOnly: '4h 15m',
      loggedDays: '3 days with worklogs · 7 calendar days',
      average: '4h 50m',
      streak: '4-day current streak · weekdays only',
      topIssue: 'EX-42',
      topIssueSub: '6h 00m logged',
      targetRatio: '2 / 5',
      targetSub: 'days on target · 8h daily goal',
      unknown: '20m Needs checking (excluded)',
      coverage: 'Complete · Work Jira + Local · refreshed 30 Dec 2026, 10:25 Asia/Colombo'
    },
    lastweek: {
      title: 'Last Week',
      rangeLabel: 'Dec 21 – Dec 27, 2026',
      zone: 'Asia/Colombo',
      total: '36h 15m',
      localOnly: '6h 00m',
      loggedDays: '5 days with worklogs · 7 calendar days',
      average: '7h 15m',
      streak: '4-day current streak · weekdays only',
      topIssue: 'EX-42',
      topIssueSub: '14h 00m logged',
      targetRatio: '4 / 5',
      targetSub: 'days on target · 8h daily goal',
      unknown: '0m',
      coverage: 'Complete · Work Jira + Local · refreshed 30 Dec 2026, 10:25 Asia/Colombo'
    },
    thismonth: {
      title: 'This Month',
      rangeLabel: 'Dec 1 – Dec 31, 2026',
      zone: 'Asia/Colombo',
      total: '118h 45m',
      localOnly: '19h 30m',
      loggedDays: '18 days with worklogs · 31 calendar days',
      average: '6h 35m',
      streak: '4-day current streak · weekdays only',
      topIssue: 'EX-42',
      topIssueSub: '42h 00m logged',
      targetRatio: '14 / 23',
      targetSub: 'days on target · 8h daily goal',
      unknown: '20m Needs checking (excluded)',
      coverage: 'Complete · Work Jira + Local · refreshed 30 Dec 2026, 10:25 Asia/Colombo'
    },
    custom: {
      title: 'Custom',
      rangeLabel: 'Dec 28 – Dec 31, 2026',
      zone: 'Asia/Colombo',
      total: '14h 30m',
      localOnly: '4h 15m',
      loggedDays: '3 days with worklogs · 4 calendar days',
      average: '4h 50m',
      streak: '4-day current streak · weekdays only',
      topIssue: 'EX-42',
      topIssueSub: '6h 00m logged',
      targetRatio: '2 / 4',
      targetSub: 'days on target · 8h daily goal',
      unknown: '20m Needs checking (excluded)',
      coverage: 'Custom range · Work Jira + Local · refreshed 30 Dec 2026, 10:25 Asia/Colombo'
    },
    dst: {
      title: 'DST Week',
      rangeLabel: 'Oct 26 – Nov 1, 2026',
      zone: 'America/New_York',
      total: '38h 00m',
      localOnly: '6h 00m',
      loggedDays: '5 days with worklogs · 7 calendar days',
      average: '7h 36m',
      streak: '5-day streak · weekdays only',
      topIssue: 'EX-42',
      topIssueSub: '16h 00m logged',
      targetRatio: '5 / 5',
      targetSub: 'days on target · 8h daily goal',
      unknown: '0m',
      coverage: 'DST fall-back (UTC-04:00 -> UTC-05:00) · Work Jira + Local'
    }
  },
  listGroups: [
    {
      date: '2026-12-30',
      label: 'Wednesday, December 30, 2026',
      total: '5h 15m',
      localTotal: '1h 15m',
      rows: [
        { id: 'SUM-1', key: 'LOCAL', title: 'Personal / Planning', source: 'Local draft', account: 'Local workspace', timeRange: '08:30 – 09:45', duration: '1h 15m', description: 'Outlined Q1 milestones and desktop review notes.', editable: 'local' },
        { id: 'SUM-2', key: 'EX-42', title: 'Review local workspace contracts', source: 'Jira fetched', account: 'Work Jira · alex@work.example.invalid', timeRange: '09:30 – 12:00', duration: '2h 30m', description: 'Reviewed storage boundaries and Pending reconciliation.', editable: 'remote' },
        { id: 'SUM-3', key: 'EX-58', title: 'Prepare backup recovery checklist', source: 'Jira fetched (other author)', account: 'Work Jira · sam@work.example.invalid', timeRange: '13:00 – 14:30', duration: '1h 30m', description: 'Security checklist peer review.', editable: 'readonly' }
      ]
    },
    {
      date: '2026-12-29',
      label: 'Tuesday, December 29, 2026',
      total: '5h 15m',
      localTotal: '45m',
      rows: [
        { id: 'SUM-4', key: 'EX-58', title: 'Prepare backup recovery checklist', source: 'Jira fetched', account: 'Work Jira · alex@work.example.invalid', timeRange: '10:00 – 13:00', duration: '3h 00m', description: 'Drafted backup recovery checklist and restore preview.', editable: 'remote' },
        { id: 'SUM-5', key: 'EX-42', title: 'Review local workspace contracts', source: 'Jira fetched', account: 'Work Jira · alex@work.example.invalid', timeRange: '14:00 – 15:30', duration: '1h 30m', description: 'Verified Windows prototype accessibility checks.', editable: 'remote' },
        { id: 'SUM-6', key: 'LOCAL', title: 'Personal / Planning', source: 'Local draft', account: 'Local workspace', timeRange: '16:00 – 16:45', duration: '45m', description: 'Captured local-only summary notes.', editable: 'local' }
      ]
    },
    {
      date: '2026-12-28',
      label: 'Monday, December 28, 2026',
      total: '4h 00m',
      localTotal: '1h 00m',
      rows: [
        { id: 'SUM-7', key: 'EX-42', title: 'Review local workspace contracts', source: 'Jira fetched', account: 'Work Jira · alex@work.example.invalid', timeRange: '09:00 – 11:00', duration: '2h 00m', description: 'Initial contract walkthrough.', editable: 'remote' },
        { id: 'SUM-8', key: 'EX-58', title: 'Prepare backup recovery checklist', source: 'Jira fetched', account: 'Work Jira · alex@work.example.invalid', timeRange: '11:30 – 12:30', duration: '1h 00m', description: 'Backup retention policy review.', editable: 'remote' },
        { id: 'SUM-9', key: 'LOCAL', title: 'Personal / Planning', source: 'Local draft', account: 'Local workspace', timeRange: '14:00 – 15:00', duration: '1h 00m', description: 'Weekly planning and priorities.', editable: 'local' }
      ]
    }
  ],
  weekGrid: {
    days: [
      { iso: '2026-12-28', num: '28', dow: 'Mo', weekend: false, total: '4h 00m', pct: 50 },
      { iso: '2026-12-29', num: '29', dow: 'Tu', weekend: false, total: '5h 15m', pct: 66 },
      { iso: '2026-12-30', num: '30', dow: 'We', weekend: false, total: '5h 15m', pct: 66 },
      { iso: '2026-12-31', num: '31', dow: 'Th', weekend: false, total: '0m', pct: 0 },
      { iso: '2027-01-01', num: '01', dow: 'Fr', weekend: false, total: '0m', pct: 0 },
      { iso: '2027-01-02', num: '02', dow: 'Sa', weekend: true, total: '0m', pct: 0 },
      { iso: '2027-01-03', num: '03', dow: 'Su', weekend: true, total: '0m', pct: 0 }
    ],
    rows: [
      { key: 'EX-42', summary: 'Review local workspace contracts', account: 'Work Jira', cells: ['2h', '1h 30m', '2h 30m', '', '', '', ''], total: '6h 00m', editable: 'remote' },
      { key: 'EX-58', summary: 'Prepare backup recovery checklist', account: 'Work Jira', cells: ['1h', '3h', '1h 30m', '', '', '', ''], total: '5h 30m', editable: 'remote' },
      { key: 'LOCAL', summary: 'Personal / Planning (Local workspace)', account: 'Local only', cells: ['1h', '45m', '1h 15m', '', '', '', ''], total: '3h 00m', editable: 'local' }
    ],
    grandTotal: '14h 30m'
  },
  projects: [
    {
      key: 'EX',
      label: 'Work Jira · EX',
      total: '11h 30m',
      minutes: 690,
      pct: 79,
      source: 'Jira + Local',
      issues: [
        { key: 'EX-42', summary: 'Review local workspace contracts', duration: '6h 00m', editable: 'remote' },
        { key: 'EX-58', summary: 'Prepare backup recovery checklist', duration: '5h 30m', editable: 'remote' }
      ]
    },
    {
      key: 'LOCAL',
      label: 'Local · Personal / Planning',
      total: '3h 00m',
      minutes: 180,
      pct: 21,
      source: 'Local only',
      issues: [
        { key: 'LOCAL', summary: 'Personal / Planning', duration: '3h 00m', editable: 'local' }
      ]
    }
  ],
  heatmap: {
    windows: {
      current: {
        label: 'Oct 2026 – Dec 2026',
        months: [
          { title: 'October 2026', ym: '2026-10', offset: 3, days: 31, levels: { 1:'hm-low2', 2:'hm-goal', 5:'hm-low3', 6:'hm-goal', 7:'hm-goal', 8:'hm-over1', 9:'hm-low2', 12:'hm-goal', 13:'hm-goal', 14:'hm-low3', 15:'hm-goal', 16:'hm-low1', 19:'hm-goal', 20:'hm-over2', 21:'hm-goal', 22:'hm-low3', 23:'hm-low2', 26:'hm-goal', 27:'hm-goal', 28:'hm-low3', 29:'hm-goal', 30:'hm-low2' } },
          { title: 'November 2026', ym: '2026-11', offset: 6, days: 30, levels: { 2:'hm-goal', 3:'hm-low3', 4:'hm-goal', 5:'hm-over1', 6:'hm-low2', 9:'hm-goal', 10:'hm-goal', 11:'hm-low3', 12:'hm-goal', 13:'hm-low2', 16:'hm-low3', 17:'hm-goal', 18:'hm-over1', 19:'hm-goal', 20:'hm-low2', 23:'hm-goal', 24:'hm-low3', 25:'hm-goal', 26:'hm-low1', 27:'hm-low2', 30:'hm-goal' } },
          { title: 'December 2026', ym: '2026-12', offset: 1, days: 31, today: 30, levels: { 1:'hm-goal', 2:'hm-low3', 3:'hm-goal', 4:'hm-low2', 7:'hm-goal', 8:'hm-over1', 9:'hm-goal', 10:'hm-low3', 11:'hm-low2', 14:'hm-goal', 15:'hm-goal', 16:'hm-over2', 17:'hm-goal', 18:'hm-low2', 21:'hm-goal', 22:'hm-goal', 23:'hm-low3', 24:'hm-low2', 28:'hm-low2', 29:'hm-low3', 30:'hm-low3' } }
        ]
      },
      previous: {
        label: 'Jul 2026 – Sep 2026',
        months: [
          { title: 'July 2026', ym: '2026-07', offset: 2, days: 31, levels: { 6:'hm-low2', 7:'hm-goal', 8:'hm-goal', 9:'hm-low3', 13:'hm-goal', 14:'hm-over1', 20:'hm-low3', 21:'hm-goal', 27:'hm-goal' } },
          { title: 'August 2026', ym: '2026-08', offset: 5, days: 31, levels: { 3:'hm-goal', 4:'hm-low3', 10:'hm-goal', 11:'hm-goal', 17:'hm-over1', 18:'hm-low2', 24:'hm-goal', 25:'hm-low3' } },
          { title: 'September 2026', ym: '2026-09', offset: 1, days: 30, levels: { 1:'hm-goal', 2:'hm-low3', 7:'hm-goal', 8:'hm-over1', 14:'hm-goal', 15:'hm-low2', 21:'hm-goal', 22:'hm-goal', 28:'hm-low3' } }
        ]
      }
    },
    dayDetails: {
      '2026-12-30': { date: 'Wednesday, December 30, 2026', logged: '5h 15m', issues: ['EX-42', 'EX-58', 'LOCAL'] },
      '2026-12-29': { date: 'Tuesday, December 29, 2026', logged: '5h 15m', issues: ['EX-58', 'EX-42', 'LOCAL'] },
      '2026-12-28': { date: 'Monday, December 28, 2026', logged: '4h 00m', issues: ['EX-42', 'EX-58', 'LOCAL'] },
      '2026-12-16': { date: 'Wednesday, December 16, 2026', logged: '11h 15m', issues: ['EX-42', 'EX-58', 'EX-99'] }
    }
  },
  estimateReport: [
    { issue: 'EX-58', summary: 'Prepare backup recovery checklist', period: '5h 30m', estimated: '8h 00m', logged: '9h 30m', remaining: '0m', status: 'In progress', variance: '+1h 30m', varianceKind: 'over' },
    { issue: 'EX-42', summary: 'Review local workspace contracts', period: '6h 00m', estimated: '16h 00m', logged: '14h 00m', remaining: '2h 00m', status: 'In progress', variance: '−2h 00m', varianceKind: 'under' },
    { issue: 'EX-99', summary: 'Direct lookup verification', period: '1h 00m', estimated: '—', logged: '1h 00m', remaining: '—', status: 'To do', variance: '—', varianceKind: 'none' }
  ]
};
})();

/* JWD-145 synthetic maintenance fixtures; precomputed snapshots only, no business engine. */
(() => {
'use strict';
window.prototypeMaintenanceFixtures = {
  sourceEntry: {
    id: 'WL-9041',
    account: 'Work Jira | alex@work.example.invalid | work.example.invalid',
    issueKey: 'EX-42',
    issueTitle: 'Review local workspace contracts',
    duration: '1h 30m',
    durationMinutes: 90,
    date: '2026-12-30',
    startTime: '09:30',
    timezone: 'Asia/Colombo (UTC+05:30)',
    estimateMode: 'auto',
    estimateNote: 'Auto-adjust remaining estimate (default)',
    description: 'Drafted local-first storage boundary notes.'
  },
  splitDefault: {
    firstDuration: '1h',
    firstDescription: 'Drafted storage boundary notes (part 1 — retains original ID WL-9041 at 09:30).',
    secondDuration: '30m',
    secondTime: '10:30',
    secondDescription: 'Reviewed migration edge cases (part 2 — new staged entry at 10:30).'
  },
  bulkRows: [
    { id: 'bulk-1', issueKey: 'EX-42', title: 'Review local workspace contracts', duration: '45m', date: '2026-12-30', startTime: '09:00', description: 'Morning contract walkthrough', status: 'valid' },
    { id: 'bulk-2', issueKey: 'EX-58', title: 'Prepare backup recovery checklist', duration: '30m', date: '2026-12-30', startTime: '10:00', description: 'Checklist drafting', status: 'valid' },
    { id: 'bulk-3', issueKey: 'EX-99', title: 'Direct lookup verification', duration: '', date: '2026-12-30', startTime: '11:00', description: 'Missing duration sample', status: 'invalid' }
  ]
};
})();

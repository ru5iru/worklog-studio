/* JWD-146 synthetic Pending, approval, conflict and reconciliation fixtures. */
(() => {
'use strict';
window.prototypePendingFixtures = {
  items: [
    {
      id: 'PND-101',
      kind: 'New worklog',
      account: 'Work Jira | alex@work.example.invalid | work.example.invalid',
      issueKey: 'EX-42',
      duration: '1h 15m',
      when: '2026-12-30 09:00 Asia/Colombo (UTC+05:30)',
      estimate: 'Auto-adjust remaining estimate',
      status: 'Ready for exact approval',
      revision: 'rev-1',
      description: 'Verified local-first startup recovery copy.'
    },
    {
      id: 'PND-102',
      kind: 'Remote edit',
      account: 'Work Jira | alex@work.example.invalid | work.example.invalid',
      issueKey: 'EX-58',
      duration: '45m (was 30m)',
      when: '2026-12-30 11:00 Asia/Colombo (UTC+05:30)',
      estimate: 'Leave remaining estimate unchanged',
      status: 'Conflict detected',
      revision: 'rev-4 -> remote rev-5',
      description: 'Updated checklist notes after security walkthrough.'
    },
    {
      id: 'PND-103',
      kind: 'Split pair (2 entries)',
      account: 'Work Jira | alex@work.example.invalid | work.example.invalid',
      issueKey: 'EX-42',
      duration: '1h (WL-9041) + 30m (new)',
      when: '2026-12-30 09:30 & 10:30 Asia/Colombo',
      estimate: 'Auto-adjust remaining estimate',
      status: 'Needs separate approval for both parts',
      revision: 'split-rev-2',
      description: 'Part 1 retains WL-9041; Part 2 creates new entry.'
    },
    {
      id: 'PND-104',
      kind: 'Remote delete',
      account: 'Personal Jira | alex.home@personal.example.invalid | personal.example.invalid',
      issueKey: 'PN-7',
      duration: '20m (WL-4012)',
      when: '2026-12-29 16:00 Asia/Colombo',
      estimate: 'Auto-adjust remaining estimate',
      status: 'Needs checking',
      revision: 'del-rev-1',
      description: 'Connection dropped after send; outcome unknown.'
    },
    {
      id: 'PND-105',
      kind: 'New worklog (restored)',
      account: 'Client Jira | disconnected — reconnect required',
      issueKey: 'CL-14',
      duration: '50m',
      when: '2026-12-28 14:00 Asia/Colombo',
      estimate: 'Auto-adjust remaining estimate',
      status: 'Held (account disconnected)',
      revision: 'restored-1',
      description: 'Held safely after backup restore; never sent automatically.'
    }
  ],
  conflict: {
    id: 'PND-102',
    remoteId: 'WL-8820',
    issueKey: 'EX-58',
    account: 'Work Jira | alex@work.example.invalid',
    base: { duration: '30m', start: '2026-12-30 11:00 Asia/Colombo', description: 'Initial checklist draft.' },
    local: { duration: '45m', start: '2026-12-30 11:00 Asia/Colombo', description: 'Updated checklist notes after security walkthrough.' },
    latest: { duration: '40m', start: '2026-12-30 11:00 Asia/Colombo', description: 'Updated checklist in Jira web UI.' }
  },
  candidates: [
    { remoteId: 'WL-4012', author: 'alex.home@personal.example.invalid', started: '2026-12-29 16:00 Asia/Colombo', duration: '20m', matchNote: 'Exact remote ID still present on PN-7 (delete appears not applied).' }
  ]
};
})();

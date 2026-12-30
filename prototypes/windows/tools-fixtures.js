/* JWD-148 synthetic Templates, Recents and Command Palette fixtures. */
(() => {
'use strict';
window.prototypeToolsFixtures = {
  templates: [
    { id: 'TPL-1', name: 'Daily standup', duration: '30m', context: 'Work Jira | EX-42', description: 'Daily team sync and blockers' },
    { id: 'TPL-2', name: 'Local architecture notes', duration: '45m', context: 'Local | Personal / Planning', description: 'Documenting local-first boundaries' }
  ],
  recents: [
    { id: 'REC-1', kind: 'Jira issue', label: 'Work Jira | EX-42 | Review local workspace contracts', target: 'UI-022', status: 'available' },
    { id: 'REC-2', kind: 'Local task', label: 'Local | Personal / Planning', target: 'UI-005', status: 'available' },
    { id: 'REC-3', kind: 'Jira issue (disconnected)', label: 'Client Jira | CL-14 | Disconnected account', target: 'UI-017', status: 'disconnected' },
    { id: 'REC-4', kind: 'Jira issue (missing)', label: 'Work Jira | EX-404 | No longer accessible', target: 'UI-021', status: 'missing' }
  ],
  commands: [
    { id: 'CMD-1', label: 'Log local worklog (Quick Entry)', group: 'Actions', target: 'UI-006' },
    { id: 'CMD-2', label: 'Apply template: Daily standup (30m)', group: 'Templates', target: 'UI-027' },
    { id: 'CMD-3', label: 'Open recent: Work Jira | EX-42', group: 'Recents', target: 'UI-022' },
    { id: 'CMD-4', label: 'Review Pending changes', group: 'Navigation', target: 'UI-034' },
    { id: 'CMD-5', label: 'Open Summary & CSV export', group: 'Navigation', target: 'UI-040' },
    { id: 'CMD-6', label: 'Open Backup & Privacy settings', group: 'Settings', target: 'UI-048' }
  ]
};
})();

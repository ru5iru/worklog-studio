/* JWD-149 synthetic Settings, Backups, Privacy and Windows OS handoff fixtures. */
(() => {
'use strict';
window.prototypeSettingsFixtures = {
  prefs: {
    timezone: 'Asia/Colombo',
    dailyTarget: '8h 00m',
    weekend: 'Saturday & Sunday',
    theme: 'dark',
    density: 'compact'
  },
  autoBackup: {
    schedule: 'daily',
    retention: '3',
    lastSuccess: '30 Dec 2026, 08:00 Asia/Colombo (encrypted local copy 3 of 3)',
    folder: '%LOCALAPPDATA%\\WorklogStudio\\backups (simulated path)'
  },
  restorePreview: {
    file: 'C:\\Samples\\worklog-studio-backup-2026-12-29.wlsbak',
    created: '29 Dec 2026, 18:10 UTC',
    schema: 'v4 (compatible)',
    counts: '14 local drafts, 3 projects, 5 issue notes, 2 templates, 2 disconnected Jira identities'
  },
  about: {
    version: '0.1.0-prototype (HTML design baseline — not a release build)',
    license: 'MIT (bundled fonts: IBM Plex Sans 5.3.1 OFL, JetBrains Mono 6.0.1 OFL)',
    contact: 'Pending owner release decision (undecided)',
    signing: 'Pending Windows Authenticode signing decision (undecided)',
    updates: 'Manual check only — no background telemetry or automatic updater'
  }
};
})();

/* JWD-149: Preferences, Automatic Backups, Portable Export, Restore, Privacy/Erase, About & OS Handoffs. */
(() => {
'use strict';
const { el, go, button: b, link, actions, note, field, select, panel, dialog, back } = window.prototypeUI;
const F = window.prototypeSettingsFixtures;
const S = window.prototypeScreens;

const initial = () => ({
  timezone: F.prefs.timezone,
  dailyTarget: F.prefs.dailyTarget,
  weekend: F.prefs.weekend,
  backupSchedule: F.autoBackup.schedule,
  backupRetention: F.autoBackup.retention,
  exportPass: '',
  exportConfirm: '',
  restorePass: '',
  restoreRecoveryConsent: false,
  eraseConfirm: false
});
let state = initial();
(window.prototypeResetters ||= []).push(() => { state = initial(); });

function settingsNav(root, activeId) {
  const nav = el('div', '', 'actions section-tabs');
  for (const [id, label] of [
    ['UI-017', 'Connections'],
    ['UI-047', 'Preferences'],
    ['UI-048', 'Auto Backups'],
    ['UI-049', 'Portable Export'],
    ['UI-050', 'Restore'],
    ['UI-051', 'Privacy & Erase'],
    ['UI-052', 'About & Licenses']
  ]) {
    const btn = link(label, id);
    if (id === activeId) btn.setAttribute('aria-pressed', 'true');
    nav.append(btn);
  }
  root.append(nav);
}

S['UI-047'] = {
  layoutReviewed: true,
  status: () => 'Preferences | one shared profile calendar & display tokens',
  scenarios: [
    ['normal', 'Reporting & display preferences'],
    ['dirty', 'Unsaved preference changes'],
    ['invalid', 'Invalid daily target'],
    ['saved', 'Preferences saved locally'],
    ['save-error', 'Preference save failed'],
    ['restart', 'After restart snapshot']
  ],
  render(root, f) {
    settingsNav(root, 'UI-047');
    const p = panel(root, 'Reporting & display preferences', 'One profile calendar is shared across Today, Summary, and compact floating timer composition. Theme and density propagate live.');
    if (f === 'dirty') note(p, 'You have unsaved preference changes. Save locally or cancel before leaving.');
    if (f === 'invalid') note(p, 'Daily target must be a positive duration between 15m and 24h.', true);
    if (f === 'saved') note(p, 'Preferences saved in this preview. Reporting calendar and display density updated.');
    if (f === 'save-error') note(p, 'Could not write preferences in this sample. Your edits remain in the form.', true);
    if (f === 'restart') note(p, 'Restart snapshot: Asia/Colombo, 8h 00m target, Dark theme, Compact density restored cleanly.');

    const form = el('form', '', 'flow-form');
    form.noValidate = true;
    form.addEventListener('submit', e => { e.preventDefault(); go('UI-047', state.dailyTarget.trim() ? 'saved' : 'invalid'); });
    select(form, 'pref-tz', 'Profile IANA timezone', [['Asia/Colombo', 'Asia/Colombo (UTC+05:30)'], ['UTC', 'UTC'], ['America/New_York', 'America/New_York']], state.timezone, v => { state.timezone = v; });
    const target = field(form, 'pref-target', 'Daily target', f === 'invalid' ? '0m' : state.dailyTarget, v => { state.dailyTarget = v; });
    if (f === 'invalid') target.setAttribute('aria-invalid', 'true');
    select(form, 'pref-weekend', 'Weekend days', [['Saturday & Sunday', 'Saturday & Sunday'], ['Friday & Saturday', 'Friday & Saturday']], state.weekend, v => { state.weekend = v; });
    const saveBtn = el('button', '', 'primary'); saveBtn.type = 'submit';
    saveBtn.append(window.prototypeUI.icon('check', 14), document.createTextNode('Save preferences locally'));
    form.append(actions(saveBtn, link('Preview floating timer', 'UI-013', 'normal', 'pip')));
    p.append(form);
  }
};

S['UI-048'] = {
  layoutReviewed: true,
  status: () => 'Automatic backups | Daily/Never | default 3 copies | manual exports never pruned',
  scenarios: [
    ['normal', 'Daily enabled (3 copies retained)'],
    ['never', 'Automatic backups set to Never'],
    ['missed', 'Missed scheduled backup due'],
    ['error', 'Last automatic backup failed'],
    ['running', 'Running automatic backup now']
  ],
  render(root, f) {
    settingsNav(root, 'UI-048');
    const p = panel(root, 'Automatic encrypted local backups', 'Default: Daily, retaining 3 successful encrypted local copies. Manual portable exports are never pruned by automatic retention.');
    if (f === 'never') note(p, 'Automatic local backups are set to Never. Manual portable export (UI-049) remains available at any time.');
    else if (f === 'missed') note(p, 'A scheduled daily backup was missed while the app was closed. Run one now or wait for the next idle window.');
    else if (f === 'error') note(p, 'Last automatic backup failed (disk space or permission error in this sample). Prior 3 successful copies remain intact.', true);
    else if (f === 'running') note(p, 'Creating encrypted local backup copy (simulated)...');
    else note(p, 'Last successful backup: ' + F.autoBackup.lastSuccess);

    const form = el('form', '', 'flow-form');
    select(form, 'ab-sched', 'Backup frequency', [['daily', 'Daily (default)'], ['weekly', 'Weekly'], ['never', 'Never (manual only)']], f === 'never' ? 'never' : state.backupSchedule, v => { state.backupSchedule = v; go('UI-048', v === 'never' ? 'never' : 'normal'); });
    select(form, 'ab-ret', 'Successful copies to retain', [['3', '3 copies (default)'], ['5', '5 copies'], ['10', '10 copies']], state.backupRetention, v => { state.backupRetention = v; });
    form.append(el('p', 'Managed folder: ' + F.autoBackup.folder, 'help'));
    const runBtn = link(f === 'running' ? 'Backing up...' : 'Run automatic backup now (preview)', 'UI-048', 'normal', 'refresh');
    runBtn.className = 'primary';
    runBtn.disabled = f === 'running';
    form.append(actions(runBtn, link('Portable export…', 'UI-049', 'normal', 'download'), link('Restore backup…', 'UI-050', 'normal', 'upload')));
    p.append(form);
  }
};

S['UI-049'] = {
  layoutReviewed: true,
  status: () => 'Portable backup export | simulated password & OS Save picker only',
  scenarios: [
    ['normal', 'Password & scope disclosure'],
    ['mismatch', 'Password confirmation mismatch'],
    ['picker', 'Windows Save picker proxy'],
    ['progress', 'Encrypting portable archive (preview)'],
    ['exported', 'Portable backup exported'],
    ['cancelled', 'Picker cancelled'],
    ['error', 'Export write failed']
  ],
  render(root, f) {
    settingsNav(root, 'UI-049');
    const d = dialog(root, 'Export portable encrypted backup', () => back('UI-048', 'normal', 'screen'));
    d.append(el('p', 'Exports local drafts, projects, notes, templates and connection metadata. Excludes Jira API tokens and transient Jira history. If you forget this password, the backup cannot be recovered. No real encryption runs in this HTML prototype.', 'help'));
    if (f === 'picker') { d.append(el('section', 'Windows Save Picker proxy: C:\\Samples\\worklog-studio-backup.wlsbak', 'os-proxy'), actions(link('Simulate export', 'UI-049', 'exported'), link('Simulate write error', 'UI-049', 'error'), link('Cancel', 'UI-049', 'cancelled'))); return; }
    if (f === 'progress') { note(d, 'Encrypting portable backup archive (simulated progress)...'); return; }
    if (f === 'exported') { note(d, 'Prepared portable export complete: C:\\Samples\\worklog-studio-backup.wlsbak. Manual exports are never pruned by automatic retention.'); d.append(link('Done', 'UI-048')); return; }
    if (f === 'cancelled') { note(d, 'Export picker cancelled. No file was written.'); d.append(link('Back to Backups', 'UI-048')); return; }
    if (f === 'error') { note(d, 'Portable export failed in this sample (I/O error). Local workspace data is untouched.', true); d.append(link('Retry', 'UI-049', 'picker')); return; }
    if (f === 'mismatch') note(d, 'Backup password and confirmation do not match in this sample.', true);

    const form = el('form', '', 'flow-form');
    form.noValidate = true;
    form.addEventListener('submit', e => { e.preventDefault(); go('UI-049', 'picker'); });
    const p1 = field(form, 'exp-pass', 'Backup password (synthetic placeholder)', state.exportPass, v => { state.exportPass = v; }, 'password');
    p1.placeholder = 'Synthetic sample passphrase only';
    const p2 = field(form, 'exp-confirm', 'Confirm backup password', state.exportConfirm, v => { state.exportConfirm = v; }, 'password');
    p2.placeholder = 'Repeat synthetic sample passphrase';
    const btn = el('button', '', 'primary'); btn.type = 'submit';
    btn.append(window.prototypeUI.icon('download', 14), document.createTextNode('Choose export file (preview)'));
    form.append(actions(btn, link('Simulate mismatch', 'UI-049', 'mismatch'), link('Cancel', 'UI-048')));
    d.append(form);
  }
};

S['UI-050'] = {
  layoutReviewed: true,
  status: () => 'Restore backup | safe preview, recovery copy & held drafts',
  scenarios: [
    ['normal', 'Choose backup & unlock'],
    ['preview', 'Validated backup preview & counts'],
    ['never-consent', 'Auto-backup Never: confirm without recovery copy or cancel'],
    ['wrong-password', 'Wrong password'],
    ['corrupt', 'Corrupt or unsupported archive'],
    ['interrupted', 'Interrupted restore (original workspace preserved)'],
    ['restored', 'Restored (accounts disconnected, drafts held, no auto-resume)']
  ],
  render(root, f) {
    settingsNav(root, 'UI-050');
    const d = dialog(root, 'Restore encrypted backup', () => back('UI-048', 'normal', 'screen'));
    if (f === 'wrong-password') { note(d, 'Could not unlock archive: password is incorrect in this sample. Current workspace was not modified.', true); d.append(link('Try again', 'UI-050', 'normal')); return; }
    if (f === 'corrupt') { note(d, 'Archive failed integrity or schema compatibility check. Current workspace remains intact.', true); d.append(link('Choose another file', 'UI-050', 'normal')); return; }
    if (f === 'interrupted') { note(d, 'Restore was interrupted before completion. Your previous workspace and recovery copy remain intact.', true); d.append(link('Back to Backups', 'UI-048')); return; }
    if (f === 'restored') {
      note(d, 'Prepared restore complete. All Jira identities are disconnected until you re-verify credentials; restored Pending drafts are held safely; no timer was resumed and zero Jira sends were replayed.');
      d.append(actions(link('Review held drafts in Pending', 'UI-034'), link('Reconnect in Connections', 'UI-017')));
      return;
    }
    if (f === 'never-consent') {
      note(d, 'Automatic backups are set to Never, so no automatic pre-restore recovery copy will be created unless you explicitly continue without one or cancel.');
      d.append(actions(link('Continue restore without recovery copy', 'UI-050', 'restored'), link('Cancel restore', 'UI-048')));
      return;
    }
    if (f === 'preview') {
      const r = F.restorePreview;
      d.append(el('p', 'Validated archive: ' + r.file + ' (' + r.created + ', ' + r.schema + ')'), el('p', 'Contents: ' + r.counts, 'help'));
      note(d, 'A pre-restore local recovery copy will be written before replacing workspace data. Restored accounts start disconnected and timers will not auto-resume.');
      d.append(actions(link('Replace local workspace (preview)', 'UI-050', 'restored'), link('Simulate Never-mode consent', 'UI-050', 'never-consent'), link('Cancel', 'UI-048')));
      return;
    }

    d.append(el('section', 'Windows Open Picker proxy: ' + F.restorePreview.file, 'os-proxy'));
    const p1 = field(d, 'rest-pass', 'Archive password (synthetic sample)', state.restorePass, v => { state.restorePass = v; }, 'password');
    p1.placeholder = 'Synthetic sample passphrase only';
    const unlockBtn = link('Unlock & preview contents', 'UI-050', 'preview', 'upload'); unlockBtn.className = 'primary';
    d.append(actions(unlockBtn, link('Simulate wrong password', 'UI-050', 'wrong-password'), link('Simulate corrupt archive', 'UI-050', 'corrupt'), link('Cancel', 'UI-048')));
  }
};

S['UI-051'] = {
  layoutReviewed: true,
  status: () => 'Privacy & local erase | never deletes remote Jira records',
  scenarios: [
    ['normal', 'Disconnect vs Erase comparison'],
    ['confirm', 'Confirm full local erasure'],
    ['blocked-guards', 'Active timer & Needs checking warnings'],
    ['partial', 'Partial cleanup failure'],
    ['erased', 'Local workspace erased (exports preserved)']
  ],
  render(root, f) {
    settingsNav(root, 'UI-051');
    const p = panel(root, 'Privacy & local data erasure', 'Disconnect removes one Jira account credential while keeping local drafts. Full local erasure deletes owned database, managed automatic backups and local keys, while preserving user-exported CSV/notes/portable backup files. Never deletes remote Jira worklogs.');
    if (f === 'blocked-guards') {
      note(p, 'Guard warning: you have an active timer (45m) and 1 Needs checking entry (PN-7, 20m). Resolve or explicitly acknowledge them before erasing local data.', true);
      p.append(actions(link('Review timer', 'UI-012'), link('Reconcile Needs checking', 'UI-038'), link('Proceed to erase confirmation', 'UI-051', 'confirm')));
      return;
    }
    if (f === 'confirm') {
      note(p, 'Final confirmation: erase all owned local data, managed automatic backups and stored credential handles on this device? Manual exports in C:\\Samples\\ remain untouched; remote Jira is never modified.', true);
      const eraseGo = link('Erase owned local data (preview)', 'UI-051', 'erased', 'trash'); eraseGo.className = 'btn-danger';
      p.append(actions(eraseGo, link('Simulate partial cleanup', 'UI-051', 'partial'), link('Cancel', 'UI-051', 'normal')));
      return;
    }
    if (f === 'partial') {
      note(p, 'Partial cleanup: SQLite data erased, but 1 managed backup file was locked by another process. Retry cleanup after closing external handles.', true);
      p.append(link('Return to Privacy', 'UI-051', 'normal'));
      return;
    }
    if (f === 'erased') {
      note(p, 'Prepared erasure complete. Owned local data and managed backups were removed; user-chosen exports were preserved; zero remote Jira records were touched.');
      p.append(link('Return to First Launch', 'UI-003'));
      return;
    }
    const eraseBtn = link('Erase all owned local data…', 'UI-051', 'confirm', 'trash'); eraseBtn.className = 'btn-danger';
    p.append(actions(link('Disconnect one account instead', 'UI-019', 'normal', 'settings'), link('Review active guards before erase', 'UI-051', 'blocked-guards', 'eye'), eraseBtn));
  }
};

S['UI-052'] = {
  layoutReviewed: true,
  status: () => 'About, licenses & manual updates | no telemetry or auto-updater',
  scenarios: [
    ['normal', 'Version, licenses & manual update'],
    ['checking', 'Manual update check (simulated)'],
    ['up-to-date', 'Up to date (simulated)'],
    ['offline', 'Manual check unavailable offline']
  ],
  render(root, f) {
    settingsNav(root, 'UI-052');
    const p = panel(root, 'About Worklog Studio', 'Local-first Windows desktop time tracker. No telemetry, no analytics and no background auto-updater.');
    const dl = el('dl', '', 'detail-list');
    for (const [k, v] of [
      ['Version', F.about.version],
      ['Licenses', F.about.license],
      ['Support contact', F.about.contact],
      ['Code signing', F.about.signing],
      ['Updates', F.about.updates]
    ]) dl.append(el('dt', k), el('dd', v));
    p.append(dl);
    if (f === 'checking') note(p, 'Simulated manual update check in progress... (no network call is made by this HTML prototype).');
    if (f === 'up-to-date') note(p, 'Simulated result: no newer release listed. Downloads always require explicit user action.');
    if (f === 'offline') note(p, 'Offline: manual update check is unavailable. Local work continues normally.');
    p.append(actions(link('Simulate manual update check', 'UI-052', 'up-to-date', 'refresh'), link('Review OS install/upgrade handoffs', 'UI-053', 'normal', 'layers')));
  }
};

S['UI-053'] = {
  layoutReviewed: true,
  status: () => 'OS handoffs storyboard | simulated Windows flows (not native acceptance)',
  scenarios: [
    ['normal', 'NSIS install & SmartScreen trust disclosure'],
    ['upgrade', 'Manual upgrade & schema migration'],
    ['upgrade-failed', 'Upgrade migration failure & safe rollback'],
    ['uninstall', 'Uninstall preserves or removes owned data explicitly']
  ],
  render(root, f) {
    settingsNav(root, 'UI-053');
    const p = panel(root, 'Windows install & upgrade OS handoffs (storyboard)', 'Simulated Windows OS handoffs for design review only. Native installer, Authenticode signing, WebView2 runtime and DPI behavior are verified separately in Phase 7 release tasks.');
    const box = el('section', '', 'os-proxy');
    if (f === 'upgrade') {
      box.append(el('h3', 'Simulated Windows manual upgrade'), el('p', 'User launches downloaded NSIS installer -> existing app closes cleanly -> pre-upgrade local recovery copy written -> SQLite migrates v4 -> v5 -> workspace opens without altering Pending drafts.'));
    } else if (f === 'upgrade-failed') {
      box.append(el('h3', 'Simulated upgrade failure & recovery'), el('p', 'Migration interrupted -> app refuses to overwrite database silently -> guides user to restore pre-upgrade recovery copy (UI-050) or inspect Startup Recovery (UI-002).'));
    } else if (f === 'uninstall') {
      box.append(el('h3', 'Simulated Windows uninstall'), el('p', 'Uninstall removes application binaries. Owned local workspace data and managed backups are removed only if explicitly chosen; user-exported CSV/notes/portable backups are never deleted by the uninstaller.'));
    } else {
      box.append(el('h3', 'Simulated Windows NSIS install & trust notice'), el('p', 'Code signing publisher is currently Pending owner release decision. Until signed, Windows SmartScreen may show an unsigned-publisher warning. No elevated admin rights required for per-user install.'));
    }
    p.append(box, actions(link('Install / SmartScreen', 'UI-053', 'normal'), link('Manual upgrade', 'UI-053', 'upgrade'), link('Upgrade failure', 'UI-053', 'upgrade-failed'), link('Uninstall', 'UI-053', 'uninstall')));
  }
};
})();

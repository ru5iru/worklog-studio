/* JWD-146: Pending queue cards with status pills/filters, exact approvals, split/bulk outcomes, 3-column conflict comparison & Needs checking recovery. */
(() => {
'use strict';
const { el, icon, go, button: b, link, actions, note, panel, dialog, back } = window.prototypeUI;
const F = window.prototypePendingFixtures;
const S = window.prototypeScreens;

const initial = () => ({
  selectedId: 'PND-101',
  statusFilter: 'all',
  splitPart1Approved: false,
  splitPart2Approved: false,
  conflictDecision: null,
  reconcileDecision: null
});
let state = initial();
(window.prototypeResetters ||= []).push(() => { state = initial(); });

const itemCategory = item => {
  if (/conflict/i.test(item.status)) return 'conflict';
  if (/needs checking/i.test(item.status)) return 'checking';
  if (/held/i.test(item.status)) return 'held';
  return 'ready';
};

S['UI-034'] = {
  layoutReviewed: true,
  status: () => 'Pending changes | explicit per-entry approval required',
  scenarios: [
    ['normal', 'Mixed queue (ready, conflict, checking, held)'],
    ['empty', 'No pending changes'],
    ['loading', 'Loading local pending queue'],
    ['offline', 'Offline (queue readable, send unavailable)'],
    ['error', 'Queue read error']
  ],
  render(root, f) {
    const toolbar = el('div', '', 'projects-toolbar');
    const chips = el('div', '', 'chip-group');
    chips.setAttribute('aria-label', 'Pending status filter');
    const counts = {
      all: F.items.length,
      ready: F.items.filter(i => itemCategory(i) === 'ready').length,
      conflict: F.items.filter(i => itemCategory(i) === 'conflict').length,
      checking: F.items.filter(i => itemCategory(i) === 'checking').length,
      held: F.items.filter(i => itemCategory(i) === 'held').length
    };
    for (const [val, lbl] of [['all', 'All'], ['ready', 'Ready'], ['conflict', 'Conflict'], ['checking', 'Needs checking'], ['held', 'Held']]) {
      const c = b(`${lbl} (${counts[val]})`, () => { state.statusFilter = val; go('UI-034', f); });
      c.className = 'chip' + (state.statusFilter === val ? ' active' : '');
      c.setAttribute('aria-pressed', String(state.statusFilter === val));
      chips.append(c);
    }
    const bulkBtn = link('Bulk local create', 'UI-033', 'normal', 'layers');
    bulkBtn.style.marginLeft = 'auto';
    toolbar.append(chips, bulkBtn);
    root.append(toolbar);
    root.append(el('p', 'Only unpublished drafts, staged edits/deletes/splits and unresolved outcomes live here. Confirmed entries leave Pending with a minimal receipt — no permanent full published-worklog mirror is kept.', 'summary-scope-bar'));

    if (f === 'loading') { note(root, 'Loading local pending changes...'); return; }
    if (f === 'error') { note(root, 'Pending queue could not be read in this sample. No entries were deleted or sent.', true); root.append(link('Retry sample', 'UI-034', 'normal', 'refresh')); return; }
    if (f === 'empty') { note(root, 'No pending changes. Everything reviewed has been settled or saved locally without a destination.'); root.append(link('Open Today', 'UI-005', 'normal', 'clock')); return; }
    if (f === 'offline') note(root, 'Offline. You can inspect or edit staged items locally, but provider publication is unavailable until back online.');

    const visible = F.items.filter(item => state.statusFilter === 'all' || itemCategory(item) === state.statusFilter);
    const list = el('div', '', 'today-entry-list');
    for (const item of visible) {
      const cat = itemCategory(item);
      const card = el('article', '', 'wl-entry');
      const r1 = el('div', '', 'wl-row1');
      r1.append(
        el('span', item.issueKey, 'key-badge'),
        el('div', item.kind + ' (' + item.id + ')', 'wl-title'),
        el('span', item.status, 'status-pill ' + cat),
        el('span', item.duration, 'wl-dur')
      );
      const r2 = el('div', '', 'wl-row2');
      r2.append(el('span', item.account + ' · ' + item.when + ' · ' + item.description, 'wl-desc'));
      const act = el('div', '', 'actions');
      if (item.id === 'PND-101') {
        const btn = link('Review & approve', 'UI-035', 'normal', 'send');
        btn.id = 'pending-approve-101';
        btn.className = 'primary';
        if (f === 'offline') btn.disabled = true;
        act.append(btn);
      } else if (item.id === 'PND-102') {
        act.append(link('Compare & resolve', 'UI-037', 'normal', 'edit'));
      } else if (item.id === 'PND-103') {
        act.append(link('Review split pair', 'UI-036', 'normal', 'split'));
      } else if (item.id === 'PND-104') {
        act.append(link('Reconcile', 'UI-038', 'normal', 'eye'));
      } else if (item.id === 'PND-105') {
        act.append(link('Reconnect account', 'UI-017', 'normal', 'settings'));
      }
      r2.append(act);
      card.append(r1, r2);
      list.append(card);
    }
    root.append(list);
  }
};

S['UI-035'] = {
  layoutReviewed: true,
  status: () => 'Exact-entry approval | single entry only',
  scenarios: [
    ['normal', 'Exact-entry confirmation'],
    ['retry', 'Explicit retry after failure'],
    ['stale', 'Stale or changed revision rejected'],
    ['busy', 'Entry claimed / send already active'],
    ['sending', 'Sending approved entry'],
    ['confirmed', 'Confirmed minimal receipt']
  ],
  render(root, f) {
    const item = F.items[0];
    const d = dialog(root, f === 'retry' ? 'Approve exact retry' : 'Approve exact publication', () => back('UI-034', 'normal', 'pending-approve-101'));
    const dl = el('dl', '', 'detail-list');
    for (const [k, v] of [
      ['Account', item.account],
      ['Issue', item.issueKey],
      ['Action', item.kind + ' (' + item.id + ')'],
      ['Revision', item.revision],
      ['Duration', item.duration],
      ['Start / Zone', item.when],
      ['Estimate', item.estimate],
      ['Description', item.description]
    ]) dl.append(el('dt', k), el('dd', v));
    d.append(dl);

    if (f === 'stale') {
      note(d, 'Approval rejected: this draft changed after the review opened (expected rev-1, found rev-2). Re-review the updated entry before approving.', true);
      d.append(actions(link('Reload exact review', 'UI-035', 'normal', 'refresh'), link('Cancel', 'UI-034')));
      return;
    }
    if (f === 'busy') {
      note(d, 'This entry is already claimed by an in-flight operation. Duplicate sends are blocked until the active attempt resolves.', true);
      d.append(actions(link('Inspect Needs checking', 'UI-038', 'normal', 'eye'), link('Back to Pending', 'UI-034')));
      return;
    }
    if (f === 'confirmed') {
      note(d, 'Prepared confirmation: Jira accepted ' + item.issueKey + ' (' + item.duration + '). Minimal receipt recorded; local draft cleaned up.');
      d.append(actions(link('View minimal receipt', 'UI-039', 'confirmed', 'check'), link('Back to Pending', 'UI-034')));
      return;
    }

    note(d, f === 'retry'
      ? 'Previous send failed with a known rejection before Jira changed state. Approving here authorizes this single retry only.'
      : 'Approving authorizes this single exact entry only. No other Pending item is included.');
    const sendBtn = link(f === 'sending' ? 'Sending to Jira (preview)...' : 'Approve and publish this entry', 'UI-035', 'confirmed', 'send');
    sendBtn.className = 'primary';
    sendBtn.disabled = f === 'sending';
    d.append(actions(sendBtn, link('Simulate stale revision', 'UI-035', 'stale'), link('Cancel', 'UI-034')));
  }
};

S['UI-036'] = {
  layoutReviewed: true,
  status: () => 'Split & bulk publication outcomes | ordered per-entry review',
  scenarios: [
    ['normal', 'Approve both split parts before ordered send'],
    ['partial', 'Partial split (Part 1 confirmed, Part 2 failed)'],
    ['unknown', 'Split outcome unknown after send'],
    ['bulk-mixed', 'Per-entry bulk outcomes (no blind resend)']
  ],
  render(root, f) {
    const p = panel(root, 'Split & bulk publication review', 'Work Jira · alex@work.example.invalid · EX-42. Both split parts must be explicitly approved before ordered execution begins.');
    if (f === 'partial') {
      note(p, 'Partial split outcome: Part 1 (original ID WL-9041 updated to 1h) succeeded; Part 2 (new 30m entry) was rejected. Original ID WL-9041 is retained and no destructive rollback was attempted.', true);
      p.append(actions(link('Review Part 2 retry', 'UI-035', 'retry', 'refresh'), link('Back to Pending', 'UI-034')));
      return;
    }
    if (f === 'unknown') {
      note(p, 'Network dropped while sending Part 2 after Part 1 succeeded. Part 2 is marked Needs checking (30m unresolved) and separated from confirmed totals. No automatic resend.', true);
      p.append(actions(link('Reconcile Part 2', 'UI-038', 'normal', 'eye'), link('Back to Pending', 'UI-034')));
      return;
    }
    if (f === 'bulk-mixed') {
      note(p, 'Per-entry bulk review outcomes (each approved individually, never blanket-sent):');
      const ul = el('ul', '', 'flow-list');
      ul.append(
        el('li', 'EX-42 (45m): Confirmed (minimal receipt WL-9110).'),
        el('li', 'EX-58 (30m): Known rejection (issue closed) — retained in Pending for edit or discard.'),
        el('li', 'EX-99 (25m): Needs checking (timeout after send) — isolated until reconciled.')
      );
      p.append(ul, actions(link('Reconcile EX-99', 'UI-038', 'normal', 'eye'), link('Back to Pending', 'UI-034')));
      return;
    }

    const p1 = b(state.splitPart1Approved ? 'Part 1 approved: Update WL-9041 to 1h' : 'Approve Part 1: Update original WL-9041 (1h at 09:30)', () => { state.splitPart1Approved = !state.splitPart1Approved; go('UI-036', 'normal'); }, false, 'check');
    p1.setAttribute('aria-pressed', String(state.splitPart1Approved));
    const p2 = b(state.splitPart2Approved ? 'Part 2 approved: Create new 30m at 10:30' : 'Approve Part 2: Create new entry (30m at 10:30)', () => { state.splitPart2Approved = !state.splitPart2Approved; go('UI-036', 'normal'); }, false, 'check');
    p2.setAttribute('aria-pressed', String(state.splitPart2Approved));
    const exec = link('Run ordered split send (preview)', 'UI-039', 'confirmed', 'send');
    exec.className = 'primary';
    exec.disabled = !(state.splitPart1Approved && state.splitPart2Approved);
    p.append(actions(p1, p2), note(p, state.splitPart1Approved && state.splitPart2Approved ? 'Both parts approved. Ordered send will update original ID WL-9041 first, then create Part 2.' : 'Approve both parts separately before ordered execution is enabled.'), actions(exec, link('Simulate partial split', 'UI-036', 'partial'), link('Back to Pending', 'UI-034')));
  }
};

S['UI-037'] = {
  layoutReviewed: true,
  status: () => 'Conflict comparison | fresh preflight required after resolution',
  scenarios: [
    ['normal', 'Compare Base, Local and Latest'],
    ['resolved', 'Resolved — fresh exact approval required'],
    ['discarded', 'Local edit discarded'],
    ['error', 'Refresh latest failed']
  ],
  render(root, f) {
    const c = F.conflict;
    const d = dialog(root, 'Resolve remote conflict', () => back('UI-034', 'normal', 'screen'));
    d.classList.add('dialog-conflict');
    d.append(el('p', c.account + ' · ' + c.issueKey + ' · ' + c.remoteId + ' (' + c.id + ')', 'help'));
    if (f === 'resolved') {
      note(d, 'Local resolution saved as rev-6. Prior approval was invalidated; a fresh preflight and exact approval are required before publishing.');
      d.append(actions(link('Open fresh exact approval', 'UI-035', 'normal', 'send'), link('Back to Pending', 'UI-034')));
      return;
    }
    if (f === 'discarded') {
      note(d, 'Staged local edit discarded. Jira retains the latest remote worklog (' + c.latest.duration + ').');
      d.append(actions(link('Back to Pending', 'UI-034')));
      return;
    }
    if (f === 'error') {
      note(d, 'Could not fetch latest remote revision in this sample. Previous approval remains invalid.', true);
    }

    const cols = el('div', '', 'conflict-grid');
    for (const [label, snap] of [['Base (when staged)', c.base], ['Your local edit', c.local], ['Latest in Jira', c.latest]]) {
      const box = el('section', '', 'conflict-col');
      box.append(el('h3', label), el('strong', snap.duration, 'mono-cell'), el('p', snap.start, 'help'), el('p', snap.description));
      cols.append(box);
    }
    const keepBtn = link('Keep my local edit', 'UI-037', 'resolved', 'check'); keepBtn.className = 'primary';
    const discBtn = link('Discard local edit', 'UI-037', 'discarded', 'trash'); discBtn.className = 'btn-danger';
    d.append(cols, actions(keepBtn, link('Revise in edit form', 'UI-030', 'normal', 'edit'), discBtn, link('Cancel', 'UI-034')));
  }
};

S['UI-038'] = {
  layoutReviewed: true,
  status: () => 'Needs checking | read-only verification before any decision',
  scenarios: [
    ['normal', 'Read-only candidates & evidence'],
    ['loading', 'Reading remote candidates (read-only)'],
    ['linked', 'Linked to verified remote outcome'],
    ['not-applied', 'Confirmed not applied (ready for new review)'],
    ['unresolved', 'Kept unresolved (isolated from totals)'],
    ['error', 'Candidate read failed']
  ],
  render(root, f) {
    const p = panel(root, 'Reconcile Needs checking', 'Personal Jira · PN-7 · PND-104 (Remote delete of WL-4012, 20m). Connection dropped after send; automatic retry and fuzzy matching are disabled.');
    if (f === 'loading') { note(p, 'Performing read-only lookup on PN-7 to inspect current remote worklogs...'); return; }
    if (f === 'linked') { note(p, 'Recorded explicit decision: remote outcome verified and linked. Entry settled with a minimal receipt.'); p.append(link('View receipt', 'UI-039', 'confirmed', 'check')); return; }
    if (f === 'not-applied') { note(p, 'Recorded explicit decision: WL-4012 is still present on PN-7, so deletion was not applied. Entry returned to Pending for a fresh explicit approval if you still want to delete it.'); p.append(link('Review in Pending', 'UI-034', 'normal', 'send')); return; }
    if (f === 'unresolved') { note(p, 'Entry remains Needs checking. Its 20m stays excluded from confirmed totals and CSV exports until you verify it.'); p.append(link('Back to Pending', 'UI-034')); return; }
    if (f === 'error') { note(p, 'Read-only candidate check failed (offline or timeout). Entry stays safely in Needs checking.', true); }

    const cand = F.candidates[0];
    const box = el('section', '', 'wl-entry');
    box.append(el('h3', 'Read-only remote candidate'), el('p', cand.remoteId + ' · ' + cand.author + ' · ' + cand.started + ' · ' + cand.duration), el('p', cand.matchNote, 'help'));
    const notAppBtn = link('Confirm not applied (return to Pending)', 'UI-038', 'not-applied', 'refresh'); notAppBtn.className = 'primary';
    p.append(box, actions(notAppBtn, link('Link as already applied', 'UI-038', 'linked', 'check'), link('Keep unresolved', 'UI-038', 'unresolved', 'clock')));
  }
};

S['UI-039'] = {
  layoutReviewed: true,
  status: () => 'Publication result | minimal receipt only',
  scenarios: [
    ['confirmed', 'Confirmed minimal receipt & cleanup'],
    ['rejected', 'Known provider rejection'],
    ['cleanup-failed', 'Remote confirmed, local cleanup failed'],
    ['unknown', 'Unknown after send (retained)']
  ],
  render(root, f) {
    const p = panel(root, 'Publication result', 'Work Jira · alex@work.example.invalid · EX-42');
    const copy = {
      confirmed: 'Confirmed: Jira accepted EX-42 (1h 15m, remote ID WL-9110, 30 Dec 2026 10:22 UTC). Local draft cleaned up; only this minimal receipt is retained (no full published-worklog mirror).',
      rejected: 'Known rejection: Jira returned HTTP 400 (issue is closed). No remote worklog was created. Your draft stays editable in Pending.',
      'cleanup-failed': 'Jira confirmed WL-9110, but local draft cleanup failed in this sample. The draft is locked as already-sent so it cannot be accidentally re-sent while local cleanup is retried.',
      unknown: 'Outcome unknown after send. Entry moved to Needs checking; no automatic retry occurred.'
    };
    note(p, copy[f] || copy.confirmed, f === 'rejected' || f === 'cleanup-failed');
    p.append(actions(
      f === 'unknown' ? link('Open Needs checking wizard', 'UI-038', 'normal', 'eye') : link('Back to Pending', 'UI-034', 'normal', 'send'),
      link('Open Summary', 'UI-040', 'normal', 'chart')
    ));
  }
};
})();

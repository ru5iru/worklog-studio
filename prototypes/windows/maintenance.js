/* JWD-145: edit, delete/Undo, duplicate, split (live sum preview) and owned-dialog bulk local staging. No live Jira mutation. */
(() => {
'use strict';
const { el, icon, go, button: b, link, actions, note, field, select, panel, dialog, back } = window.prototypeUI;
const F = window.prototypeMaintenanceFixtures;
const S = window.prototypeScreens;

const initial = () => ({
  origin: 'UI-023',
  originScenario: 'loaded',
  editDuration: F.sourceEntry.duration,
  editDate: F.sourceEntry.date,
  editTime: F.sourceEntry.startTime,
  editZone: F.sourceEntry.timezone,
  editEstimate: F.sourceEntry.estimateMode,
  editEstimateValue: '2h 00m',
  editDesc: F.sourceEntry.description,
  dupDuration: F.sourceEntry.duration,
  dupDate: '2026-12-31',
  dupTime: '10:00',
  dupZone: F.sourceEntry.timezone,
  dupKeepDest: true,
  dupDesc: F.sourceEntry.description,
  splitA: F.splitDefault.firstDuration,
  splitADesc: F.splitDefault.firstDescription,
  splitB: F.splitDefault.secondDuration,
  splitBTime: F.splitDefault.secondTime,
  splitBDesc: F.splitDefault.secondDescription,
  bulkRows: F.bulkRows.map(r => ({ ...r }))
});
let state = initial();
(window.prototypeResetters ||= []).push(() => { state = initial(); });

window.prototypeMaintenanceContext = {
  fromSummary(returnId, returnScenario) {
    state.origin = returnId;
    state.originScenario = returnScenario || 'normal';
  }
};

function returnOrigin() {
  back(state.origin || 'UI-023', state.originScenario || 'loaded', 'screen');
}

const parseMins = s => {
  const txt = String(s || '').trim();
  if (!txt) return 0;
  const h = /(\d+)\s*h/i.exec(txt);
  const m = /(\d+)\s*m/i.exec(txt);
  if (h || m) return (h ? Number(h[1]) * 60 : 0) + (m ? Number(m[1]) : 0);
  return /^\d+$/.test(txt) ? Number(txt) : 0;
};
const fmtMins = mins => mins <= 0 ? '0m' : mins >= 60 ? `${Math.floor(mins / 60)}h${mins % 60 ? ' ' + (mins % 60) + 'm' : ''}` : `${mins}m`;

S['UI-030'] = {
  layoutReviewed: true,
  status: () => 'Staging remote edit / delete locally | zero Jira writes',
  scenarios: [
    ['normal', 'Edit remote worklog (local stage)'],
    ['estimate-manual', 'Manual remaining estimate mode'],
    ['validation', 'Validation error'],
    ['staged', 'Edit staged in Pending'],
    ['stage-error', 'Local stage failed'],
    ['delete-confirm', 'Confirm staged remote deletion'],
    ['delete-staged', 'Deletion staged with Undo'],
    ['delete-undone', 'Staged deletion undone'],
    ['undo-expired', 'Undo expired (explicit recreation note)']
  ],
  render(root, f) {
    const src = F.sourceEntry;
    const d = dialog(root, f.startsWith('delete') || f === 'undo-expired' ? 'Stage remote worklog deletion' : 'Stage edit for remote worklog', returnOrigin);
    d.append(el('p', src.account + ' · ' + src.issueKey + ' · Remote ID ' + src.id, 'help'));

    if (f === 'staged') {
      note(d, 'Prepared edit staged locally in Pending. Original remote start instant (' + src.date + ' ' + src.startTime + ' ' + src.timezone + ') and estimate rule are preserved until explicit Pending approval. Zero Jira writes occurred.');
      d.append(actions(link('Review in Pending', 'UI-034', 'normal', 'send'), b('Return', returnOrigin)));
      return;
    }
    if (f === 'delete-confirm') {
      note(d, 'Staging a deletion queues a pending remove for ' + src.issueKey + ' (' + src.id + ', ' + src.duration + '). Jira is not modified until you explicitly approve the entry in Pending.');
      const delBtn = link('Stage deletion locally', 'UI-030', 'delete-staged', 'trash');
      delBtn.className = 'btn-danger';
      d.append(actions(delBtn, b('Cancel', returnOrigin)));
      return;
    }
    if (f === 'delete-staged') {
      note(d, 'Deletion staged locally for ' + src.id + '. You can undo this staged removal now; remote Jira still holds the original worklog until approved.');
      d.append(actions(link('Undo staged deletion', 'UI-030', 'delete-undone', 'refresh'), link('Open Pending', 'UI-034', 'normal', 'send'), b('Return', returnOrigin)));
      return;
    }
    if (f === 'delete-undone') {
      note(d, 'Staged deletion removed from Pending. Original worklog ' + src.id + ' remains untouched.');
      d.append(actions(b('Return', returnOrigin)));
      return;
    }
    if (f === 'undo-expired') {
      note(d, 'Bounded Undo window expired in this sample. If a deletion was already published, restoring work creates a new worklog entry with a new remote ID rather than reviving the deleted ID.');
      d.append(actions(link('Open Pending', 'UI-034', 'normal', 'send'), b('Return', returnOrigin)));
      return;
    }

    if (f === 'stage-error') note(d, 'Local staging failed in this sample. Your typed edits remain in the form; nothing was sent to Jira.', true);
    if (f === 'validation') note(d, 'Enter a positive duration and valid start time before staging.', true);

    const form = el('form', '', 'flow-form');
    form.noValidate = true;
    form.addEventListener('submit', e => { e.preventDefault(); go('UI-030', state.editDuration.trim() ? 'staged' : 'validation'); });
    const pair = el('div', '', 'field-pair');
    const dur = field(pair, 'edit-duration', 'Duration', f === 'validation' ? '' : state.editDuration, v => { state.editDuration = v; });
    if (f === 'validation') dur.setAttribute('aria-invalid', 'true');
    field(pair, 'edit-date', 'Intended local date', state.editDate, v => { state.editDate = v; });
    form.append(pair);
    const pair2 = el('div', '', 'field-pair');
    field(pair2, 'edit-time', 'Intended start time', state.editTime, v => { state.editTime = v; });
    const tz = field(pair2, 'edit-zone', 'IANA timezone (preserved)', state.editZone, v => { state.editZone = v; });
    tz.readOnly = true;
    form.append(pair2);
    const mode = f === 'estimate-manual' ? 'new' : state.editEstimate;
    select(form, 'edit-estimate', 'Remaining estimate rule', [
      ['auto', 'Auto-adjust remaining estimate (default)'],
      ['leave', 'Leave remaining estimate unchanged'],
      ['new', 'Set explicit remaining estimate']
    ], mode, v => { state.editEstimate = v; if (v === 'new') go('UI-030', 'estimate-manual'); });
    if (mode === 'new') field(form, 'edit-estimate-value', 'Explicit remaining estimate', state.editEstimateValue, v => { state.editEstimateValue = v; });
    field(form, 'edit-desc', 'Description', state.editDesc, v => { state.editDesc = v; }, 'textarea');
    const saveBtn = el('button', '', 'primary'); saveBtn.type = 'submit';
    saveBtn.append(icon('check', 14), document.createTextNode('Stage edit in Pending'));
    const delTrigger = link('Stage deletion…', 'UI-030', 'delete-confirm', 'trash');
    delTrigger.className = 'btn-danger';
    form.append(actions(saveBtn, delTrigger, b('Cancel', returnOrigin)));
    d.append(form);
  }
};

S['UI-031'] = {
  layoutReviewed: true,
  status: () => 'Duplicate worklog | local draft only',
  scenarios: [
    ['normal', 'Prefilled duplicate review'],
    ['unbound', 'Cleared destination (local only)'],
    ['validation', 'Invalid date or duration'],
    ['saved', 'Saved as local draft'],
    ['error', 'Local save failed']
  ],
  render(root, f) {
    const src = F.sourceEntry;
    const d = dialog(root, 'Duplicate worklog', returnOrigin);
    d.append(el('p', 'Source: ' + src.issueKey + ' (' + src.id + ', ' + src.duration + '). Duplicating creates a new local draft and leaves the original entry untouched.', 'help'));
    if (f === 'saved') {
      note(d, 'Duplicate saved locally as a new unpublished draft. Original worklog ' + src.id + ' was not modified and nothing was published to Jira.');
      d.append(actions(link('View in Today', 'UI-005', 'normal', 'clock'), link('Review in Pending', 'UI-034', 'normal', 'send'), b('Close', returnOrigin)));
      return;
    }
    if (f === 'error') note(d, 'Local save failed in this sample. Your duplicate draft remains in the form.', true);
    if (f === 'validation') note(d, 'Provide a valid duration and visible local date/time before saving.', true);

    const keepDest = f === 'unbound' ? false : state.dupKeepDest;
    const form = el('form', '', 'flow-form');
    form.noValidate = true;
    form.addEventListener('submit', e => { e.preventDefault(); go('UI-031', state.dupDuration.trim() ? 'saved' : 'validation'); });
    const pair = el('div', '', 'field-pair');
    const dur = field(pair, 'dup-duration', 'Duration', f === 'validation' ? '' : state.dupDuration, v => { state.dupDuration = v; });
    if (f === 'validation') dur.setAttribute('aria-invalid', 'true');
    field(pair, 'dup-date', 'Local date', state.dupDate, v => { state.dupDate = v; });
    form.append(pair);
    const pair2 = el('div', '', 'field-pair');
    field(pair2, 'dup-time', 'Start time', state.dupTime, v => { state.dupTime = v; });
    const tz = field(pair2, 'dup-zone', 'IANA timezone', state.dupZone, v => { state.dupZone = v; });
    tz.readOnly = true;
    form.append(pair2);
    select(form, 'dup-destination', 'Destination binding', [
      ['keep', 'Keep destination: ' + src.account + ' | ' + src.issueKey],
      ['clear', 'Clear destination (save as unassigned local draft)']
    ], keepDest ? 'keep' : 'clear', v => { state.dupKeepDest = v === 'keep'; go('UI-031', v === 'keep' ? 'normal' : 'unbound'); });
    field(form, 'dup-desc', 'Description', state.dupDesc, v => { state.dupDesc = v; }, 'textarea');
    const submit = el('button', '', 'primary'); submit.type = 'submit';
    submit.append(icon('copy', 14), document.createTextNode('Save duplicate locally'));
    form.append(actions(submit, b('Cancel', returnOrigin)));
    d.append(form);
  }
};

S['UI-032'] = {
  layoutReviewed: true,
  status: () => 'Split staging | original ID retained on Part 1',
  scenarios: [
    ['normal', 'Two positive parts matching total'],
    ['validation-total', 'Parts do not sum to original total'],
    ['validation-zero', 'Non-positive part rejected'],
    ['staged', 'Split pair staged in Pending'],
    ['error', 'Local split staging failed']
  ],
  render(root, f) {
    const src = F.sourceEntry;
    const d = dialog(root, 'Stage worklog split', returnOrigin);
    d.append(el('p', src.account + ' · ' + src.issueKey + ' · Original ' + src.id + ' (' + src.duration + ' at ' + src.date + ' ' + src.startTime + ' ' + src.timezone + ')', 'help'));
    if (f === 'staged') {
      note(d, 'Split staged locally as two linked Pending operations: Part 1 updates original ID ' + src.id + ' (' + state.splitA + ') and Part 2 creates a new entry (' + state.splitB + ' at ' + state.splitBTime + '). Both require explicit approval in Pending before ordered send.');
      d.append(actions(link('Review split in Pending', 'UI-036', 'normal', 'send'), b('Return', returnOrigin)));
      return;
    }
    if (f === 'validation-total') note(d, 'Prepared check: Part 1 (45m) + Part 2 (30m) = 1h 15m, which does not equal the original 1h 30m total. Total must remain unchanged.', true);
    if (f === 'validation-zero') note(d, 'Both split parts must have positive durations greater than 0m.', true);
    if (f === 'error') note(d, 'Could not stage split locally in this sample. Original worklog ' + src.id + ' is untouched.', true);

    const form = el('form', '', 'flow-form');
    form.noValidate = true;
    form.addEventListener('submit', e => { e.preventDefault(); go('UI-032', 'staged'); });

    const sumBar = el('div', '', 'split-sum');
    const submit = el('button', '', 'primary'); submit.type = 'submit';
    submit.append(icon('split', 14), document.createTextNode('Stage split pair locally'));

    const initA = f === 'validation-total' ? '45m' : f === 'validation-zero' ? '0m' : state.splitA;
    const initB = state.splitB;
    const updateSum = (valA, valB) => {
      const m1 = parseMins(valA), m2 = parseMins(valB), tot = m1 + m2;
      const ok = m1 > 0 && m2 > 0 && tot === src.durationMinutes;
      sumBar.className = 'split-sum ' + (ok ? 'ok' : 'bad');
      sumBar.textContent = m1 <= 0 || m2 <= 0
        ? `${fmtMins(m1)} + ${fmtMins(m2)} = ${fmtMins(tot)} ≠ ${src.duration} ✗ (both parts must be > 0m)`
        : ok
          ? `${fmtMins(m1)} + ${fmtMins(m2)} = ${fmtMins(tot)} ✓`
          : `${fmtMins(m1)} + ${fmtMins(m2)} = ${fmtMins(tot)} ≠ ${src.duration} ✗ (total must match original)`;
      submit.disabled = !ok;
    };

    const fs1 = el('fieldset');
    fs1.append(el('legend', 'Part 1 — retains original remote ID ' + src.id + ' at ' + src.startTime));
    const inpA = field(fs1, 'split-a-dur', 'Part 1 duration', initA, v => { state.splitA = v; updateSum(v, inpB.value); });
    field(fs1, 'split-a-desc', 'Part 1 description', state.splitADesc, v => { state.splitADesc = v; }, 'textarea');
    form.append(fs1);

    const fs2 = el('fieldset');
    fs2.append(el('legend', 'Part 2 — new staged entry'));
    const p2 = el('div', '', 'field-pair');
    const inpB = field(p2, 'split-b-dur', 'Part 2 duration', initB, v => { state.splitB = v; updateSum(inpA.value, v); });
    field(p2, 'split-b-time', 'Part 2 start time (' + src.timezone + ')', state.splitBTime, v => { state.splitBTime = v; });
    fs2.append(p2);
    field(fs2, 'split-b-desc', 'Part 2 description', state.splitBDesc, v => { state.splitBDesc = v; }, 'textarea');
    form.append(fs2);

    updateSum(initA, initB);
    form.append(sumBar, actions(submit, b('Cancel', returnOrigin)));
    d.append(form);
  }
};

S['UI-033'] = {
  layoutReviewed: true,
  status: () => 'Bulk local creation | no blanket publication approval',
  scenarios: [
    ['normal', 'Multi-issue local staging'],
    ['validation', 'Per-row validation errors'],
    ['empty', 'No rows selected'],
    ['staged', 'All valid rows saved locally'],
    ['partial-error', 'Partial local save outcome']
  ],
  render(root, f) {
    const p = panel(root, 'Bulk local worklog creation', 'Work Jira · alex@work.example.invalid · Asia/Colombo (UTC+05:30). Saving stages unpublished local drafts only; each entry still requires individual review in Pending.');
    if (f === 'empty' || !state.bulkRows.length) {
      note(p, 'No issues queued for bulk local creation. Select issues from Assigned Issues or reload sample rows.');
      p.append(actions(link('Browse Assigned Issues', 'UI-020', 'normal', 'list'), b('Load sample rows', () => { state.bulkRows = F.bulkRows.map(r => ({ ...r })); go('UI-033', 'normal'); }, false, 'refresh')));
      return;
    }
    if (f === 'staged') {
      note(p, 'Prepared outcome: local drafts staged in Pending. Zero Jira requests were sent; no blanket publication approval exists.');
      p.append(actions(link('Review in Pending', 'UI-034', 'normal', 'send'), link('Back to Today', 'UI-005', 'normal', 'clock')));
      return;
    }
    if (f === 'partial-error') {
      note(p, 'Prepared outcome: 2 rows staged locally (EX-42, EX-58); 1 row (EX-99) failed local validation and remains editable below. Nothing was published.', true);
    } else if (f === 'validation') {
      note(p, 'Row 3 (EX-99) requires a positive duration before staging. Fix or remove invalid rows.', true);
    }

    const list = el('div', '', 'today-entry-list');
    state.bulkRows.forEach((row, idx) => {
      const card = el('article', '', 'wl-entry');
      const head = el('div', '', 'wl-row1');
      const rmBtn = b('', () => { state.bulkRows.splice(idx, 1); go('UI-033', state.bulkRows.length ? 'normal' : 'empty'); }, false, 'x');
      rmBtn.className = 'btn-icon btn-ghost'; rmBtn.setAttribute('aria-label', 'Remove row ' + row.issueKey); rmBtn.title = 'Remove row';
      head.append(el('span', row.issueKey, 'key-badge'), el('div', row.title, 'wl-title'), el('span', row.date + ' ' + row.startTime, 'local-tag'), rmBtn);
      card.append(head);
      const pair = el('div', '', 'field-pair');
      const dur = field(pair, 'bulk-dur-' + idx, 'Duration', row.duration, v => { row.duration = v; });
      if ((f === 'validation' || f === 'partial-error') && !row.duration.trim()) dur.setAttribute('aria-invalid', 'true');
      field(pair, 'bulk-desc-' + idx, 'Description', row.description, v => { row.description = v; });
      card.append(pair);
      if ((f === 'validation' || f === 'partial-error') && !row.duration.trim()) {
        card.append(el('p', 'Row ' + (idx + 1) + ': enter a duration (for example 30m).', 'error-text'));
      }
      list.append(card);
    });
    p.append(list);
    p.append(actions(
      b('Save all valid rows locally', () => {
        const hasInvalid = state.bulkRows.some(r => !r.duration.trim());
        go('UI-033', hasInvalid ? 'validation' : 'staged');
      }, true, 'check'),
      link('Cancel', 'UI-020')
    ));
  }
};
})();

/* JWD-142: jira-time-tracker TimerChip & FloatingTimer parity (live ephemeral 1s tick, Play/Pause circle, Pop out & Stop). */
(() => {
'use strict';
const { el, icon, go, button: b, link, actions, note, field, select, panel, dialog, back } = window.prototypeUI;
const S = window.prototypeScreens;

const contexts = {
  local: { key: 'LOCAL', label: 'Atlas / Planning', full: 'Atlas / Planning' },
  issue: { key: 'EX-42', label: 'Review the worklog interface', full: 'Work Jira | team-a.example.invalid | EX-42' },
  personal42: { key: 'EX-42', label: 'Personal Jira · EX-42', full: 'Personal Jira | personal@example.invalid | team-b.example.invalid | EX-42' },
  personal99: { key: 'EX-99', label: 'Personal Jira · EX-99', full: 'Personal Jira | personal@example.invalid | team-b.example.invalid | EX-99' },
  personal7: { key: 'PN-7', label: 'Personal Jira · PN-7', full: 'Personal Jira | personal@example.invalid | team-b.example.invalid | PN-7' },
  work99: { key: 'EX-99', label: 'Work Jira · EX-99', full: 'Work Jira | work@example.invalid | team-a.example.invalid | EX-99' },
  next: { key: 'EX-58', label: 'Prepare the local workspace handoff', full: 'Work Jira | team-a.example.invalid | EX-58' },
  long: { key: 'EX-42', label: 'Review the complete local workspace and handoff documentation', full: 'Work Jira | team-a.example.invalid | EX-42 | Review the complete local workspace and handoff documentation' }
};

const initial = () => ({
  phase: 'running',
  elapsedSecs: 2700, // 00:45:00
  fresh: false,
  context: 'issue',
  reviewPhase: 'running',
  purpose: 'save',
  nextContext: 'next',
  duration: '45m',
  description: 'Plan the worklog review',
  noteText: 'Remember to review the local workspace.',
  notesResolved: false,
  noteDirty: false,
  noteDecision: '',
  sleepResolved: true,
  sleepChoice: '',
  floating: false
});
let state = initial();
(window.prototypeResetters ||= []).push(() => { state = initial(); notifyListeners(); });

const listeners = new Set();
const notifyListeners = () => listeners.forEach(fn => fn());

const pad2 = n => String(n).padStart(2, '0');
const formatHMS = secs => {
  const s = Math.max(0, Math.floor(secs));
  const h = Math.floor(s / 3600), m = Math.floor((s % 3600) / 60), rem = s % 60;
  return `${pad2(h)}:${pad2(m)}:${pad2(rem)}`;
};

// Ephemeral 1s prototype tick while running (never persists; Reset restores 00:45:00)
setInterval(() => {
  if (state.phase === 'running') {
    state.elapsedSecs += 1;
    document.querySelectorAll('[data-live-timer="true"]').forEach(n => { n.textContent = formatHMS(state.elapsedSecs); });
  }
}, 1000);

const begin = () => { state.phase = 'running'; state.fresh = true; state.elapsedSecs = 0; state.duration = '1m'; state.description = ''; state.sleepChoice = ''; notifyListeners(); };
const togglePause = () => {
  if (state.phase === 'idle') return;
  state.phase = state.phase === 'paused' ? 'running' : 'paused';
  notifyListeners();
};
const complete = () => {
  if (state.purpose === 'quit') { state.phase = 'idle'; notifyListeners(); go('UI-016', 'quit-saved'); }
  else if (state.purpose === 'switch') { begin(); state.context = state.nextContext; notifyListeners(); go('UI-012', 'switched'); }
  else { state.phase = 'idle'; notifyListeners(); go('UI-012', 'saved'); }
};
const review = purpose => {
  state.reviewPhase = state.phase;
  state.purpose = purpose;
  const mins = Math.max(1, Math.round(state.elapsedSecs / 60));
  state.duration = mins >= 60 ? `${Math.floor(mins / 60)}h ${mins % 60 ? (mins % 60) + 'm' : ''}`.trim() : `${mins}m`;
  go('UI-012', purpose === 'save' ? 'normal' : purpose);
};
const cancelReview = () => { state.phase = state.reviewPhase; notifyListeners(); back('UI-011', 'normal', 'timer-review'); };
const elapsed = f => f === 'long-hours' ? '124:23:42' : f === 'day-hours' ? '27:05:12' : formatHMS(state.elapsedSecs);
const ctxObj = f => f === 'long' ? contexts.long : (contexts[state.context] || contexts.issue);

window.prototypeTimerReading = () => ({
  phase: state.phase,
  elapsed: formatHMS(state.elapsedSecs),
  key: ctxObj().key,
  label: ctxObj().label,
  context: ctxObj().full,
  toggle: togglePause,
  stop: () => review('save'),
  popout: () => go('UI-013', state.phase === 'paused' ? 'paused' : 'running'),
  subscribe: fn => { listeners.add(fn); }
});

function buildTimerChip(f, compact = false) {
  const paused = state.phase === 'paused';
  const c = ctxObj(f);
  const chip = el('div', '', 'timer-chip' + (compact ? ' timer-chip-inline' : ''));
  chip.dataset.paused = String(paused);
  chip.setAttribute('aria-label', 'Active timer');

  const pauseBtn = b('', () => { togglePause(); go(location.hash.slice(1).split('/')[0] || 'UI-011', state.phase); }, false, paused ? 'play' : 'pause');
  pauseBtn.className = 'tc-pause';
  pauseBtn.setAttribute('aria-label', paused ? 'Resume timer' : 'Pause timer');
  pauseBtn.title = paused ? 'Resume timer' : 'Pause timer';

  const details = el('div', '', 'tc-details');
  details.append(el('span', c.key, 'tc-key'), el('span', c.label, 'tc-sum'));

  const read = el('span', elapsed(f), 'tc-elapsed');
  read.setAttribute('role', 'timer');
  if (!['long-hours', 'day-hours'].includes(f)) read.dataset.liveTimer = 'true';

  const act = el('div', '', 'tc-actions');
  const popBtn = b('Pop out', () => go('UI-013', state.phase === 'paused' ? 'paused' : 'running'), false, 'pip');
  popBtn.className = 'tc-popout';
  const stopBtn = b('Stop', () => review('save'), false, 'square');
  stopBtn.id = 'timer-review';
  stopBtn.className = 'btn-danger tc-stop';
  act.append(popBtn, stopBtn);

  chip.append(pauseBtn, details, read, act);
  return chip;
}

function timer(root, fixture = 'normal') {
  if (['idle', 'running', 'paused'].includes(fixture)) { state.phase = fixture; notifyListeners(); }
  if (fixture === 'issue') state.context = 'issue';
  if (fixture === 'long') state.context = 'long';
  if (state.phase === 'idle' && state.context === 'long') state.context = 'issue';

  const p = panel(root, 'Timer', 'One local session synced with the command bar and floating timer. Saving here creates a local draft — nothing is published to Jira.');
  if (fixture === 'error') note(p, 'The timer command failed. The previous session remains available.', true);

  if (state.phase === 'idle') {
    note(p, 'No active timer. Start tracking against a local project or an account-qualified Jira issue.');
    select(p, 'timer-start-context', 'Start context', Object.entries(contexts).filter(([id]) => id !== 'long').map(([id, v]) => [id, v.key + ' · ' + v.full]), state.context, v => { state.context = v; });
    p.append(actions(b('Start timer', () => { begin(); go('UI-011', 'running'); }, true, 'play')));
  } else {
    p.append(buildTimerChip(fixture, true));
    const discBtn = b('Discard session', () => review('discard'), false, 'trash');
    discBtn.className = 'btn-danger';
    p.append(actions(
      b('Switch to EX-58', () => { state.nextContext = 'next'; review('switch'); }, false, 'play'),
      discBtn,
      ...(state.sleepResolved ? [] : [link('Review sleep interval', 'UI-014', 'normal', 'clock')])
    ));
  }
}

S['UI-011'] = { layoutReviewed: true, scenarios: [['normal', 'Shared session'], ['idle', 'No active session'], ['running', 'Running'], ['paused', 'Paused'], ['issue', 'Account-qualified context'], ['long', 'Long context'], ['error', 'Command failure']], render: timer };

S['UI-012'] = {
  layoutReviewed: true,
  scenarios: [['normal', 'Review local save'], ['quit', 'Review before Quit'], ['switch', 'Review before switch'], ['discard', 'Confirm discard'], ['validation', 'Duration required'], ['saving', 'Saving locally'], ['error', 'Local save failed'], ['saved', 'Saved; session resolved'], ['switched', 'Saved; next session running'], ['discarded', 'Discarded explicitly']],
  render(root, f) {
    if (['normal', 'switch', 'discard', 'quit'].includes(f)) state.purpose = f === 'normal' ? 'save' : f;
    if (['validation', 'saving', 'error'].includes(f) && state.purpose === 'discard') state.purpose = 'save';
    const d = dialog(root, state.purpose === 'switch' ? 'Review before switching' : state.purpose === 'discard' ? 'Discard timer session?' : 'Review timer', () => { if (['saved', 'switched', 'discarded'].includes(f)) go('UI-011'); else cancelReview(); });
    d.append(el('p', ctxObj().full + (state.fresh ? ' | 30 Dec 2026, 10:15' : ' | 30 Dec 2026, 09:30') + ' Asia/Colombo (UTC+05:30)', 'help'));
    if (f === 'discarded') { note(d, 'Session discarded in this sample. No worklog was saved or published.'); d.append(link('Return to timer', 'UI-011', 'idle', 'clock')); return; }
    if (['saved', 'switched'].includes(f)) { note(d, f === 'switched' ? 'Saved locally; previous session resolved. ' + ctxObj().full + ' is now running. Nothing was published.' : 'Saved locally; session resolved. Nothing was published.'); d.append(link('Return to timer', 'UI-011', 'normal', 'clock')); return; }
    if (state.purpose === 'discard') {
      note(d, 'Discard this unsaved session? Its time and description will not become a local entry.');
      const disc = b('Discard session', () => { state.phase = 'idle'; notifyListeners(); go('UI-012', 'discarded'); }, false, 'trash');
      disc.className = 'btn-danger';
      d.append(actions(disc, b('Keep session', cancelReview)));
      return;
    }
    if (state.purpose === 'switch') note(d, 'Next: ' + contexts[state.nextContext].full + '. Save the current session locally before starting the next one; cancel keeps the current session.');
    const form = el('form', '', 'flow-form'); form.noValidate = true; form.addEventListener('submit', e => { e.preventDefault(); complete(); });
    const duration = field(form, 'timer-duration', 'Duration', f === 'validation' ? '' : state.duration, v => { state.duration = v; });
    const adj = el('div', '', 'chip-group duration-presets'); adj.setAttribute('aria-label', 'Quick duration adjustments');
    const parseMins = s => { const h = /(\d+)\s*h/i.exec(s), m = /(\d+)\s*m/i.exec(s); return (h ? Number(h[1]) * 60 : 0) + (m ? Number(m[1]) : (!h && /^\d+$/.test(s.trim()) ? Number(s.trim()) : 0)); };
    const fmtMins = mins => { const m = Math.max(1, mins); return m >= 60 ? `${Math.floor(m / 60)}h${m % 60 ? ' ' + (m % 60) + 'm' : ''}` : `${m}m`; };
    for (const [lbl, delta] of [['-5m', -5], ['+5m', 5], ['+15m', 15]]) {
      const c = b(lbl, () => { const next = fmtMins((parseMins(duration.value) || 45) + delta); state.duration = next; duration.value = next; duration.focus(); });
      c.className = 'chip'; adj.append(c);
    }
    form.append(adj);
    field(form, 'timer-description', 'Description', state.description, v => { state.description = v; }, 'textarea');
    if (f === 'validation') { duration.setAttribute('aria-invalid', 'true'); note(form, 'Enter a positive duration before saving, for example 45m.', true); }
    if (f === 'error') note(form, 'Local save failed. The session and your edits remain. No next session or Quit occurred.', true);
    const save = el('button', '', 'primary'); save.type = 'submit'; save.disabled = f === 'saving';
    save.append(icon('check'), document.createTextNode(f === 'saving' ? 'Saving locally...' : state.purpose === 'switch' ? 'Save locally and switch' : state.purpose === 'quit' ? 'Save locally and quit' : 'Save locally'));
    form.append(actions(save, b('Cancel', cancelReview)), el('p', 'Saves as a local draft — never publishes to Jira.', 'help')); d.append(form);
    if (f === 'saving') d.append(actions(link('Show save failure', 'UI-012', 'error'), b('Show saved outcome', complete)));
  }
};

S['UI-013'] = {
  layoutReviewed: true,
  scenarios: [['normal', 'Shared floating session'], ['running', 'Running'], ['paused', 'Paused'], ['minimum', '280 x 88 minimum'], ['long', 'Long context'], ['day-hours', '27-hour duration'], ['long-hours', '124-hour duration'], ['no-session', 'No active timer'], ['error', 'Command failure'], ['hidden', 'Floating closed; session retained']],
  render(root, f) {
    if (['running', 'paused'].includes(f)) { state.phase = f; notifyListeners(); }
    if (['minimum', 'long', 'day-hours', 'long-hours'].includes(f)) state.phase = 'running';
    const p = panel(root, 'Floating timer preview', 'Compact jira-time-tracker floating composition (logical client frame only). Browser and Windows decoration are excluded.');
    if (f === 'hidden') { note(p, 'Floating preview closed. The same session remains active in the main window.'); p.append(link('Show main timer', 'UI-011', 'normal', 'clock')); return; }

    const idle = f === 'no-session' || state.phase === 'idle';
    const paused = state.phase === 'paused';
    const c = ctxObj(f);

    // Exact jira-time-tracker .floating-timer geometry: circular Play/Pause + stacked key & mono elapsed
    const frame = el('section', '', 'floating-frame' + (f === 'minimum' ? ' minimum' : ''));
    frame.dataset.paused = String(paused);
    frame.setAttribute('aria-label', 'Floating timer client preview');

    const toggle = b('', () => {
      if (idle) { go('UI-011', 'idle'); return; }
      togglePause();
      go('UI-013', state.phase);
    }, false, idle ? 'play' : paused ? 'play' : 'pause');
    toggle.className = 'tc-pause';
    toggle.setAttribute('aria-label', idle ? 'Open app' : paused ? 'Resume timer' : 'Pause timer');
    toggle.title = idle ? 'Open app' : paused ? 'Resume timer' : 'Pause timer';

    const readout = el('div', '', 'tc-readout');
    const keyEl = el('span', idle ? 'No active timer' : c.key + ' · ' + c.label, 'tc-key');
    keyEl.title = keyEl.textContent;
    const elapsedEl = el('strong', idle ? '00:00:00' : elapsed(f), 'tc-elapsed');
    if (!idle && !['long-hours', 'day-hours'].includes(f)) elapsedEl.dataset.liveTimer = 'true';
    readout.append(keyEl, elapsedEl);

    const retMini = b('', () => go('UI-011', state.phase), false, 'minimize');
    retMini.className = 'btn-icon btn-ghost';
    retMini.setAttribute('aria-label', 'Return to main window');
    retMini.title = 'Return to main window';

    const stopMini = b('', () => review('save'), false, 'square');
    stopMini.className = 'btn-icon btn-danger';
    stopMini.disabled = idle;
    stopMini.setAttribute('aria-label', 'Stop and review timer');
    stopMini.title = 'Stop and review';

    frame.append(toggle, readout, retMini, stopMini);
    p.append(frame, el('p', f === 'minimum' ? '280 × 88 logical client pixels' : '320 × 96 logical client pixels', 'help'));
    if (f === 'error') note(p, 'Pause could not be applied. The previous timer state is retained; open the main app to review.', true);
    p.append(
      el('p', 'Long context is truncated cleanly here and remains available in full inside the main window.', 'help'),
      actions(link('Return to main timer', 'UI-011', 'normal', 'minimize'), b('Close floating preview', () => { state.floating = false; go('UI-013', 'hidden'); }, false, 'x'))
    );
  }
};

S['UI-014'] = {
  layoutReviewed: true,
  scenarios: [['normal', 'Pending gap or resolved session'], ['pending', 'Detected unresolved interval'], ['included', 'Included once'], ['excluded', 'Excluded once'], ['repeated', 'Repeated wake after resolution'], ['error', 'Decision failed']],
  render(root, f) {
    if (['pending', 'error'].includes(f)) state.sleepResolved = false;
    if (['included', 'excluded'].includes(f)) { state.sleepResolved = true; state.sleepChoice = f; state.fresh = false; state.elapsedSecs = f === 'included' ? 3900 : 2700; state.duration = f === 'included' ? '65m' : '45m'; }
    const p = panel(root, 'Sleep interval preview', 'Windows wake simulation; screen lock alone is not a detected sleep interval.');
    if (state.sleepResolved || f === 'repeated') { note(p, 'No unresolved sleep interval. ' + (state.sleepChoice === 'included' ? 'The prepared interval was included once.' : 'The prepared interval was excluded once.') + ' A repeated wake does not prompt or count it again.'); p.append(link('Return to timer', 'UI-011', 'normal', 'clock')); return; }
    const d = dialog(root, 'Review detected sleep interval', () => go('UI-011'));
    d.append(el('p', 'Prepared interval: 30 Dec 2026, 10:00–10:20 Asia/Colombo (UTC+05:30), 20 min. Choose whether this belongs in your local timer.'));
    if (f === 'error') note(d, 'The decision could not be saved. The gap remains unresolved.', true);
    const incBtn = link('Include 20 min', 'UI-014', 'included', 'check'); incBtn.className = 'primary';
    const excBtn = link('Exclude 20 min', 'UI-014', 'excluded', 'x');
    const latBtn = link('Decide later', 'UI-011'); latBtn.className = 'btn-ghost';
    d.append(actions(incBtn, excBtn, latBtn));
  }
};

S['UI-015'] = {
  layoutReviewed: true,
  scenarios: [['normal', 'Tray menu preview'], ['hidden', 'Main close hides to tray'], ['second-launch', 'Second launch uses existing instance'], ['error', 'Tray operation failed']],
  render(root, f) {
    const p = panel(root, 'Windows lifecycle preview', 'Simulation only: no tray icon, window hiding or instance ownership is created.');
    if (f === 'hidden') note(p, 'Main window hidden to tray in this storyboard. Timer, dirty note and drafted inputs remain available; no discard prompt is needed.');
    if (f === 'second-launch') note(p, 'Second launch focuses the existing application in this storyboard. No second timer or storage owner is created.');
    if (f === 'error') note(p, 'Tray operation failed in this sample. The main window remains available.', true);
    const proxy = el('section', '', 'os-proxy tray-proxy-wrap');
    const menuCard = el('div', '', 'tray-menu-card');
    menuCard.setAttribute('role', 'menu'); menuCard.setAttribute('aria-label', 'Windows system tray menu preview');
    const showItem = link('Show Worklog Studio', 'UI-005', 'normal', 'external'); showItem.setAttribute('role', 'menuitem');
    const toggle = b(state.phase === 'idle' ? 'No active timer' : state.phase === 'paused' ? 'Resume timer' : 'Pause timer', () => { togglePause(); go('UI-011', state.phase); }, false, state.phase === 'paused' ? 'play' : 'pause');
    toggle.disabled = state.phase === 'idle'; toggle.setAttribute('role', 'menuitem');
    const quitItem = link('Quit Worklog Studio…', 'UI-016', 'normal', 'x'); quitItem.setAttribute('role', 'menuitem');
    menuCard.append(showItem, toggle, el('hr', '', 'menu-sep'), quitItem);
    proxy.append(el('h3', 'System tray menu (Windows proxy)'), menuCard);
    p.append(proxy, actions(link('Preview main close', 'UI-015', 'hidden'), link('Preview second launch', 'UI-015', 'second-launch')));
  }
};

S['UI-016'] = {
  layoutReviewed: true,
  scenarios: [['normal', 'Quit current session'], ['dirty-note', 'Unsaved note before Quit'], ['note-error', 'Note save failed'], ['note-saved', 'Note saved; timer choices'], ['save-error', 'Timer save failed'], ['quit-saved', 'Local save and Quit outcome'], ['quit-paused', 'Paused and Quit outcome'], ['quit-idle', 'Quit without timer outcome'], ['cancelled', 'Quit cancelled'], ['no-session', 'Quit without active timer']],
  render(root, f) {
    if (f === 'cancelled') { const p = panel(root, 'Quit cancelled', 'The application remains open with the existing timer and unsaved content retained.'); p.append(link('Return to timer', 'UI-011', 'normal', 'clock')); return; }
    if (['quit-saved', 'quit-paused', 'quit-idle'].includes(f)) { state.phase = f === 'quit-paused' ? 'paused' : 'idle'; notifyListeners(); const p = panel(root, 'Quit outcome preview', f === 'quit-idle' ? 'Quit without a timer. No entry was created or published.' : f === 'quit-paused' ? 'Timer paused and retained for next launch. No local worklog was created or published.' : 'Local timer entry saved and session resolved. Nothing was published.'); note(p, 'OS proxy only. This HTML page remains open; no application process was closed.'); p.append(link('Preview next launch', 'UI-011', 'normal')); return; }
    if (f === 'no-session') state.phase = 'idle';
    if (['dirty-note', 'note-error'].includes(f)) state.noteDirty = true;
    const dirty = state.noteDirty;
    if (state.phase === 'idle' && !dirty) { const p = panel(root, 'Quit without a timer', 'No active timer or unsaved note remains.'); p.append(actions(link('Review unsaved note', 'UI-016', 'dirty-note'), link('Quit application (preview)', 'UI-016', 'quit-idle'), link('Cancel Quit', 'UI-016', 'cancelled'))); return; }
    const d = dialog(root, dirty ? 'Unsaved note before Quit' : 'Quit Worklog Studio?', () => go('UI-016', 'cancelled'));
    if (dirty) { d.append(el('p', state.noteContext || 'Local note sample', 'help')); field(d, 'quit-note', 'Unsaved local note', state.noteText, v => { state.noteText = v; window.prototypeNotesEdit?.(v); }, 'textarea'); if (f === 'note-error') note(d, 'Note save failed. Your text, timer and open application are retained.', true); const discNote = b('Discard note and continue', () => { state.notesResolved = true; state.noteDirty = false; state.noteDecision = 'discarded'; window.prototypeNotesDecision?.('discard'); go('UI-016', 'note-saved'); }, false, 'trash'); discNote.className = 'btn-danger'; d.append(actions(b('Save note and continue', () => { state.notesResolved = true; state.noteDirty = false; state.noteDecision = 'saved'; window.prototypeNotesDecision?.('save', state.noteText); go('UI-016', 'note-saved'); }, true, 'check'), discNote, link('Cancel Quit', 'UI-016', 'cancelled'))); return; }
    if (f === 'note-saved') note(d, 'Note ' + (state.noteDecision || 'saved') + ' in this sample. Now choose what happens to the active timer.');
    if (f === 'save-error') note(d, 'Local timer save failed. The session, review edits and application remain available.', true);
    d.append(el('p', ctxObj().full + ' | Active timer ' + (state.phase === 'paused' ? 'paused' : 'running') + '. Choose one action.'));
    d.append(actions(b('Save locally and quit', () => { state.reviewPhase = state.phase; state.purpose = 'quit'; go('UI-012', 'quit'); }, true, 'check'), b('Pause and quit', () => { state.phase = 'paused'; notifyListeners(); go('UI-016', 'quit-paused'); }, false, 'pause'), link('Cancel', 'UI-016', 'cancelled')));
  }
};

window.prototypeTimerNotePreview = ({ dirty, text, context }) => { state.noteDirty = dirty; state.noteText = text; state.noteContext = context; };
window.prototypeLaunchIssueTimer = (account, key) => {
  const prepared = { work: { 'EX-42': 'issue', 'EX-58': 'next', 'EX-99': 'work99' }, personal: { 'EX-42': 'personal42', 'EX-99': 'personal99', 'PN-7': 'personal7' } };
  state.nextContext = prepared[account]?.[key] || 'issue';
  if (state.phase === 'idle') { begin(); state.context = state.nextContext; notifyListeners(); go('UI-011'); }
  else review('switch');
};
window.prototypeLaunchLocalTimer = (projectName, taskName) => {
  const label = taskName ? projectName + ' / ' + taskName : projectName;
  contexts.localCustom = { key: 'LOCAL', label, full: label };
  state.nextContext = 'localCustom';
  if (state.phase === 'idle') { begin(); state.context = 'localCustom'; notifyListeners(); go('UI-011'); }
  else review('switch');
};
for (const id of ['UI-011', 'UI-012', 'UI-013', 'UI-014', 'UI-015', 'UI-016']) S[id].status = () => 'Local timer | nothing published';
})();

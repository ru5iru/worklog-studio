/* JWD-148: Templates (on-demand + New toggle & cards), bounded Recents and owner-approved Ctrl+K Command Palette (with Esc badge, sections & ArrowUp/Down). */
(() => {
'use strict';
const { el, go, button: b, link, actions, note, field, panel, dialog, back } = window.prototypeUI;
const F = window.prototypeToolsFixtures;
const S = window.prototypeScreens;

const initial = () => ({
  templates: F.templates.map(t => ({ ...t })),
  showNewForm: false,
  newName: '',
  newDuration: '30m',
  newDesc: '',
  query: '',
  selIdx: 0
});
let state = initial();
(window.prototypeResetters ||= []).push(() => { state = initial(); });

/* Owner decision (2026-12-30): Ctrl+K is the single command palette shortcut.
   Excluded whenever a modal dialog is open or focus is inside an editable field. */
document.addEventListener('keydown', e => {
  if (e.ctrlKey && !e.altKey && !e.metaKey && e.key.toLowerCase() === 'k') {
    const tag = document.activeElement?.tagName;
    if (document.body.dataset.desktopGate === 'true' || window.prototypeDesktopMenuOpen?.() || document.querySelector('dialog[open]') || ['INPUT', 'TEXTAREA', 'SELECT'].includes(tag)) return;
    e.preventDefault();
    go('UI-029', 'normal');
  }
});

S['UI-027'] = {
  layoutReviewed: true,
  status: () => 'Templates | Apply prefills Quick Entry only (zero Jira writes)',
  scenarios: [
    ['normal', 'Saved templates & compact Apply'],
    ['empty', 'No saved templates'],
    ['create-invalid', 'Validation error on create'],
    ['save-error', 'Template save failed'],
    ['delete-error', 'Template delete failed']
  ],
  render(root, f) {
    const p = panel(root, 'Worklog templates', 'Applying a template only prefills Quick Entry (UI-006) without publishing or overwriting dirty notes.');
    const showForm = state.showNewForm || f === 'create-invalid' || f === 'save-error';
    p.append(actions(
      b(showForm ? 'Hide new template form' : 'New template', () => { state.showNewForm = !showForm; go('UI-027', 'normal'); }, !showForm, showForm ? 'x' : 'plus')
    ));
    if (f === 'empty') note(p, 'No saved templates yet. Use "+ New template" to save a reusable entry.');
    if (f === 'create-invalid') note(p, 'Enter a template name and positive duration (for example 30m).', true);
    if (f === 'save-error') note(p, 'Could not save template locally in this sample. Your inputs remain below.', true);
    if (f === 'delete-error') note(p, 'Could not remove template in this sample. Existing templates remain unchanged.', true);

    if (showForm) {
      const form = el('form', '', 'flow-form tpl-form-box');
      form.noValidate = true;
      form.addEventListener('submit', e => {
        e.preventDefault();
        if (!state.newName.trim() || !state.newDuration.trim()) { go('UI-027', 'create-invalid'); return; }
        state.templates.push({ id: 'TPL-' + (state.templates.length + 1), name: state.newName.trim(), duration: state.newDuration.trim(), context: 'Local workspace', description: state.newDesc.trim() || 'Reusable entry' });
        state.newName = '';
        state.newDesc = '';
        state.showNewForm = false;
        go('UI-027', 'normal');
      });
      const nameInput = field(form, 'tpl-name', 'Template name', state.newName, v => { state.newName = v; });
      if (f === 'create-invalid') nameInput.setAttribute('aria-invalid', 'true');
      const pair = el('div', '', 'field-pair');
      field(pair, 'tpl-duration', 'Default duration', state.newDuration, v => { state.newDuration = v; });
      field(pair, 'tpl-desc', 'Default description', state.newDesc, v => { state.newDesc = v; });
      form.append(pair);
      const submit = el('button', 'Save template locally', 'primary');
      submit.type = 'submit';
      form.append(actions(submit, b('Cancel', () => { state.showNewForm = false; go('UI-027', 'normal'); })));
      p.append(form);
    }

    if (f !== 'empty') {
      const list = el('div', '', 'tpl-card-list');
      for (const tpl of state.templates) {
        const card = el('article', '', 'wl-entry');
        const r1 = el('div', '', 'wl-row1');
        r1.append(el('div', tpl.name, 'wl-title'), el('span', tpl.context, 'key-badge'), el('span', tpl.duration, 'wl-dur'));
        const r2 = el('div', '', 'wl-row2');
        r2.append(el('span', tpl.description, 'wl-desc'));
        const applyBtn = b('Apply', () => {
          window.prototypeIssueEntry = { context: tpl.context, description: tpl.description };
          go('UI-006', 'from-issue');
        }, true, 'check');
        const delBtn = b('Remove', () => {
          state.templates = state.templates.filter(x => x.id !== tpl.id);
          go('UI-027', state.templates.length ? 'normal' : 'empty');
        }, false, 'trash');
        delBtn.className = 'btn-danger';
        delBtn.setAttribute('aria-label', 'Remove template ' + tpl.name);
        r2.append(actions(applyBtn, delBtn));
        card.append(r1, r2);
        list.append(card);
      }
      p.append(list);
    }
  }
};

S['UI-028'] = {
  layoutReviewed: true,
  status: () => 'Recent items | bounded (max 12), account-qualified',
  scenarios: [
    ['normal', 'Account-qualified recent items'],
    ['empty', 'No recent items'],
    ['disconnected', 'Recent item belongs to disconnected account'],
    ['missing', 'Recent issue no longer accessible']
  ],
  render(root, f) {
    const p = panel(root, 'Recent local & external items', 'Bounded to the 12 most recent deduplicated items. Account identity is retained so reopening never looks up an issue in the wrong Jira account.');
    if (f === 'empty') { note(p, 'No recent items recorded yet. Worklogs and inspected issues appear here automatically.'); return; }
    if (f === 'disconnected') note(p, 'Client Jira is disconnected. Reconnect Client Jira in Connections before reopening CL-14; no lookup is attempted against Work Jira.');
    if (f === 'missing') note(p, 'EX-404 is no longer accessible on Work Jira. You can remove it from recents or verify its key.', true);

    const list = el('div', '', 'today-entry-list');
    for (const item of F.recents) {
      const card = el('article', '', 'wl-entry');
      const r1 = el('div', '', 'wl-row1');
      r1.append(el('div', item.label, 'wl-title'), el('span', item.kind, 'local-tag'));
      const r2 = el('div', '', 'wl-row2');
      const act = item.status === 'available'
        ? link('Reopen', item.target, 'normal', 'external')
        : item.status === 'disconnected'
          ? link('Reconnect in Connections', 'UI-017', 'normal', 'settings')
          : link('Verify key in Find', 'UI-021', 'not-found', 'search');
      r2.append(el('span', item.status === 'available' ? 'Ready to reopen in original account' : item.status === 'disconnected' ? 'Account disconnected' : 'No longer accessible', 'wl-desc'), actions(act));
      card.append(r1, r2);
      list.append(card);
    }
    p.append(list, actions(link('Open Command Palette (Ctrl+K)', 'UI-029', 'normal', 'search')));
  }
};

S['UI-029'] = {
  layoutReviewed: true,
  status: () => 'Command palette | owner-approved shortcut: Ctrl+K (not /)',
  scenarios: [
    ['normal', 'Command palette (Ctrl+K)'],
    ['empty', 'No matching commands'],
    ['loading', 'Loading recent/action index'],
    ['error', 'Index unavailable'],
    ['excluded', 'Shortcut excluded inside editor/modal']
  ],
  render(root, f) {
    const d = dialog(root, 'Command palette (Ctrl+K)', () => back('UI-005', 'normal', 'command-trigger'));
    d.append(el('p', 'Approved single shortcut: Ctrl+K (slash "/" excluded). Use ArrowUp/ArrowDown and Enter, or Esc to close.', 'help'));
    if (f === 'excluded') {
      note(d, 'Shortcut exclusion demo: while typing inside an editor or open modal dialog, Ctrl+K does not steal focus or discard dirty content.');
      d.append(link('Close preview', 'UI-005'));
      return;
    }
    if (f === 'loading') { note(d, 'Loading local commands and recent items...'); return; }
    if (f === 'error') { note(d, 'Command index failed to load in this sample. Top navigation remains available.', true); return; }

    const searchRow = el('div', '', 'palette-search-row');
    const input = field(searchRow, 'palette-query', 'Type an issue key or search commands', f === 'empty' ? 'zzz-unknown' : state.query, v => { state.query = v; state.selIdx = 0; paint(); }, 'search');
    input.placeholder = 'Type an issue key (e.g. EX-99) or search actions…';
    searchRow.append(el('kbd', 'Esc', 'palette-esc'));
    d.append(searchRow);

    const listBox = el('div', '', 'palette-results');
    d.append(listBox);

    let currentRows = [];
    function paint() {
      listBox.replaceChildren();
      const q = input.value.trim();
      const ql = q.toLowerCase();
      currentRows = F.commands.filter(c => (c.label + ' ' + c.group).toLowerCase().includes(ql));
      if (/^[a-z]+-\d+$/i.test(q)) {
        currentRows = [{ id: 'DIRECT', group: 'Direct lookup', label: 'Find issue ' + q.toUpperCase() + ' in active account', target: 'UI-021' }, ...currentRows];
      }
      if (!currentRows.length) {
        listBox.append(el('p', 'No matching commands. Press Escape to close without changing your current screen.', 'help'));
        return;
      }
      let lastGroup = '';
      currentRows.forEach((c, idx) => {
        if (c.group !== lastGroup) {
          lastGroup = c.group;
          listBox.append(el('div', c.group, 'palette-group-label'));
        }
        const btn = b(c.label, () => go(c.target));
        btn.className = 'palette-item' + (idx === state.selIdx ? ' selected' : '');
        btn.setAttribute('aria-selected', String(idx === state.selIdx));
        listBox.append(btn);
      });
    }
    input.addEventListener('keydown', e => {
      if (!currentRows.length) return;
      if (e.key === 'ArrowDown') { e.preventDefault(); state.selIdx = Math.min(state.selIdx + 1, currentRows.length - 1); paint(); }
      else if (e.key === 'ArrowUp') { e.preventDefault(); state.selIdx = Math.max(state.selIdx - 1, 0); paint(); }
      else if (e.key === 'Enter') { e.preventDefault(); go(currentRows[state.selIdx].target); }
    });
    paint();
    d.append(actions(link('Cancel (Escape)', 'UI-005')));
  }
};
})();

/* JWD-148: Templates, bounded Recents and owner-approved Ctrl+K Command Palette (not /). */
(() => {
'use strict';
const { el, go, button: b, link, actions, note, field, panel, dialog, back } = window.prototypeUI;
const F = window.prototypeToolsFixtures;
const S = window.prototypeScreens;

const initial = () => ({
  templates: F.templates.map(t => ({ ...t })),
  newName: '',
  newDuration: '30m',
  newDesc: '',
  query: ''
});
let state = initial();
(window.prototypeResetters ||= []).push(() => { state = initial(); });

let paletteReturn={id:'UI-005',scenario:'normal',focus:'screen'};
function openPalette(){
  const [id,scenario='normal']=location.hash.slice(1).split('/');
  paletteReturn={id:window.prototypeScreens[id]?id:'UI-005',scenario,focus:document.activeElement?.id||'screen'};
  go('UI-029','normal');
}
function closePalette(){back(paletteReturn.id,paletteReturn.scenario,paletteReturn.focus);}
document.getElementById('command-trigger').addEventListener('click',e=>{e.preventDefault();openPalette();});
/* Owner decision (2026-12-30): Ctrl+K is the single command palette shortcut.
   Excluded whenever a modal dialog is open or focus is inside an editable field. */
document.addEventListener('keydown', e => {
  if (e.ctrlKey && !e.altKey && !e.metaKey && e.key.toLowerCase() === 'k') {
    const tag = document.activeElement?.tagName;
    if (window.prototypeDesktopMenuOpen?.() || document.body.dataset.desktopGate==='true' || document.querySelector('dialog[open]') || ['INPUT', 'TEXTAREA', 'SELECT'].includes(tag)) return;
    e.preventDefault();
    openPalette();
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
    if (f === 'empty') note(p, 'No saved templates yet. Create a reusable template below.');
    if (f === 'create-invalid') note(p, 'Enter a template name and positive duration (for example 30m).', true);
    if (f === 'save-error') note(p, 'Could not save template locally in this sample. Your inputs remain below.', true);
    if (f === 'delete-error') note(p, 'Could not remove template in this sample. Existing templates remain unchanged.', true);

    if (f !== 'empty') {
      const ul = el('ul', '', 'entry-list');
      for (const tpl of state.templates) {
        const li = el('li', '', 'entry-item');
        const row = el('div', '', 'row');
        row.append(el('strong', tpl.name + ' (' + tpl.duration + ')'), el('span', tpl.context, 'local-tag'));
        li.append(row, el('p', tpl.description, 'help'));
        const applyBtn = b('Apply to Quick Entry', () => {
          window.prototypeIssueEntry = { context: tpl.context, description: tpl.description };
          go('UI-006', 'from-issue');
        }, true);
        const delBtn = b('Remove "' + tpl.name + '"', () => {
          state.templates = state.templates.filter(x => x.id !== tpl.id);
          go('UI-027', state.templates.length ? 'normal' : 'empty');
        });
        li.append(actions(applyBtn, delBtn));
        ul.append(li);
      }
      p.append(ul);
    }

    const form = el('form', '', 'flow-form');
    form.noValidate = true;
    form.addEventListener('submit', e => {
      e.preventDefault();
      if (!state.newName.trim() || !state.newDuration.trim()) { go('UI-027', 'create-invalid'); return; }
      state.templates.push({ id: 'TPL-' + (state.templates.length + 1), name: state.newName.trim(), duration: state.newDuration.trim(), context: 'Local workspace', description: state.newDesc.trim() || 'Reusable entry' });
      state.newName = '';
      state.newDesc = '';
      go('UI-027', 'normal');
    });
    const nameInput = field(form, 'tpl-name', 'New template name', state.newName, v => { state.newName = v; });
    if (f === 'create-invalid') nameInput.setAttribute('aria-invalid', 'true');
    const pair = el('div', '', 'field-pair');
    field(pair, 'tpl-duration', 'Default duration', state.newDuration, v => { state.newDuration = v; });
    field(pair, 'tpl-desc', 'Default description', state.newDesc, v => { state.newDesc = v; });
    form.append(pair);
    const submit = el('button', 'Save template locally', 'primary');
    submit.type = 'submit';
    form.append(actions(submit, link('Open Today', 'UI-005')));
    p.append(form);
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

    const ul = el('ul', '', 'entry-list');
    for (const item of F.recents) {
      const li = el('li', '', 'entry-item');
      const row = el('div', '', 'row');
      row.append(el('strong', item.label), el('span', item.kind, 'local-tag'));
      li.append(row);
      const act = item.status === 'available'
        ? link('Reopen ' + item.id, item.target)
        : item.status === 'disconnected'
          ? link('Reconnect in Connections', 'UI-017')
          : link('Verify key in Find', 'UI-021', 'not-found');
      li.append(actions(act));
      ul.append(li);
    }
    p.append(ul, actions(link('Open Command Palette (Ctrl+K)', 'UI-029'), link('Back to Today', 'UI-005')));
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
    const d = dialog(root, 'Command palette (Ctrl+K)', closePalette);
    d.append(el('p', 'Approved single shortcut: Ctrl+K (resolved against slash "/" on 2026-12-30). Ctrl+K is ignored when focus is inside a text input, textarea, select or another modal dialog.', 'help'));
    if (f === 'excluded') {
      note(d, 'Shortcut exclusion demo: while typing inside an editor or open modal dialog, Ctrl+K does not steal focus or discard dirty content.');
      d.append(b('Close preview', closePalette));
      return;
    }
    if (f === 'loading') { note(d, 'Loading local commands and recent items...'); return; }
    if (f === 'error') { note(d, 'Command index failed to load in this sample. Top navigation remains available.', true); return; }

    const input = field(d, 'palette-query', 'Search actions, templates or recents', f === 'empty' ? 'zzz-unknown' : state.query, v => { state.query = v; paint(); }, 'search');
    const ul = el('ul', '', 'entry-list');
    d.append(ul);
    function paint() {
      ul.replaceChildren();
      const q = input.value.trim().toLowerCase();
      const found = F.commands.filter(c => (c.label + ' ' + c.group).toLowerCase().includes(q));
      if (!found.length) {
        ul.append(el('li', 'No matching commands. Press Escape to close without changing your current screen.'));
        return;
      }
      for (const c of found) {
        const li = el('li', '', 'entry-item');
        const btn = b(c.group + ' | ' + c.label, () => go(c.target));
        btn.className = 'issue-open';
        li.append(btn);
        ul.append(li);
      }
    }
    paint();
    d.append(actions(b('Cancel (Escape)', closePalette)));
  }
};
})();

/* Phase 1 approved Windows desktop shell: title bar, menu bar, command bar, Fluent sidebar, status bar & UI-055 keycap help. */
(() => {
'use strict';
const U = window.prototypeUI, { el, icon, button: b, go, dialog } = U;
const workspace = document.querySelector('.workspace'), canvas = document.getElementById('canvas'), bar = document.querySelector('.app-bar'), nav = document.querySelector('.workspace-nav');

// 1.1 Title bar (32px): 16x16 app icon + Worklog Studio (no subtitle) + Maximize/Restore icon toggle
const caption = el('header', '', 'desktop-caption');
const appImg = el('img', '', 'caption-icon');
appImg.src = 'assets/app-icon.svg'; appImg.alt = ''; appImg.width = 16; appImg.height = 16;
caption.append(appImg, el('span', 'Worklog Studio', 'caption-name'));

const windowButtons = el('div', '', 'caption-buttons');
function windowPreview(kind) { const d = dialog(canvas, kind + ' window preview', () => {}); d.append(el('p', 'This HTML prototype cannot control a native Windows window. The application retains its current work and active timer.')); d.append(b('Restore Worklog Studio', () => d.close(), true)); }
const makeCaptionSvg = dPath => {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  svg.setAttribute('viewBox', '0 0 16 16'); svg.setAttribute('aria-hidden', 'true');
  const p = document.createElementNS(svg.namespaceURI, 'path'); p.setAttribute('d', dPath);
  svg.append(p); return svg;
};
const minBtn = b('', () => windowPreview('Minimized'));
minBtn.setAttribute('aria-label', 'Minimize window preview'); minBtn.title = 'Minimize';
minBtn.append(makeCaptionSvg('M4 8h8'));

const maxBtn = b('', () => {
  const restored = document.body.classList.toggle('window-restored');
  maxBtn.replaceChildren(makeCaptionSvg(restored ? 'M5 2.5h7.5v7.5M3.5 5.5h7.5v7.5H3.5z' : 'M3.5 3.5h9v9h-9z'));
  maxBtn.setAttribute('aria-label', restored ? 'Maximize window preview' : 'Restore window preview');
  maxBtn.title = restored ? 'Maximize' : 'Restore';
});
maxBtn.setAttribute('aria-label', 'Maximize or restore window preview'); maxBtn.title = 'Restore';
maxBtn.append(makeCaptionSvg('M3.5 3.5h9v9h-9z'));

const closeBtn = b('', () => document.body.dataset.desktopGate === 'true' ? windowPreview('Hidden locked') : go('UI-015', 'hidden'));
closeBtn.setAttribute('aria-label', 'Close to tray preview'); closeBtn.title = 'Close to tray';
closeBtn.append(makeCaptionSvg('M4 4l8 8M12 4l-8 8'));

windowButtons.append(minBtn, maxBtn, closeBtn);
caption.append(windowButtons); workspace.prepend(caption);

// 1.2 Menu bar (28px): File / View / Tools / Help with dividers, Projects/Settings in View, Review screens in Help
const menus = el('div', '', 'desktop-menubar');
menus.setAttribute('role', 'menubar'); menus.setAttribute('aria-label', 'Application menu');
caption.after(menus);

// 1.4 Left Sidebar (164px): Workspace + Pending count badge + Personal tools (Templates, Recent work) + bottom Settings footer
const body = el('div', '', 'desktop-body'), side = el('aside', '', 'desktop-sidebar');
side.setAttribute('aria-label', 'Workspace navigation');
side.append(el('div', 'Workspace', 'nav-heading'), nav);
canvas.before(body); body.append(side, canvas);

nav.replaceChildren();
for (const [id, label, ico, badge] of [
  ['UI-005', 'Today', 'clock', ''],
  ['UI-008', 'Projects', 'folder', ''],
  ['UI-020', 'Issues', 'list', ''],
  ['UI-034', 'Pending', 'send', '5'],
  ['UI-040', 'Summary', 'chart', '']
]) {
  const a = el('a', '');
  a.href = '#' + id + '/normal'; a.dataset.route = id; a.id = 'nav-' + id;
  a.append(icon(ico, 14), el('span', label, 'nav-label'));
  if (badge) a.append(el('span', badge, 'nav-badge'));
  nav.append(a);
}

const sideTools = el('div', '', 'nav-secondary');
sideTools.append(
  el('div', 'Personal tools', 'nav-heading'),
  b('Templates', () => go('UI-027'), false, 'bookmark'),
  b('Recent work', () => go('UI-028'), false, 'clock')
);
side.append(sideTools);

const sideFooter = el('div', '', 'nav-footer');
const settingsLink = el('a', '');
settingsLink.href = '#UI-017/normal'; settingsLink.dataset.route = 'UI-017'; settingsLink.id = 'nav-UI-017';
settingsLink.append(icon('settings', 14), el('span', 'Settings', 'nav-label'));
sideFooter.append(settingsLink);
side.append(sideFooter);

// 1.3 Command bar (42px): Icon-only navigation toggle, crisp desktop title, smart + New entry, Search Ctrl+K, live TimerChip
const heading = bar.querySelector('strong'); heading.id = 'desktop-location'; heading.textContent = 'Today';
const collapse = b('', () => {
  document.body.classList.toggle('nav-collapsed');
  collapse.setAttribute('aria-expanded', String(!document.body.classList.contains('nav-collapsed')));
}, false, 'menu');
collapse.id = 'navigation-toggle'; collapse.className = 'btn-icon btn-ghost';
collapse.setAttribute('aria-label', 'Toggle navigation sidebar'); collapse.title = 'Toggle navigation';
collapse.setAttribute('aria-expanded', 'true');
bar.prepend(collapse);

const newEntry = b('New entry', () => {
  const id = location.hash.slice(1).split('/')[0] || 'UI-005';
  const inlineDur = document.getElementById('entry-duration');
  if ((id === 'UI-005' || id === 'UI-001') && inlineDur && window.innerWidth > 760) {
    inlineDur.focus();
    inlineDur.select?.();
    return;
  }
  go('UI-006');
}, true, 'plus');
newEntry.id = 'new-entry-command'; newEntry.title = 'New local entry (Ctrl+N)';
const toolsWrap = document.querySelector('.workspace-tools');
bar.insertBefore(newEntry, toolsWrap);

const cmdTrigger = document.getElementById('command-trigger');
if (cmdTrigger) {
  cmdTrigger.replaceChildren(icon('search', 13), el('span', 'Search / quick log'), el('kbd', 'Ctrl+K'));
}
for (const a of toolsWrap.querySelectorAll('a')) if (['Templates', 'Recent', 'Timer'].includes(a.textContent.trim())) a.remove();

// Live compact TimerChip in command bar
const barTimer = el('div', '', 'bar-timer-chip');
barTimer.id = 'desktop-timer-chip';
toolsWrap.append(barTimer);

function renderBarTimer() {
  barTimer.replaceChildren();
  const r = window.prototypeTimerReading?.();
  if (!r || r.phase === 'idle') {
    const startBtn = b('Start timer', () => go('UI-011', 'idle'), false, 'play');
    startBtn.className = 'btn-ghost';
    barTimer.append(startBtn);
    return;
  }
  const paused = r.phase === 'paused';
  barTimer.dataset.paused = String(paused);

  const toggleBtn = b('', () => { r.toggle(); renderBarTimer(); }, false, paused ? 'play' : 'pause');
  toggleBtn.className = 'tc-pause tc-pause-sm';
  toggleBtn.setAttribute('aria-label', paused ? 'Resume timer' : 'Pause timer');
  toggleBtn.title = paused ? 'Resume timer' : 'Pause timer';

  const info = b('', () => go('UI-011', r.phase));
  info.className = 'bar-timer-readout btn-ghost';
  info.title = r.context;
  const elapsedSpan = el('span', r.elapsed, 'tc-elapsed');
  elapsedSpan.dataset.liveTimer = 'true';
  info.append(el('span', r.key, 'key-badge'), elapsedSpan);

  const popBtn = b('', () => r.popout(), false, 'pip');
  popBtn.className = 'btn-icon btn-ghost';
  popBtn.setAttribute('aria-label', 'Open floating timer');
  popBtn.title = 'Pop out floating timer';

  const stopBtn = b('', () => r.stop(), false, 'square');
  stopBtn.className = 'btn-icon btn-danger';
  stopBtn.setAttribute('aria-label', 'Stop and review timer');
  stopBtn.title = 'Stop and review';

  barTimer.append(toggleBtn, info, popBtn, stopBtn);
}
window.prototypeTimerReading?.().subscribe(renderBarTimer);

// 1.5 Status bar (26px): status indicator dot + active theme label + divider before Review screens
const statusLeft = document.querySelector('.status-bar > span:first-child');
const statusDot = el('span', '', 'status-dot');
const statusText = el('span', statusLeft?.textContent || 'Local workspace');
if (statusLeft) { statusLeft.replaceChildren(statusDot, statusText); statusLeft.className = 'status-left'; }

const themeBtn = document.getElementById('workspace-theme');
const syncThemeLabel = () => {
  if (!themeBtn) return;
  const isLight = document.documentElement.dataset.theme === 'light';
  themeBtn.replaceChildren(icon('sun', 12), document.createTextNode(isLight ? 'Light' : 'Dark'));
};
syncThemeLabel();
document.getElementById('theme')?.addEventListener('change', syncThemeLabel);
themeBtn?.addEventListener('click', () => setTimeout(syncThemeLabel, 0));

const reviewBtn = document.getElementById('review-toggle');
if (reviewBtn) {
  const sep = el('span', '', 'status-sep'); sep.setAttribute('aria-hidden', 'true');
  reviewBtn.before(sep);
  reviewBtn.prepend(icon('eye', 12));
}

// Menus with dividers
let activeMenu = null;
window.prototypeDesktopMenuOpen = () => Boolean(activeMenu);
function closeMenu(restore = true) { if (!activeMenu) return; const { popup, trigger } = activeMenu; activeMenu = null; popup.remove(); trigger.setAttribute('aria-expanded', 'false'); if (restore) trigger.focus(); }
function showMenu(trigger, entries) {
  closeMenu(false);
  const popup = el('div', '', 'desktop-menu'); popup.setAttribute('role', 'menu');
  const rect = trigger.getBoundingClientRect();
  popup.style.left = Math.min(rect.left, innerWidth - 260) + 'px';
  popup.style.top = rect.bottom + 'px';
  const dialogs = [...document.querySelectorAll('dialog[open]')];
  (dialogs.at(-1) || document.body).append(popup);
  trigger.setAttribute('aria-expanded', 'true');
  activeMenu = { popup, trigger };
  for (const entry of entries) {
    if (entry === 'sep') { popup.append(el('hr', '', 'menu-sep')); continue; }
    const [label, fn, shortcut] = entry;
    const item = b(label, () => { closeMenu(false); fn(); });
    item.setAttribute('role', 'menuitem');
    if (shortcut) item.append(el('kbd', shortcut));
    popup.append(item);
  }
  const items = [...popup.querySelectorAll('button')]; items[0]?.focus();
  popup.addEventListener('keydown', e => {
    let i = items.indexOf(document.activeElement);
    if (['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(e.key)) { e.preventDefault(); i = e.key === 'Home' ? 0 : e.key === 'End' ? items.length - 1 : (i + (e.key === 'ArrowDown' ? 1 : -1) + items.length) % items.length; items[i].focus(); }
    if (e.key === 'Escape') { e.preventDefault(); closeMenu(); }
    if (e.key === 'Tab') closeMenu(false);
    if (['ArrowLeft', 'ArrowRight'].includes(e.key) && menus.contains(trigger)) { e.preventDefault(); const triggers = [...menus.children], index = triggers.indexOf(trigger), next = triggers[(index + (e.key === 'ArrowRight' ? 1 : -1) + triggers.length) % triggers.length]; closeMenu(false); next.click(); }
    e.stopPropagation();
  });
}

const menuData = {
  File: [
    ['New local entry', () => go('UI-006'), 'Ctrl+N'],
    ['Projects', () => go('UI-008'), 'Ctrl+5'],
    'sep',
    ['Export backup', () => go('UI-049')],
    ['Restore backup', () => go('UI-050')],
    'sep',
    ['Lock workspace', () => go('UI-004')],
    ['Quit...', () => go('UI-016')]
  ],
  View: [
    ['Today', () => go('UI-005'), 'Ctrl+1'],
    ['Issues', () => go('UI-020'), 'Ctrl+2'],
    ['Pending changes', () => go('UI-034'), 'Ctrl+3'],
    ['Summary', () => go('UI-040'), 'Ctrl+4'],
    ['Projects', () => go('UI-008'), 'Ctrl+5'],
    ['Settings', () => go('UI-017'), 'Ctrl+,'],
    'sep',
    ['Toggle navigation', () => collapse.click()],
    ['Toggle theme', () => document.getElementById('workspace-theme').click()]
  ],
  Tools: [
    ['Command palette', () => document.getElementById('command-trigger').click(), 'Ctrl+K'],
    'sep',
    ['Timer', () => go('UI-011')],
    ['Floating timer preview', () => go('UI-013')],
    'sep',
    ['Templates', () => go('UI-027')],
    ['Recent work', () => go('UI-028')],
    'sep',
    ['Connections', () => go('UI-017')],
    ['Preferences', () => go('UI-047')]
  ],
  Help: [
    ['Keyboard shortcuts', () => go('UI-055'), 'F1'],
    ['About and licenses', () => go('UI-052')],
    ['Window and tray behavior', () => go('UI-015')],
    'sep',
    ['Review screens (prototype)', () => document.getElementById('review-toggle').click()]
  ]
};
for (const [name, items] of Object.entries(menuData)) {
  const trigger = b(name, () => activeMenu?.trigger === trigger ? closeMenu() : showMenu(trigger, items));
  trigger.setAttribute('role', 'menuitem'); trigger.setAttribute('aria-haspopup', 'menu'); trigger.setAttribute('aria-expanded', 'false');
  menus.append(trigger);
}
menus.addEventListener('keydown', e => { if (!['ArrowLeft', 'ArrowRight', 'ArrowDown'].includes(e.key)) return; e.preventDefault(); const items = [...menus.children], i = items.indexOf(document.activeElement); if (e.key === 'ArrowDown') items[Math.max(0, i)].click(); else items[(i + (e.key === 'ArrowRight' ? 1 : -1) + items.length) % items.length].focus(); });
document.addEventListener('pointerdown', e => { if (activeMenu && !activeMenu.popup.contains(e.target) && !menus.contains(e.target)) closeMenu(false); });

// Context menu + keyboard row navigation
canvas.addEventListener('contextmenu', e => { const row = e.target.closest('.entry-item,.issue-list>li,.wl-entry'); if (!row) return; const commands = [...row.querySelectorAll('button')]; if (!commands.length) return; e.preventDefault(); const trigger = commands[0]; showMenu(trigger, commands.map(c => [c.textContent.trim() || c.getAttribute('aria-label') || 'Action', () => c.click()])); });
canvas.addEventListener('keydown', e => { if (e.key === 'F10' && e.shiftKey) { const row = e.target.closest('.entry-item,.issue-list>li,.wl-entry'); if (row) { e.preventDefault(); row.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true })); } } if (['ArrowDown', 'ArrowUp'].includes(e.key) && e.target.matches('.issue-open')) { const rows = [...canvas.querySelectorAll('.issue-open')], i = rows.indexOf(e.target); e.preventDefault(); rows[Math.max(0, Math.min(rows.length - 1, i + (e.key === 'ArrowDown' ? 1 : -1)))].focus(); } });

// 1.6 Keyboard Help Dialog (UI-055, F1) with grouped sections & styled <kbd> keycaps
const shortcutGroups = [
  ['Navigation', [
    [['Ctrl', '1'], 'Today workspace'],
    [['Ctrl', '2'], 'Assigned Issues'],
    [['Ctrl', '3'], 'Pending changes'],
    [['Ctrl', '4'], 'Summary & reports'],
    [['Ctrl', '5'], 'Local projects & tasks'],
    [['Ctrl', ','], 'Settings & connections'],
    [['F6'], 'Cycle between sidebar, command bar, content and status bar']
  ]],
  ['Actions', [
    [['Ctrl', 'N'], 'New local entry (focuses Quick Entry on Today)'],
    [['Ctrl', 'K'], 'Open Command Palette (slash "/" excluded)'],
    [['F1'], 'Open Keyboard shortcuts help']
  ]],
  ['Menus & Dialogs', [
    [['Alt', 'F / V / T / H'], 'Open File, View, Tools or Help menu'],
    [['↑ / ↓ / Home / End'], 'Navigate menus and issue rows'],
    [['Shift', 'F10'], 'Open context commands for focused row'],
    [['Esc'], 'Dismiss topmost menu or dialog']
  ]]
];
window.prototypeCatalogue.push({ id: 'UI-055', name: 'Keyboard and desktop interaction help', form: 'Help dialog', task: 'JWD-150', requirements: ['NFR-006', 'NFR-022'], states: 'Shortcut reference; keyboard-only interaction and window-preview limitations.', stage: 'wireframe' });
window.prototypeScreens['UI-055'] = {
  layoutReviewed: true,
  scenarios: [['normal', 'Keyboard reference']],
  render(root) {
    const d = dialog(root, 'Keyboard shortcuts', () => { location.hash = previousWorkspace; });
    for (const [grpName, rows] of shortcutGroups) {
      d.append(el('h3', grpName, 'shortcut-group-title'));
      const table = el('table', '', 'shortcut-table');
      for (const [keys, action] of rows) {
        const row = el('tr');
        const th = el('th');
        keys.forEach((k, i) => { if (i > 0) th.append(document.createTextNode(' + ')); th.append(el('kbd', k, 'keycap')); });
        row.append(th, el('td', action));
        table.append(row);
      }
      d.append(table);
    }
    d.append(el('p', 'App shortcuts never interrupt text fields or another open dialog. Window controls, tray and file pickers are labelled previews here.', 'help'));
  }
};

const workspaces = id => { const n = Number(id.slice(3)); return n <= 7 ? 'UI-005' : n <= 10 ? 'UI-008' : n <= 16 ? 'UI-005' : n <= 19 ? 'UI-017' : n <= 26 ? 'UI-020' : n <= 29 ? 'UI-005' : n <= 39 ? 'UI-034' : n <= 46 ? 'UI-040' : 'UI-017'; };
const desktopTitles = { 'UI-005': 'Today', 'UI-008': 'Projects', 'UI-020': 'Issues', 'UI-034': 'Pending', 'UI-040': 'Summary', 'UI-017': 'Settings' };
let previousWorkspace = '#UI-005/normal', previousBackground = null;

window.desktopRender = (surface, scenario) => {
  closeMenu(false);
  const id = surface.id, gated = ['UI-002', 'UI-003'].includes(id) || id === 'UI-004' && ['normal', 'verifying', 'cancelled', 'failed', 'unavailable'].includes(scenario);
  document.body.dataset.desktopGate = String(gated); side.hidden = gated; bar.hidden = gated; menus.hidden = gated;
  const route = workspaces(id);
  heading.textContent = desktopTitles[route] || surface.name;
  for (const a of side.querySelectorAll('a[data-route]')) {
    a.removeAttribute('aria-current');
    if (a.dataset.route === route) a.setAttribute('aria-current', 'page');
  }
  renderBarTimer();
  // Update status dot (amber for offline/error/checking, green otherwise)
  const rawStatus = document.querySelector('.status-bar > span:first-child')?.textContent || '';
  if (statusLeft) {
    statusText.textContent = rawStatus;
    statusLeft.replaceChildren(statusDot, statusText);
    const warn = /offline|error|unavailable|locked|checking/i.test(rawStatus + ' ' + scenario);
    statusDot.className = 'status-dot' + (warn ? ' warn' : '');
  }
  if (['UI-006', 'UI-011', 'UI-021', 'UI-027', 'UI-028', 'UI-033'].includes(id) && !canvas.querySelector('dialog')) {
    const nodes = [...canvas.childNodes], target = previousWorkspace;
    const d = dialog(canvas, surface.name, () => { window.prototypeFocusTarget = 'new-entry-command'; location.hash = target; });
    d.classList.add('desktop-owned-dialog');
    for (const node of nodes) d.append(node);
  }
  if (canvas.querySelector('dialog') && previousBackground && !canvas.querySelector('.daily-grid,.issue-list')) {
    const backdrop = previousBackground.cloneNode(true); backdrop.classList.add('desktop-owned-background'); backdrop.inert = true; backdrop.setAttribute('aria-hidden', 'true');
    backdrop.querySelectorAll('[id]').forEach(n => n.removeAttribute('id')); canvas.prepend(backdrop);
  } else if (!canvas.querySelector('dialog') && !gated && ['UI-005', 'UI-008', 'UI-020', 'UI-022', 'UI-034', 'UI-040', 'UI-017', 'UI-047', 'UI-048'].includes(id)) {
    previousWorkspace = '#' + id + '/' + scenario; previousBackground = el('div'); for (const node of canvas.children) previousBackground.append(node.cloneNode(true));
  }
  document.body.dataset.floating = String(id === 'UI-013');
};

document.addEventListener('keydown', e => {
  if (activeMenu || document.querySelector('dialog[open]') || document.body.dataset.desktopGate === 'true') return;
  const editing = ['INPUT', 'TEXTAREA', 'SELECT'].includes(document.activeElement?.tagName) || document.activeElement?.isContentEditable;
  if (e.key === 'F6') { e.preventDefault(); const regions = [nav.querySelector('a'), collapse, canvas.querySelector('button,input,select,a,textarea'), document.getElementById('review-toggle')].filter(x => x && x.getClientRects().length); const index = regions.findIndex(x => x === document.activeElement || x.parentElement.contains(document.activeElement)); regions[(index + (e.shiftKey ? -1 : 1) + regions.length) % regions.length]?.focus(); return; }
  if (editing) return;
  if (e.altKey && !e.ctrlKey) { const index = { f: 0, v: 1, t: 2, h: 3 }[e.key.toLowerCase()]; if (index !== undefined) { e.preventDefault(); menus.children[index].click(); return; } }
  if (e.key === 'F1') { e.preventDefault(); go('UI-055'); }
  if (e.ctrlKey && !e.altKey && !e.shiftKey) {
    const target = { n: 'UI-006', '1': 'UI-005', '2': 'UI-020', '3': 'UI-034', '4': 'UI-040', '5': 'UI-008', ',': 'UI-017' }[e.key.toLowerCase()];
    if (target) { e.preventDefault(); go(target); }
  }
});
window.dispatchEvent(new Event('hashchange'));
})();

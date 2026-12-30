/* Shared prototype DOM/presentation helpers and crisp inline SVG icon kit; zero network/external assets. */
(() => {
'use strict';
const ICONS = {
  plus: 'M12 5v14M5 12h14',
  play: 'M6 4l14 8-14 8V4z',
  pause: 'M6 4h4v16H6zM14 4h4v16h-4z',
  square: 'M5 5h14v14H5z',
  pip: 'M21 9V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h4M13 13h8v6h-8z',
  minimize: 'M4 14h6v6M20 10h-6V4M14 10l7-7M3 21l7-7',
  search: 'M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM21 21l-4.3-4.3',
  refresh: 'M21 12a9 9 0 1 1-2.64-6.36L21 8M21 3v5h-5',
  download: 'M12 3v12M7 10l5 5 5-5M5 20h14',
  upload: 'M12 15V3M7 8l5-5 5 5M5 20h14',
  edit: 'M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4L16.5 3.5z',
  copy: 'M9 9h10v10H9zM5 15H4a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v1',
  split: 'M16 3h5v5M8 3H3v5M12 22v-8.3a4 4 0 0 0-1.17-2.83L3 3M15 9l6-6',
  trash: 'M3 6h18M8 6V4h8v2M19 6l-1 14H6L5 6M10 11v6M14 11v6',
  clock: 'M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zM12 6v6l4 2',
  bookmark: 'M6 3h12a1 1 0 0 1 1 1v17l-7-4-7 4V4a1 1 0 0 1 1-1z',
  notebook: 'M4 4h16v16H4zM8 2v4M12 2v4M16 2v4M8 10h8M8 14h5',
  folder: 'M3 6a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6z',
  list: 'M8 6h13M8 12h13M8 18h13M3 6h.01M3 12h.01M3 18h.01',
  check: 'M20 6L9 17l-5-5',
  send: 'M22 2L11 13M22 2l-7 20-4-9-9-4 20-7z',
  chart: 'M3 3v18h18M9 17V9M14 17V5M19 17v-4',
  settings: 'M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4',
  keyboard: 'M3 6h18a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1zM6 10h.01M10 10h.01M14 10h.01M18 10h.01M8 14h8',
  external: 'M15 3h6v6M10 14L21 3M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6',
  menu: 'M3 6h18M3 12h18M3 18h18',
  layers: 'M12 2L2 7l10 5 10-5-10-5zM2 17l10 5 10-5M2 12l10 5 10-5',
  sun: 'M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2',
  eye: 'M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7-10-7-10-7zM12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z',
  x: 'M18 6L6 18M6 6l12 12'
};

const icon = (name, size = 14) => {
  const ns = 'http://www.w3.org/2000/svg';
  const svg = document.createElementNS(ns, 'svg');
  svg.setAttribute('viewBox', '0 0 24 24');
  svg.setAttribute('width', String(size));
  svg.setAttribute('height', String(size));
  svg.setAttribute('aria-hidden', 'true');
  svg.setAttribute('class', 'ui-ico');
  svg.dataset.icon = name;
  const path = document.createElementNS(ns, 'path');
  path.setAttribute('d', ICONS[name] || ICONS.check);
  svg.append(path);
  return svg;
};

const el = (tag, text, cls) => { const n = document.createElement(tag); if (text) n.textContent = text; if (cls) n.className = cls; return n; };
const go = (id, scenario = 'normal') => { location.hash = id + '/' + scenario; };
const button = (text, fn, primary = false, ico = '') => {
  const n = el('button', '', primary ? 'primary' : '');
  n.type = 'button';
  if (ico) n.append(icon(ico));
  if (text) n.append(document.createTextNode(text));
  n.addEventListener('click', fn);
  return n;
};
const link = (text, id, scenario = 'normal', ico = '') => button(text, () => go(id, scenario), false, ico);
const actions = (...nodes) => { const n = el('div', '', 'actions'); n.append(...nodes); return n; };
const note = (root, text, error = false) => { const n = el('p', text, 'flow-notice' + (error ? ' error-text' : '')); n.setAttribute('role', error ? 'alert' : 'status'); root.append(n); return n; };
const field = (root, id, label, value, onInput, type = 'text') => { const wrap = el('div', '', 'flow-field'), l = el('label', label), n = el(type === 'textarea' ? 'textarea' : 'input'); l.htmlFor = id; n.id = id; if (type !== 'textarea') n.type = type; n.value = value; n.addEventListener('input', () => onInput(n.value)); wrap.append(l, n); root.append(wrap); return n; };
const select = (root, id, label, choices, value, onChange) => { const wrap = el('div', '', 'flow-field'), l = el('label', label), n = el('select'); l.htmlFor = id; n.id = id; for (const [v, t] of choices) { const o = el('option', t); o.value = v; n.append(o); } n.value = value; n.addEventListener('change', () => onChange(n.value)); wrap.append(l, n); root.append(wrap); return n; };
const panel = (root, title, copy) => { const n = el('section', '', 'flow-panel'); n.append(el('h2', title)); if (copy) n.append(el('p', copy)); root.append(n); return n; };
const dialog = (root, title, onClose) => { const suffix = document.querySelectorAll('dialog[open]').length, unique = suffix ? '-' + suffix : ''; const n = el('dialog', '', 'dialog-wide'), header = el('header'), h = el('h2', title); h.id = 'workflow-dialog-title' + unique; n.setAttribute('aria-labelledby', h.id); const closeBtn = button('', () => n.close(), false, 'x'); closeBtn.className = 'btn-icon btn-ghost'; closeBtn.setAttribute('aria-label', 'Close dialog'); closeBtn.title = 'Close (Esc)'; header.append(h, closeBtn); n.append(header); n.addEventListener('close', () => { if (n.isConnected && n.returnValue !== 'reset') onClose(); }); const review = el('div', '', 'dialog-review-control'), id = location.hash.slice(1).split('/')[0]; if (window.prototypeScreens?.[id]) select(review, 'workflow-dialog-scenario' + unique, 'Prototype scenario', window.prototypeScreens[id].scenarios, location.hash.split('/')[1] || 'normal', s => go(id, s)); n.append(review); root.append(n); n.showModal(); return n; };
const back = (id, scenario, focus) => { window.prototypeFocusTarget = focus; go(id, scenario); };

window.prototypeUI = { el, icon, go, button, link, actions, note, field, select, panel, dialog, back };
})();

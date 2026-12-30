/* Presentation-only wireframe. No provider, native, persistence or business services. */
(() => {
  'use strict';
  const catalogue = window.prototypeCatalogue;
  const byId = id => document.getElementById(id);
  const el = (tag, text, className) => { const node = document.createElement(tag); if (text) node.textContent = text; if (className) node.className = className; return node; };
  const link = (text, id) => { const a = el('a', text); a.href = '#' + id; return a; };
  const groups = { 'JWD-139':'Shell & shared components', 'JWD-140':'Startup & lock', 'JWD-141':'Today & local work', 'JWD-142':'Timer & Windows lifecycle', 'JWD-143':'Connections', 'JWD-144':'Issues & notes', 'JWD-145':'Worklog maintenance', 'JWD-146':'Pending & recovery', 'JWD-147':'Summary & export', 'JWD-148':'Personal tools', 'JWD-149':'Settings & recovery' };
  const orderedTasks = Object.keys(groups);
  const currentId = () => catalogue.some(s => s.id === location.hash.slice(1).split('/')[0]) ? location.hash.slice(1).split('/')[0] : 'UI-001';
  function renderCatalogue() {
    const query = byId('search').value.trim().toLowerCase();
    const visible = catalogue.filter(s => (s.id + ' ' + s.name + ' ' + s.task).toLowerCase().includes(query));
    byId('catalogue').replaceChildren();
    for (const task of orderedTasks) {
      const surfaces = visible.filter(s => s.task === task); if (!surfaces.length) continue;
      byId('catalogue').append(el('div', groups[task], 'group'));
      for (const s of surfaces) {
        const a = link(s.name, s.id); a.append(el('small', s.id + ' | ' + (window.prototypeScreens?.[s.id] ? (window.prototypeScreens[s.id].layoutReviewed ? 'Styled draft' : 'Wireframe for review') : s.stage === 'wireframe' ? 'Styled draft' : 'Planned')));
        if (s.id === currentId()) a.setAttribute('aria-current', 'page');
        byId('catalogue').append(a);
      }
    }
    byId('count').textContent = visible.length + ' of 54 surfaces';
    byId('no-results').hidden = visible.length !== 0;
  }
  function block(title, text) { const b = el('section', '', 'block'); b.append(el('h3', title), el('p', text)); return b; }
  function shell() {
    const title = el('div', '', 'title-row'); const t = el('div'); t.append(el('h2','Today'),el('p','Quick Entry first, saved work next. No account required.')); title.append(t,link('Manage projects','UI-008'));
    const cols = el('div','','columns'); const primary = el('div'); const entry = block('Quick Entry','Duration / date / time / zone / project or unassigned / description');
    entry.append(el('div','','skeleton'),el('div','','skeleton short'),link('Open Quick Entry','UI-006'));
    const saved = block('Saved entries','The daily list and total belong here. Rows will distinguish local work, destination and publication state.');
    saved.append(el('div','','skeleton'),el('div','','skeleton short'),link('Open saved entries','UI-005')); primary.append(entry,saved);
    const secondary = el('div'); secondary.append(block('Timer','Compact idle / running / paused control. Full lifecycle is JWD-142.'),block('Shortcuts','Apply a template or reopen a recent item. Full template management stays secondary.'));
    cols.append(primary,secondary); byId('canvas').append(title,cols);
    const actions = el('div','','actions');actions.append(link('Inspect shared components','UI-054'),el('small','Shell and local-work layouts confirmed; remaining workflows are in the catalogue.')); byId('canvas').append(actions);
  }
  function gallery() {
    const header=el('div','','title-row');header.append(el('h2','Shared components'),link('Back to shell','UI-001'));byId('canvas').append(header);
    const grid=el('div','','gallery');
    const controls=block('Actions','Primary, secondary, disabled and pending treatments share geometry. Try Dark, Light, System and both densities.');
    const actions=el('div','','actions'); const primary=el('button','Open example dialog');primary.id='dialog-open';primary.className='primary';primary.addEventListener('click',()=>byId('sample-dialog').showModal());
    const disabled=el('button','Unavailable');disabled.disabled=true;actions.append(primary,disabled);controls.append(actions);
    const fields=block('Fields & validation','Explicit labels, nearby help and announced errors.');const label=el('label','Example description');label.htmlFor='gallery-field';const input=el('input');input.id='gallery-field';input.placeholder='Type to check text and focus';fields.append(label,input);
    const rows=block('Rows & selection','Account/source identity stays with the entry. Duration aligns at the end.');for(const [name,value] of [['Local project / planning','45 min'],['Unassigned / documentation','30 min']]){const row=el('div','','row');row.append(el('span',name),el('strong',value));rows.append(row);}
    const states=block('Feedback & empty states','Loading, error, empty and unknown states use text as well as visual treatment.');const select=el('select');select.id='feedback-state';select.setAttribute('aria-label','Feedback scenario');for(const value of ['Normal','Empty','Loading','Success','Validation','Error','Offline','Incomplete','Unsaved','Needs checking']){const o=el('option',value);o.value=value;select.append(o);}const msg=el('p','No entries yet. Save local work to start your day.','help');msg.id='feedback-copy';msg.setAttribute('role','status');select.addEventListener('change',()=>{msg.textContent={Normal:'Sample workspace ready. Nothing is saved.',Success:'Sample saved locally. No provider request was made.',Validation:'Enter a duration before saving. Sample validation only.',Offline:'Offline sample. Local work remains available.',Incomplete:'Jira coverage incomplete. Showing local entries only.',Unsaved:'Unsaved sample changes. Save, discard or cancel before leaving.',Empty:'No entries yet. Save local work to start your day.',Loading:'Loading sample entries...',Error:'Sample entries could not load. Your unsaved work remains here.','Needs checking':'Outcome is unknown. Check the destination before trying again.'}[select.value];});states.append(select,msg);
    grid.append(controls,fields,rows,states);byId('canvas').append(grid);
  }
  function render() {
    window.prototypeDialogReturn=null;
    const s=catalogue.find(x=>x.id===currentId()); byId('surface-id').textContent=s.id+' | '+s.form+' | '+s.task;
    byId('surface-name').textContent=s.name;byId('surface-description').textContent=s.id==='UI-001'?'Owner-confirmed shell hierarchy; styled draft for review.':s.id==='UI-054'?'Shared components: theme, density, state and keyboard review.':'This surface has not been built. Its scope is shown for traceable review.';
    byId('stage').textContent=s.stage==='wireframe'?'Styled draft | layout confirmed':'Planned | not implemented';
    byId('canvas').replaceChildren();byId('canvas').dataset.scenario=location.hash.split('/')[1] || 'normal';byId('feedback').hidden=true;
    document.querySelectorAll('.app-bar nav a').forEach(a=>a.removeAttribute('aria-current'));
    const workflow=window.prototypeScreens?.[s.id];
    const number=Number(s.id.slice(3));const navTarget=number<=10?'UI-005':number>=20&&number<=26?'UI-020':number>=34&&number<=39?'UI-034':number>=40&&number<=46?'UI-040':number>=47||number>=17&&number<=19?'UI-017':null;
    for(const a of document.querySelectorAll('.app-bar nav a')){if(a.hash==='#'+navTarget)a.setAttribute('aria-current','page');}
    const scenario=location.hash.split('/')[1] || 'normal';
    const controls=byId('workflow-controls');controls.replaceChildren();controls.hidden=!workflow;
    document.documentElement.dataset.fidelity=workflow && !workflow.layoutReviewed ? 'wireframe' : 'styled';
    const locked=s.id==='UI-004' && ['normal','verifying','cancelled','failed','unavailable'].includes(scenario);
    document.querySelector('.app-bar nav').hidden=['UI-002','UI-003'].includes(s.id) || locked;
    document.querySelector('.status-bar span').textContent=workflow?.status ? workflow.status(scenario) : s.id==='UI-002'?'Opening local workspace':s.id==='UI-003'?'Local setup | works offline':locked?'Workspace locked | contents hidden':'Local workspace | no connected accounts';
    if(workflow){
      byId('stage').textContent=workflow.layoutReviewed?'Styled draft | review pending':'Wireframe | layout review pending';
      byId('surface-description').textContent='Synthetic scenario. No actual storage, OS verification or provider operation.';
      const label=el('label','Scenario');label.htmlFor='workflow-scenario';const select=el('select');select.id='workflow-scenario';
      for(const [value,name] of workflow.scenarios){const o=el('option',name);o.value=value;select.append(o);}select.value=workflow.scenarios.some(x=>x[0]===scenario)?scenario:'normal';
      select.addEventListener('change',()=>{location.hash=s.id+'/'+select.value;});
      controls.append(label,select,el('span',workflow.layoutReviewed?'Styled draft after owner layout review':'Review layout and paths before styling.','help'));
    }
    if(workflow) workflow.render(byId('canvas'),scenario);
    else if(s.id==='UI-001') { document.querySelector('.app-bar nav a').setAttribute('aria-current','page');shell(); }
    else if(s.id==='UI-054') gallery();
    else {const pane=el('div','','empty');pane.append(el('h3',s.name+' is planned'),el('p',s.states),el('p','Owner: '+s.task+' | Requirements: '+s.requirements.join(', ')),link('Return to shell','UI-001'));byId('canvas').append(pane);}
    renderCatalogue();
  }
  byId('search').addEventListener('input',renderCatalogue);
  byId('reset').addEventListener('click',()=>{document.querySelectorAll('dialog[open]').forEach(d=>d.close('reset'));byId('search').value='';(window.prototypeResetters || []).forEach(reset=>reset());byId('sample-description').value='Review the local worklog flow';if(location.hash==='#UI-001')render();else location.hash='UI-001';byId('screen').focus();});
  byId('nested-open').addEventListener('click',()=>byId('confirm-dialog').showModal());
  byId('confirm-dialog').addEventListener('close',()=>{if(byId('confirm-dialog').returnValue==='discard'){byId('sample-description').value='';} });
  byId('sample-dialog').addEventListener('close',()=>{if(byId('sample-dialog').returnValue==='save'){byId('feedback').textContent='Sample save only - nothing was saved to disk or published.';byId('feedback').hidden=false;}});
  const media=window.matchMedia('(prefers-color-scheme: light)');
  function applyTheme(){document.documentElement.dataset.theme=byId('theme').value==='system'?(media.matches?'light':'dark'):byId('theme').value;}
  byId('theme').addEventListener('change',applyTheme);media.addEventListener('change',applyTheme);
  byId('density').addEventListener('change',()=>{document.documentElement.dataset.density=byId('density').value;});
  window.addEventListener('hashchange',()=>{render();const target=window.prototypeFocusTarget;window.prototypeFocusTarget=null;(target&&document.getElementById(target)||byId('screen')).focus();});render();
})();

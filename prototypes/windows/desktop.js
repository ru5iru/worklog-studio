/* Windows interaction prototype. All window/OS behavior is a labelled preview. */
(() => {
'use strict';
const U=window.prototypeUI,{el,button:b,go,actions,dialog}=U;
const workspace=document.querySelector('.workspace'),canvas=document.getElementById('canvas'),bar=document.querySelector('.app-bar'),nav=document.querySelector('.workspace-nav');
const caption=el('header','','desktop-caption');caption.append(el('span','Worklog Studio','caption-name'),el('span','Windows desktop prototype','caption-preview'));
const windowButtons=el('div','','caption-buttons');
function windowPreview(kind){const d=dialog(canvas,kind+' window preview',()=>{});d.append(el('p','This HTML prototype cannot control a native Windows window. The application retains its current work and active timer.'));d.append(b('Restore Worklog Studio',()=>d.close()));}
for(const [label,path,fn] of [
 ['Minimize window preview','M4 8h8',()=>windowPreview('Minimized')],
 ['Maximize or restore window preview','M4 3h8v8H4z',()=>document.body.classList.toggle('window-restored')],
 ['Close to tray preview','M4 3l8 8M12 3l-8 8',()=>document.body.dataset.desktopGate==='true'?windowPreview('Hidden locked'):go('UI-015','hidden')]
]){const button=b('',fn);button.setAttribute('aria-label',label);button.title=label;const svg=document.createElementNS('http://www.w3.org/2000/svg','svg');svg.setAttribute('viewBox','0 0 16 16');svg.setAttribute('aria-hidden','true');const p=document.createElementNS(svg.namespaceURI,'path');p.setAttribute('d',path);svg.append(p);button.append(svg);windowButtons.append(button);}
caption.append(windowButtons);workspace.prepend(caption);
const menus=el('div','','desktop-menubar');menus.setAttribute('role','menubar');menus.setAttribute('aria-label','Application menu');caption.after(menus);
const body=el('div','','desktop-body'),side=el('aside','','desktop-sidebar');side.setAttribute('aria-label','Workspace navigation');side.append(el('div','Workspace','nav-heading'),nav);canvas.before(body);body.append(side,canvas);
nav.replaceChildren();
for(const [id,label] of [['UI-005','Today'],['UI-008','Projects'],['UI-020','Issues'],['UI-034','Pending'],['UI-040','Summary'],['UI-017','Settings']]){const a=el('a',label);a.href='#'+id+'/normal';a.dataset.route=id;a.id='nav-'+id;nav.append(a);}
const sideTools=el('div','','nav-secondary');sideTools.append(el('div','Personal tools','nav-heading'),b('Templates',()=>go('UI-027')),b('Recent work',()=>go('UI-028')),b('Keyboard shortcuts',()=>go('UI-055')));side.append(sideTools);
const heading=bar.querySelector('strong');heading.id='desktop-location';heading.textContent='Today';
const collapse=b('Navigation',()=>{document.body.classList.toggle('nav-collapsed');collapse.setAttribute('aria-expanded',String(!document.body.classList.contains('nav-collapsed')));});collapse.id='navigation-toggle';collapse.setAttribute('aria-expanded','true');bar.prepend(collapse);
const newEntry=b('New entry',()=>go('UI-006'),true);newEntry.id='new-entry-command';newEntry.title='New local entry (Ctrl+N)';bar.insertBefore(newEntry,document.querySelector('.workspace-tools'));
for(const a of document.querySelectorAll('.workspace-tools>a'))if(['Templates','Recent'].includes(a.textContent))a.remove();
let activeMenu=null;window.prototypeDesktopMenuOpen=()=>Boolean(activeMenu);
function closeMenu(restore=true){if(!activeMenu)return;const {popup,trigger}=activeMenu;activeMenu=null;popup.remove();trigger.setAttribute('aria-expanded','false');if(restore)trigger.focus();}
function showMenu(trigger,entries){closeMenu(false);const popup=el('div','','desktop-menu');popup.setAttribute('role','menu');const rect=trigger.getBoundingClientRect();popup.style.left=Math.min(rect.left,innerWidth-260)+'px';popup.style.top=rect.bottom+'px';const dialogs=[...document.querySelectorAll('dialog[open]')];(dialogs.at(-1)||document.body).append(popup);trigger.setAttribute('aria-expanded','true');activeMenu={popup,trigger};
for(const [label,fn,shortcut] of entries){const item=b(label,()=>{closeMenu(false);fn();});item.setAttribute('role','menuitem');if(shortcut)item.append(el('kbd',shortcut));popup.append(item);}
const items=[...popup.querySelectorAll('button')];items[0]?.focus();popup.addEventListener('keydown',e=>{let i=items.indexOf(document.activeElement);if(['ArrowDown','ArrowUp','Home','End'].includes(e.key)){e.preventDefault();i=e.key==='Home'?0:e.key==='End'?items.length-1:(i+(e.key==='ArrowDown'?1:-1)+items.length)%items.length;items[i].focus();}if(e.key==='Escape'){e.preventDefault();closeMenu();}if(e.key==='Tab')closeMenu(false);if(['ArrowLeft','ArrowRight'].includes(e.key)&&menus.contains(trigger)){e.preventDefault();const triggers=[...menus.children],index=triggers.indexOf(trigger),next=triggers[(index+(e.key==='ArrowRight'?1:-1)+triggers.length)%triggers.length];closeMenu(false);next.click();}e.stopPropagation();});}
const menuData={
 File:[['New local entry',()=>go('UI-006'),'Ctrl+N'],['Projects',()=>go('UI-008')],['Export backup',()=>go('UI-049')],['Restore backup',()=>go('UI-050')],['Lock workspace',()=>go('UI-004')],['Quit...',()=>go('UI-016')]],
 View:[['Today',()=>go('UI-005'),'Ctrl+1'],['Issues',()=>go('UI-020'),'Ctrl+2'],['Pending changes',()=>go('UI-034'),'Ctrl+3'],['Summary',()=>go('UI-040'),'Ctrl+4'],['Toggle navigation',()=>collapse.click()],['Toggle theme',()=>document.getElementById('workspace-theme').click()],['Review screens',()=>document.getElementById('review-toggle').click()]],
 Tools:[['Command palette',()=>document.getElementById('command-trigger').click(),'Ctrl+K'],['Timer',()=>go('UI-011')],['Floating timer preview',()=>go('UI-013')],['Templates',()=>go('UI-027')],['Recent work',()=>go('UI-028')],['Connections',()=>go('UI-017')],['Preferences',()=>go('UI-047')]],
 Help:[['Keyboard shortcuts',()=>go('UI-055'),'F1'],['About and licenses',()=>go('UI-052')],['Window and tray behavior',()=>go('UI-015')]]
};
for(const [name,items] of Object.entries(menuData)){const trigger=b(name,()=>activeMenu?.trigger===trigger?closeMenu():showMenu(trigger,items));trigger.setAttribute('role','menuitem');trigger.setAttribute('aria-haspopup','menu');trigger.setAttribute('aria-expanded','false');menus.append(trigger);}
menus.addEventListener('keydown',e=>{if(!['ArrowLeft','ArrowRight','ArrowDown'].includes(e.key))return;e.preventDefault();const items=[...menus.children],i=items.indexOf(document.activeElement);if(e.key==='ArrowDown')items[Math.max(0,i)].click();else items[(i+(e.key==='ArrowRight'?1:-1)+items.length)%items.length].focus();});
document.addEventListener('pointerdown',e=>{if(activeMenu&&!activeMenu.popup.contains(e.target)&&!menus.contains(e.target))closeMenu(false);});
// Context commands reuse existing row actions, including their selected-item guards.
canvas.addEventListener('contextmenu',e=>{const row=e.target.closest('.entry-item,.issue-list>li');if(!row)return;const commands=[...row.querySelectorAll('button')];if(!commands.length)return;e.preventDefault();const trigger=commands[0];showMenu(trigger,commands.map(c=>[c.textContent,()=>c.click()]));});
canvas.addEventListener('keydown',e=>{if(e.key==='F10'&&e.shiftKey){const row=e.target.closest('.entry-item,.issue-list>li');if(row){e.preventDefault();row.dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,cancelable:true}));}}if(['ArrowDown','ArrowUp'].includes(e.key)&&e.target.matches('.issue-open')){const rows=[...canvas.querySelectorAll('.issue-open')],i=rows.indexOf(e.target);e.preventDefault();rows[Math.max(0,Math.min(rows.length-1,i+(e.key==='ArrowDown'?1:-1)))].focus();}});
const shortcuts=[['Ctrl+N','New local entry'],['Ctrl+K','Command palette'],['Ctrl+1 / 2 / 3 / 4','Today / Issues / Pending / Summary'],['F6 / Shift+F6','Move between navigation, commands, content and status'],['Alt+F / V / T / H','Open File / View / Tools / Help'],['Arrow keys, Home, End','Move within a menu; arrows move between issue rows'],['Enter / Space','Activate the focused control'],['Shift+F10','Open commands for the focused worklog or issue row'],['Escape','Dismiss the topmost menu or dialog'],['F1','Keyboard help']];
window.prototypeCatalogue.push({id:'UI-055',name:'Keyboard and desktop interaction help',form:'Help dialog',task:'JWD-150',requirements:['NFR-006','NFR-022'],states:'Shortcut reference; keyboard-only interaction and window-preview limitations.',stage:'wireframe'});
window.prototypeScreens['UI-055']={layoutReviewed:true,scenarios:[['normal','Keyboard reference']],render(root){const d=dialog(root,'Keyboard shortcuts',()=>{location.hash=previousWorkspace;});const table=el('table','','shortcut-table');for(const [keys,action]of shortcuts){const row=el('tr');row.append(el('th',keys),el('td',action));table.append(row);}d.append(table,el('p','App shortcuts do not interrupt text fields or another open dialog. Window controls, tray and file pickers are labelled previews here. Native Windows behavior needs the installed application.','help'));}};
const workspaces=id=>{const n=Number(id.slice(3));return n<=7?'UI-005':n<=10?'UI-008':n<=16?'UI-005':n<=19?'UI-017':n<=26?'UI-020':n<=29?'UI-005':n<=39?'UI-034':n<=46?'UI-040':'UI-017';};
let previousWorkspace='#UI-005/normal',previousBackground=null;
window.desktopRender=(surface,scenario)=>{
 closeMenu(false);const id=surface.id,n=Number(id.slice(3)),gated=['UI-002','UI-003'].includes(id)||id==='UI-004'&&['normal','verifying','cancelled','failed','unavailable'].includes(scenario);
 document.body.dataset.desktopGate=String(gated);side.hidden=gated;bar.hidden=gated;menus.hidden=gated;
 heading.textContent=surface.name.replace(' and Entries','').replace('Assigned Issues','Issues');
 nav.querySelectorAll('a').forEach(a=>{a.removeAttribute('aria-current');if(a.dataset.route===workspaces(id))a.setAttribute('aria-current','page');});
 const timerLink=bar.querySelector('a[href="#UI-011"]'),reading=window.prototypeTimerReading?.();
 if(timerLink&&reading){timerLink.textContent=reading.phase==='idle'?'Start timer':reading.elapsed+' '+reading.phase;timerLink.title=reading.context;}
 // Entry, lookup and personal tools are owned dialogs, not independent pages.
 if(['UI-006','UI-021','UI-027','UI-028'].includes(id)&&!canvas.querySelector('dialog')){
   const nodes=[...canvas.childNodes],target=previousWorkspace;
   const d=dialog(canvas,surface.name,()=>{window.prototypeFocusTarget='new-entry-command';location.hash=target;});d.classList.add('desktop-owned-dialog');
   for(const node of nodes)d.append(node);
 }
 if(canvas.querySelector('dialog')&&previousBackground&&!canvas.querySelector('.daily-grid,.issue-list')){
   const backdrop=previousBackground.cloneNode(true);backdrop.classList.add('desktop-owned-background');backdrop.inert=true;backdrop.setAttribute('aria-hidden','true');
   backdrop.querySelectorAll('[id]').forEach(n=>n.removeAttribute('id'));canvas.prepend(backdrop);
 }else if(!canvas.querySelector('dialog')&&!gated&&['UI-005','UI-008','UI-020','UI-022','UI-034','UI-040','UI-017','UI-047','UI-048'].includes(id)){
   previousWorkspace='#'+id+'/'+scenario;previousBackground=el('div');for(const node of canvas.children)previousBackground.append(node.cloneNode(true));
 }
 // Only genuine secondary windows detach from the main frame.
 document.body.dataset.floating=String(id==='UI-013');
 // Keep review metadata out of ordinary task copy; do not remove safety statements.
 document.querySelector('.caption-preview').textContent='Windows desktop prototype';
};
document.addEventListener('keydown',e=>{
 if(activeMenu||document.querySelector('dialog[open]')||document.body.dataset.desktopGate==='true')return;
 const editing=['INPUT','TEXTAREA','SELECT'].includes(document.activeElement?.tagName)||document.activeElement?.isContentEditable;
 if(e.key==='F6'){e.preventDefault();const regions=[nav.querySelector('a'),collapse,canvas.querySelector('button,input,select,a,textarea'),document.getElementById('review-toggle')].filter(x=>x&&x.getClientRects().length);const index=regions.findIndex(x=>x===document.activeElement||x.parentElement.contains(document.activeElement));regions[(index+(e.shiftKey?-1:1)+regions.length)%regions.length]?.focus();return;}
 if(editing)return;
 if(e.altKey&&!e.ctrlKey){const index={f:0,v:1,t:2,h:3}[e.key.toLowerCase()];if(index!==undefined){e.preventDefault();menus.children[index].click();return;}}
 if(e.key==='F1'){e.preventDefault();go('UI-055');}
 if(e.ctrlKey&&!e.altKey&&!e.shiftKey){const target={n:'UI-006','1':'UI-005','2':'UI-020','3':'UI-034','4':'UI-040'}[e.key.toLowerCase()];if(target){e.preventDefault();go(target);}}
});
window.dispatchEvent(new Event('hashchange'));
})();

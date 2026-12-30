/* JWD-141: synthetic prepared snapshots; ephemeral presentation only. */
(() => {
'use strict';
const screens=window.prototypeScreens,F=window.prototypeLocalFixtures;
const initial=()=>({drafts:{},selected:F.days.normal.rows[0],dayKey:'normal',dayReturn:'normal',trigger:'saved-entry-a',boundId:'a',connection:'work',boundConnection:'work',project:F.projects.normal[0],task:F.projects.normal[0].tasks[0],projectReturn:'normal',projectTrigger:'create-project',projectName:'Website refresh',taskName:'Review layout',projectResult:'saved',collapsedProjects:{}});
let state=initial();(window.prototypeResetters ||= []).push(()=>state=initial());
const el=(tag,text,cls)=>{const e=document.createElement(tag);if(text)e.textContent=text;if(cls)e.className=cls;return e;};
const go=(id,fixture='normal')=>{location.hash=id+'/'+fixture;};
const btn=(text,fn,primary=false)=>{const b=el('button',text,primary?'primary':'');b.type='button';b.addEventListener('click',fn);return b;};
const jump=(text,id,fixture='normal')=>btn(text,()=>go(id,fixture));
const actions=(...items)=>{const a=el('div','','actions');a.append(...items);return a;};
const note=(root,text,error=false)=>{const p=el('p',text,'flow-notice'+(error?' error-text':''));p.setAttribute('role',error?'alert':'status');root.append(p);return p;};
const field=(root,id,label,value,onInput,type='text')=>{const w=el('div','','flow-field'),l=el('label',label),i=el(type==='textarea'?'textarea':'input');l.htmlFor=id;if(type!=='textarea')i.type=type;i.id=id;i.value=value;i.addEventListener('input',()=>onInput(i.value));w.append(l,i);root.append(w);return i;};
const select=(root,id,label,options,value,onChange)=>{const w=el('div','','flow-field'),l=el('label',label),s=el('select');l.htmlFor=id;s.id=id;for(const [v,t] of options){const o=el('option',t);o.value=v;s.append(o);}s.value=value;s.addEventListener('change',()=>onChange(s.value));w.append(l,s);root.append(w);return s;};
const back=(id,fixture,focus)=>{window.prototypeFocusTarget=focus;go(id,fixture);};
const modal=(root,title,returnId,focusId,returnFixture='normal')=>{const U=window.prototypeUI,d=el('dialog','','dialog-wide');d.setAttribute('aria-labelledby','work-dialog-title');const h=el('header'),heading=el('h2',title);heading.id='work-dialog-title';const closeBtn=U.button('',()=>d.close(),false,'x');closeBtn.className='btn-icon btn-ghost';closeBtn.setAttribute('aria-label','Close dialog');closeBtn.title='Close (Esc)';h.append(heading,closeBtn);d.append(h);d.addEventListener('close',()=>{if(d.isConnected&&d.returnValue!=='reset')back(returnId,returnFixture,focusId);});window.prototypeDialogReturn={id:returnId,focus:focusId};const review=el('div','','dialog-review-control'),id=location.hash.slice(1).split('/')[0];select(review,'dialog-scenario','Prototype scenario',screens[id].scenarios,location.hash.split('/')[1]||'normal',v=>go(id,v));d.append(review);root.append(d);d.showModal();return d;};
const isRemoved=f=>['removed','undo-error','undo-expired'].includes(f);
const day=f=>isRemoved(f)?F.removed[state.dayKey][state.selected.id]:F.days[f]||F.days[state.dayKey];
const start=r=>r.date+', '+r.time+' | '+r.zone+' (UTC'+r.offset+')';
function entryForm(root,fixture='normal',inline=false){
 const U=window.prototypeUI;
 const issueMode=['from-issue','issue-error'].includes(fixture),handoff=window.prototypeIssueEntry;
 const edit=['edit','edit-error'].includes(fixture),source=state.selected,mode=edit?'edit':['midnight','dst'].includes(fixture)?fixture:'normal',clock=edit?source:F.days[mode].clock;
 const key=issueMode?'issue|'+handoff.account+'|'+handoff.issue.key:edit?['edit',source.id,source.date,source.zone,source.offset].join('|'):mode;
 const d=state.drafts[key] ||= {duration:edit?source.duration:'45m',date:clock.date,time:clock.time,zone:clock.zone,offset:clock.offset,project:edit?source.projectId:'unassigned',task:edit?source.taskId:'none',description:edit?source.title:issueMode?handoff.description:''};
 const form=el('form','','flow-form entry-editor');form.noValidate=true;form.addEventListener('submit',e=>{e.preventDefault();go('UI-006',issueMode?'saved-issue':edit?'edited':'saved');});root.append(form);if(issueMode)form.append(el('p','Unpublished destination: '+handoff.context+'. Save locally only.','help'));
 const pair=el('div','','field-pair');const duration=field(pair,'entry-duration','Duration',fixture==='validation'?'':d.duration,v=>d.duration=v);field(pair,'entry-date','Date',d.date,v=>d.date=v,'date');form.append(pair);
 const presets=el('div','','chip-group duration-presets');presets.setAttribute('aria-label','Quick duration presets');
 for(const val of ['15m','30m','1h','2h']){const c=btn(val,()=>{d.duration=val;duration.value=val;duration.focus();});c.className='chip';presets.append(c);}
 form.append(presets);
 const when=el('div','','field-pair');field(when,'entry-time','Start time',d.time,v=>d.time=v,'time');select(when,'entry-zone','Time zone',[['Asia/Colombo','Asia/Colombo (UTC+05:30)'],['America/New_York','America/New_York (offset reviewed below)']],d.zone,v=>d.zone=v);form.append(when);
 if(clock.zone==='America/New_York')form.append(el('p','Prepared source instant: '+clock.date+', '+clock.time+' UTC'+clock.offset+'. The repeated hour keeps this explicit offset.','help'));
 const refs=el('div','','field-pair');const project=select(refs,'entry-project','Local project',[['unassigned','Unassigned'],['atlas','Atlas'],['personal','Personal work']],d.project,v=>d.project=v);const task=select(refs,'entry-task','Task (optional)',[['none','No task'],['planning','Planning'],['design','Design']],d.task,v=>d.task=v);form.append(refs);
 const updateTasks=()=>{const options=d.project==='atlas'?[['none','No task'],['planning','Planning'],['design','Design']]:[['none','No task']];task.replaceChildren();for(const [v,t] of options){const o=el('option',t);o.value=v;task.append(o);}task.value=d.task;task.disabled=d.project!=='atlas';};project.addEventListener('change',()=>{d.task='none';updateTasks();});updateTasks();
 const descInput=field(form,'entry-description','Description',d.description,v=>d.description=v,'textarea');
 if(fixture==='validation'){duration.setAttribute('aria-invalid','true');duration.setAttribute('aria-describedby','duration-error');const err=el('p','Enter a positive duration, for example 45m.','error-text');err.id='duration-error';err.setAttribute('role','alert');form.append(err);}
 if(fixture==='error'||fixture==='edit-error'||fixture==='issue-error')note(form,'The local save did not finish. Your draft is retained. Try again when storage is available.',true);
 if(fixture==='unsaved')note(form,'Your draft stays here when you navigate. It has not been saved or published.');
 const save=el('button','','primary');save.type='submit';save.disabled=fixture==='saving';save.append(U.icon('check',14),document.createTextNode(fixture==='saving'?'Saving locally...':edit?'Save local changes':'Save locally'));
 const secondary=inline?U.button('Clear',()=>{d.duration='';d.description='';duration.value='';descInput.value='';duration.focus();},false,'x'):issueMode?jump('Cancel','UI-022'):jump('Cancel','UI-005',edit?state.dayReturn:'normal');
 form.append(actions(save,secondary),el('p','Saves locally only — never publishes to Jira.','help'));
 if(fixture==='saving')form.append(actions(jump('Show saved sample','UI-006','saved'),jump('Show save failure','UI-006','error')));
}
function today(root,fixture='normal'){
 const U=window.prototypeUI,data=day(fixture);
 if(fixture==='offline')note(root,'Offline. Local entry is available; no Jira history has been loaded.');
 if(fixture==='error')note(root,'Saved entries could not be loaded. Your new draft remains available.',true);
 const grid=el('div','','daily-grid'),quick=el('section','','quick-entry-pane');quick.append(el('h3','Quick Entry'));entryForm(quick,['midnight','dst'].includes(fixture)?fixture:'normal',true);
 const saved=el('section','','saved-region');saved.setAttribute('aria-label','Saved daily entries');
 const heading=el('div','','entry-heading today-subhead');
 const leftHead=el('div');leftHead.append(el('h3','Saved entries'),el('p',data.clock.caption,'help'));
 heading.append(leftHead,el('span',fixture==='error'?'Unavailable':fixture==='empty'?'0 min':data.total,'entry-total'));
 saved.append(heading);
 const filter=el('input','','entry-filter');filter.type='search';filter.setAttribute('aria-label','Filter saved entries');filter.placeholder='Filter saved entries…';filter.value=fixture==='no-results'?'No matching sample':'';saved.append(filter);const list=el('div','','today-entry-list');saved.append(list);
 const visible=['empty','error'].includes(fixture)?[]:data.rows;
 const choose=(row,trigger)=>{state.selected=row;state.dayKey=F.days[fixture]?fixture:state.dayKey;state.dayReturn=fixture;state.trigger=trigger;};
 function renderRows(){list.replaceChildren();const found=visible.filter(r=>(r.title+' '+r.project).toLowerCase().includes(filter.value.toLowerCase()));if(!found.length){note(list,fixture==='error'?'The saved list is unavailable. Retry does not discard Quick Entry.':fixture==='empty'?'No saved entries yet. Save local work to start your day.':'No entries match this filter.');return;}
 for(const row of found){
   const isBound=fixture==='bound'&&row.id===state.boundId;
   const card=el('article','','wl-entry');
   const r1=el('div','','wl-row1');
   r1.append(el('span',isBound?F.accounts[state.boundConnection].name+' / EX-42':'Local only','local-tag'),el('div',fixture==='long'&&row.id==='a'?'Review the complete local workspace and handoff documentation with a deliberately long description that remains readable in the narrow window':row.title,'wl-title'),el('span',row.duration,'wl-dur'));
   const r2=el('div','','wl-row2');
   r2.append(el('span',row.project+' · '+row.time+' · '+row.zone+' (UTC'+row.offset+')','wl-desc'));
   const playBtn=U.button('',()=>window.prototypeLaunchLocalTimer?.(row.project),false,'play');
   playBtn.className='btn-icon';playBtn.setAttribute('aria-label','Start timer for '+row.project);playBtn.title='Start timer for '+row.project;
   const detail=U.button(isBound?'Destination':'Bind Jira',()=>{choose(row,'saved-entry-'+row.id);go('UI-007',isBound?'bound':'normal');},false,'send');detail.id='saved-entry-'+row.id;
   const edit=U.button('Edit',()=>{choose(row,'edit-entry-'+row.id);go('UI-006','edit');},false,'edit');edit.id='edit-entry-'+row.id;
   const remove=U.button('Remove',()=>{choose(row,'remove-entry-'+row.id);go('UI-010');},false,'trash');remove.id='remove-entry-'+row.id;remove.className='btn-danger';
   r2.append(actions(playBtn,detail,edit,remove));
   card.append(r1,r2);
   list.append(card);
 }}
 filter.addEventListener('input',renderRows);renderRows();
 if(isRemoved(fixture)){note(saved,fixture==='removed'?'Local draft removed. Undo is available in this feedback sample.':fixture==='undo-error'?'Restore failed; the draft is still removed. Review before recreating.':'Undo expired. The draft remains removed.');if(fixture!=='undo-expired'){const undo=U.link('Undo local removal','UI-010',fixture==='undo-error'?'undo-error':'undo-restored','refresh');undo.id='undo-removal';saved.append(undo);}}
 if(fixture==='saved')note(saved,'Sample saved locally. No Jira request was made.');
 grid.append(quick,saved);root.append(grid);
}
screens['UI-005']={layoutReviewed:true,status:f=>f==='bound'?'Local workspace | sample Jira destination, not published':'Local workspace | no Jira history loaded',scenarios:[['normal','Populated local day'],['bound','Unpublished destination snapshot'],['empty','No saved entries'],['offline','Offline local work'],['error','Saved-list failure'],['no-results','No matching entries'],['long','Long description'],['midnight','Midnight/year boundary'],['dst','DST repeated-hour snapshot'],['saved','Saved-result snapshot'],['removed','Removal/Undo snapshot'],['undo-expired','Removal remains after expiry'],['undo-error','Removal remains after restore failure']],render:today};
screens['UI-006']={layoutReviewed:true,scenarios:[['normal','New entry'],['from-issue','Selected issue entry'],['issue-error','Issue entry save failed'],['saved-issue','Issue entry saved locally'],['edit','Edit original local start'],['edit-error','Edit save failed'],['edited','Local changes saved'],['validation','Duration required'],['saving','Saving locally'],['error','Save failed'],['saved','Saved locally'],['unsaved','Retained draft'],['midnight','Midnight entry'],['dst','Repeated-hour entry']],render(root,fixture){if(['from-issue','issue-error','saved-issue'].includes(fixture)&&!window.prototypeIssueEntry)window.prototypeIssueEntry={account:'work',issue:{key:'EX-42'},description:'Review the worklog interface',context:'Work Jira | work@example.invalid | team-a.example.invalid | EX-42'};const p=el('section','','flow-panel');p.append(el('h2',fixture.startsWith('edit')?'Edit local entry':'Quick Entry'),el('p',fixture.startsWith('edit')?start(state.selected):(F.days[fixture]||F.days.normal).clock.caption,'sample-clock'));root.append(p);if(fixture==='saved-issue'){note(p,'Prepared local draft saved for '+window.prototypeIssueEntry.context+'. Nothing was published.');p.append(jump('Return to selected issue','UI-022'));return;}if(fixture==='saved'||fixture==='edited'){note(p,fixture==='edited'?'Sample local changes saved. The original entry is retained; no new entry was added. No disk or provider operation occurred.':'Sample saved locally. Nothing was written to disk or published.');p.append(jump('Return to Today','UI-005',fixture==='edited'?state.dayReturn:'saved'));return;}entryForm(p,fixture);}};
screens['UI-007']={layoutReviewed:true,status:f=>f==='no-connections'?'Local workspace | no connected accounts':'Local workspace | two sample Jira accounts',scenarios:[['normal','Saved unbound draft'],['bound','One Jira destination'],['no-connections','No connected accounts'],['error','Binding failed'],['unbind','Remove destination'],['unbound','Destination removed']],render(root,fixture){
 const returnFixture=['bound','unbind'].includes(fixture)?'bound':fixture==='unbound'?state.dayKey:state.dayReturn;
 today(root,returnFixture);const d=modal(root,'Saved local draft','UI-005',state.trigger,returnFixture);d.append(el('p','Unpublished local work. Changing its destination never publishes it.'));const dl=el('dl','','detail-list');for(const [k,v] of [['Description',state.selected.title],['Start',start(state.selected)],['Duration',state.selected.duration],['Project',state.selected.project]])dl.append(el('dt',k),el('dd',v));d.append(dl);
 if(fixture==='no-connections'){note(d,'No service accounts are connected. This entry remains local and usable.');d.append(jump('Review Connections','UI-017'));return;}
 if(fixture==='unbind'){
 const U=window.prototypeUI;
 // Override the generic dialog return: abandoning this confirmation keeps the existing destination.
 d.addEventListener('close',()=>{if(d.isConnected&&d.returnValue!=='reset')back('UI-007','bound','remove-destination');});
 note(d,'Remove this draft destination? Local content and its project remain. No Jira worklog is deleted.');const rem=U.link('Remove destination locally','UI-007','unbound','trash');rem.className='btn-danger';d.append(actions(rem,btn('Cancel',()=>back('UI-007','bound','remove-destination'))));return;}
 if(fixture==='unbound'){note(d,'Destination removed in this sample. The draft is local only.');d.append(jump('Return to Today','UI-005',state.dayKey));return;}
 if(fixture==='bound'){const U=window.prototypeUI,account=F.accounts[state.boundConnection];note(d,'Unpublished destination: '+account.name+' | '+account.email+' | '+account.site+' | EX-42.');const remove=U.link('Remove destination','UI-007','unbind','trash');remove.id='remove-destination';remove.className='btn-danger';d.append(actions(U.link('Review in Pending','UI-034','normal','send'),remove,jump('Return to Today','UI-005','bound')));return;}
 const U=window.prototypeUI,fs=el('fieldset');fs.append(el('legend','One destination'));const form=el('div','','flow-form');select(form,'binding-account','Jira account',Object.entries(F.accounts).map(([id,a])=>[id,a.name+' | '+a.email+' | '+a.site]),state.connection,v=>state.connection=v);select(form,'binding-issue','Issue',[['EX-42','EX-42 | Review the worklog interface']],'EX-42',()=>{});fs.append(form);d.append(fs,el('p','The same issue key can exist in both accounts. Account and site are part of the destination.','help'));if(fixture==='error')note(d,'The sample destination could not be saved. The local draft and its previous destination remain.',true);d.append(actions(U.button('Save destination locally',()=>{state.boundConnection=state.connection;state.boundId=state.selected.id;go('UI-007','bound');},true,'check'),btn('Cancel',()=>d.close())));
}};
function projects(root,fixture='normal'){
 const U=window.prototypeUI;
 const isArchivedView=['archived','personal-archived','website-archived'].includes(fixture);
 const data=fixture==='empty'?[]:F.projects[fixture]||F.projects.normal;
 const activeCount=fixture==='empty'?0:(F.projects.normal?.length||0);
 const archivedCount=fixture==='empty'?0:(F.projects.archived?.length||0);

 // Compact desktop toolbar: Active (N)/Archived (N) chips + search + primary + New project
 const toolbar=el('div','','projects-toolbar');
 const chips=el('div','','chip-group');chips.setAttribute('aria-label','Project status filter');
 const active=jump('Active ('+activeCount+')','UI-008');active.className='chip'+(!isArchivedView?' active':'');active.setAttribute('aria-pressed',String(!isArchivedView));
 const archived=jump('Archived ('+archivedCount+')','UI-008','archived');archived.className='chip'+(isArchivedView?' active':'');archived.setAttribute('aria-pressed',String(isArchivedView));
 chips.append(active,archived);

 const filter=el('input','','projects-search');filter.type='search';filter.setAttribute('aria-label','Filter local projects and tasks');filter.placeholder='Filter projects and tasks…';filter.value=fixture==='no-results'?'No matching sample':'';

 const create=U.button('New project',()=>{state.projectReturn=fixture;state.projectTrigger='create-project';go('UI-009');},true,'plus');create.id='create-project';
 toolbar.append(chips,filter,create);
 root.append(toolbar,el('p','Organize local work independently of Jira. Tasks are optional; archiving preserves all existing worklog links.','summary-scope-bar'));

 if(fixture==='error'){note(root,'Local projects could not be loaded. Existing worklog relationships are retained.',true);root.append(jump('Retry sample','UI-008'));return;}

 const list=el('div','','local-proj-list');root.append(list);
 const context=(p,t,trigger)=>{state.project=p;state.task=t||p.tasks[0]||{id:'new',name:'Review layout'};state.projectReturn=fixture;state.projectTrigger=trigger;};
 const quickLogFor=(p,t)=>{
   const d=state.drafts.normal ||= {duration:'45m',date:F.days.normal.clock.date,time:F.days.normal.clock.time,zone:F.days.normal.clock.zone,offset:F.days.normal.clock.offset,project:'unassigned',task:'none',description:''};
   d.project=['atlas','personal'].includes(p.id)?p.id:'unassigned';
   d.task=t&&['planning','design'].includes(t.id)?t.id:'none';
   go('UI-006','normal');
 };
 function paint(){
   list.replaceChildren();
   const found=data.filter(p=>(p.name+' '+p.tasks.map(t=>t.name).join(' ')).toLowerCase().includes(filter.value.toLowerCase()));
   if(!found.length){
     note(list,fixture==='empty'?'No local projects yet. You can keep logging unassigned work or create a project above.':'No projects or tasks match this filter.');
     return;
   }
   for(const p of found){
     const collapsed=Boolean(state.collapsedProjects[p.id]);
     const card=el('section','','local-proj-card'+(p.archived?' is-archived':''));
     const head=el('div','','local-proj-head');
     const toggle=U.button('',()=>{state.collapsedProjects[p.id]=!collapsed;paint();});
     toggle.className='local-proj-toggle btn-ghost';
     toggle.setAttribute('aria-expanded',String(!collapsed));
     toggle.append(el('span',collapsed?'▸':'▾','proj-caret'),U.icon('folder',15),el('h3',p.name),el('span',p.archived?'Archived':'Active','local-tag'),el('span',p.tasks.length?p.tasks.length+(p.tasks.length===1?' task':' tasks'):'No tasks','help'));
     const control=(label,kind,task,ico='')=>{const b=U.button(label,()=>{context(p,task,b.id);go('UI-009',kind);},false,ico);b.id=(task?'task-'+task.id:'project-'+p.id)+'-'+kind;return b;};
     const tools=el('div','','actions');
     if(!p.archived){
       const startProj=U.button('',()=>window.prototypeLaunchLocalTimer?.(p.name),false,'play');
       startProj.className='btn-icon';startProj.setAttribute('aria-label','Start timer for '+p.name);startProj.title='Start timer for '+p.name;
       const logProj=U.button('Log',()=>quickLogFor(p,null),false,'plus');logProj.title='Log work for '+p.name;
       tools.append(startProj,logProj,control('Add task','task',null,'plus'));
     }
     tools.append(control('Edit','edit',null,'edit'),control(p.archived?'Unarchive':'Archive',p.archived?'unarchive':'archive',null,p.archived?'upload':'layers'));
     head.append(toggle,tools);
     card.append(head);

     if(!collapsed){
       const body=el('div','','local-task-list');
       if(p.tasks.length){
         for(const t of p.tasks){
           const row=el('div','','local-task-row');
           const left=el('div','','local-task-name');
           left.append(el('span','','gh-dot '+(t.archived?'s-todo':'s-done')),el('span',t.name),el('span',t.archived?'Archived':'Active','local-tag'));
           row.append(left);
           if(!p.archived){
             const tAct=el('div','','actions');
             if(!t.archived){
               const startTask=U.button('',()=>window.prototypeLaunchLocalTimer?.(p.name,t.name),false,'play');
               startTask.className='btn-icon';startTask.setAttribute('aria-label','Start timer for '+p.name+' / '+t.name);startTask.title='Start timer for '+p.name+' / '+t.name;
               const logTask=U.button('Log',()=>quickLogFor(p,t),false,'plus');logTask.title='Log work for '+p.name+' / '+t.name;
               tAct.append(startTask,logTask);
             }
             tAct.append(control('Edit','task-edit',t,'edit'),control(t.archived?'Unarchive':'Archive',t.archived?'task-unarchive':'task-archive',t,t.archived?'upload':'layers'));
             row.append(tAct);
           }
           body.append(row);
         }
       }else{
         body.append(el('p','No optional tasks — worklogs can be logged directly to '+p.name+'.','local-task-empty'));
       }
       card.append(body);
     }
     list.append(card);
   }
 }
 filter.addEventListener('input',paint);paint();
}
screens['UI-008']={layoutReviewed:true,scenarios:[['normal','Active projects'],['archived','Archived projects'],['personal-archived','Personal work archived'],['website-archived','Website refresh archived'],['empty','No projects'],['error','Load failed'],['no-results','No results'],['saved','Created-project result'],['research-active','Unarchived Research result'],['planning-archived','Planning task archived'],['design-archived','Design task archived']],render:projects};
screens['UI-009']={layoutReviewed:true,scenarios:[['normal','Create project'],['edit','Rename project'],['task','Create optional task'],['task-edit','Edit task'],['task-archive','Archive task'],['task-unarchive','Unarchive task'],['archive','Archive project'],['unarchive','Unarchive project'],['error','Project save failed'],['task-error','Task save failed'],['saved','Project/task saved']],render(root,fixture){
 const U=window.prototypeUI,task=fixture.startsWith('task'),archive=fixture.includes('archive'),unarchive=fixture.includes('unarchive');
 const background=state.projectReturn;projects(root,background);
 const title=archive?(unarchive?'Unarchive ':'Archive ')+(task?'task':'project'):task?(fixture==='task-edit'?'Edit task':'Create optional task'):fixture==='edit'?'Edit project':'Create project';
 const result=task?(unarchive?'normal':state.task.id+'-archived'):unarchive?(state.project.id==='research'?'research-active':state.project.id==='website'?'saved':'normal'):state.project.id==='atlas'?'archived':state.project.id+'-archived';
 const d=modal(root,title,'UI-008',state.projectTrigger,fixture==='saved'?state.projectResult:background);
 if(fixture==='saved'){note(d,'Prepared project/task result. No provider or disk operation occurred.');d.append(jump('View project result','UI-008',state.projectResult));return;}
 if(archive){
   const targetLabel=task?state.task.name+' in '+state.project.name:state.project.name;
   note(d,(unarchive?'Make ':'Archive ')+targetLabel+(unarchive?' available for new work again?':'? It stops appearing for new work, while all existing entries remain intact.'));
   if(!unarchive)d.append(el('p','2 existing local worklogs stay linked to '+targetLabel+' and remain visible in Today and Summary.','help'));
   d.append(actions(U.link(unarchive?'Unarchive locally':'Archive locally','UI-008',result,unarchive?'upload':'layers'),btn('Cancel',()=>d.close())));
   return;
 }
 const form=el('form','','flow-form');form.noValidate=true;form.addEventListener('submit',e=>{e.preventDefault();state.projectResult=fixture==='normal'||fixture==='error'?'saved':state.projectReturn;go('UI-009','saved');});
 const value=fixture==='edit'?state.project.name:fixture==='task-edit'?state.task.name:task?state.taskName:state.projectName;
 const inp=field(form,'project-label',task?'Task name':'Project name',value,v=>{if(task)state.taskName=v;else state.projectName=v;});
 inp.placeholder=task?'e.g. API design':'e.g. Client delivery';
 if(task)form.append(el('p','Local project: '+state.project.name+'. Tasks are optional and remain local.','help'));
 if(fixture==='error'||fixture==='task-error')note(form,'The local save failed. Your label and existing worklog relationships are retained.',true);
 const save=el('button','','primary');save.type='submit';save.append(U.icon('check',14),document.createTextNode('Save locally'));
 form.append(actions(save,btn('Cancel',()=>d.close())));d.append(form);
}};
screens['UI-010']={layoutReviewed:true,scenarios:[['normal','Confirm local removal'],['removing','Removing locally'],['error','Removal failed'],['removed','Removed; Undo available'],['undo-restored','Undo restored'],['undo-expired','Undo no longer available'],['undo-error','Undo failed']],render(root,fixture){
 const removed=isRemoved(fixture),returnFixture=removed?fixture:state.dayReturn;today(root,returnFixture);const d=modal(root,fixture.startsWith('undo-')?'Undo local removal':'Remove local draft','UI-005',removed?'undo-removal':state.trigger,returnFixture);
 if(fixture==='removed'){const U=window.prototypeUI;note(d,'Sample local draft '+state.selected.title+' removed. No remote worklog was touched. Undo is available only in this feedback state.');d.append(actions(U.link('Undo local removal','UI-010','undo-restored','refresh'),jump('Return to Today','UI-005','removed')));return;}
 if(fixture==='undo-restored'){note(d,'Sample local draft restored. No Jira request was made.');d.append(jump('Return to restored entry','UI-005',state.dayReturn));return;}
 if(fixture==='undo-expired'||fixture==='undo-error'){note(d,fixture==='undo-expired'?'Undo is no longer available in this sample. The draft remains removed; remote records remain untouched.':'The local restore failed. The draft remains removed. Check the saved list before creating another entry.',fixture==='undo-error');d.append(actions(jump('Review Today','UI-005',fixture),jump('Create local entry','UI-006')));return;}
 d.append(el('p','Remove the unpublished local draft '+state.selected.title+' ('+state.selected.duration+')? This affects this device only. A remote worklog will not be deleted.'));
 if(fixture==='error')note(d,'Removal failed in this sample. The local draft remains available.',true);
 if(fixture==='removing'){note(d,'Removing the sample locally...');const busy=btn('Removing...',()=>{});busy.disabled=true;d.append(busy,jump('Show removal result','UI-010','removed'));return;}
 const U=window.prototypeUI,remBtn=U.link('Remove local draft','UI-010','removed','trash');remBtn.className='btn-danger';
 d.append(actions(remBtn,btn('Cancel',()=>d.close())));
}};
})();

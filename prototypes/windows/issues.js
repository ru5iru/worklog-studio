/* JWD-144: account-scoped issue presentation (canonical jira-time-tracker FilterBar chips, status groups & rich IssueInspector) and native handoff storyboards. */
(() => {
'use strict';
const U=window.prototypeUI,{el,go,button:b,link,actions,note,field,select,panel,dialog,back}=U,F=window.prototypeIssueFixtures,S=window.prototypeScreens;
const initial=()=>({account:'work',issue:F.issues.work[0],origin:'UI-020',trigger:'issue-row-EX-42',filter:'',status:'all',sort:'updated',sortDir:'desc',statusOverrides:{},unknownTransitions:{},key:'EX-99',transition:'In review',quickDur:'',quickDate:'2026-12-30',quickNote:''});let state=initial();(window.prototypeResetters ||= []).push(()=>state=initial());
const statusKey=()=>state.account+'|'+state.issue.key;
const issueStatus=i=>state.unknownTransitions[state.account+'|'+i.key]?'Unknown (refresh needed)':state.statusOverrides[state.account+'|'+i.key]||i.status;
const lookupResult=()=>{const maps={work:{'EX-42':F.issues.work[0],'EX-58':F.issues.work[1],'EX-99':F.lookup.work},personal:{'EX-42':F.issues.personal[0],'PN-7':F.issues.personal[1],'EX-99':F.lookup.personal}};return maps[state.account][state.key];};
const account=()=>F.accounts[state.account],context=()=>account().label+' | '+account().email+' | '+account().site+' | '+state.issue.key;
const pick=(issue,origin,trigger)=>{state.issue=issue;state.origin=origin;state.trigger=trigger;};
window.prototypeIssuePresentation={get:()=>({account:state.account,issue:state.issue,context:context()}),returnToInspector:()=>go('UI-022')};

function assigned(root,f='normal'){
 const base=f==='empty'?[]:f==='incomplete'?[F.issues[state.account][0]]:F.issues[state.account];
 const counts={all:base.length,inprog:base.filter(i=>issueStatus(i)==='In progress').length,todo:base.filter(i=>issueStatus(i)==='To do').length,done:base.filter(i=>issueStatus(i)==='Done').length};

 // Canonical FilterBar: status chips + search + account + sort/dir + Bulk log + Refresh + Find by key
 const toolbar=el('div','','issues-filter-bar');
 const chips=el('div','','chip-group');chips.setAttribute('aria-label','Status filter');
 for(const [val,lbl,cnt] of [['all','All',counts.all],['In progress','In Progress',counts.inprog],['To do','To Do',counts.todo],['Done','Done',counts.done]]){
   const c=b(lbl+' ('+cnt+')',()=>{state.status=val;paint();});
   c.className='chip'+(state.status===val?' active':'');
   c.setAttribute('aria-pressed',String(state.status===val));
   chips.append(c);
 }
 const rightTools=el('div','','summary-tools');
 rightTools.append(link('Bulk log','UI-033','normal','layers'),link('Find by key','UI-021','normal','search'),link('Refresh','UI-020','normal','refresh'));
 toolbar.append(chips,rightTools);
 root.append(toolbar);

 const controls=el('div','','issue-controls issue-controls-compact');
 select(controls,'issues-account','Jira account',Object.entries(F.accounts).map(([id,a])=>[id,a.label+' | '+a.email+' | '+a.site]),state.account,v=>{state.account=v;state.issue=F.issues[v][0];go('UI-020',state.account);});
 const search=field(controls,'issues-filter','Filter assigned issues',f==='no-results'?'No matching issue':state.filter,v=>{state.filter=v;paint();},'search');
 search.placeholder='Filter by key or title…';
 const sortGroup=el('div','','flow-field sort-inline-field');
 const sortLbl=el('label','Sort');sortLbl.htmlFor='issues-sort';
 const sortRow=el('div','','sort-inline-wrap');
 const sortSel=el('select');sortSel.id='issues-sort';
 for(const [v,t] of [['updated','Last updated'],['title','Title']]){const o=el('option',t);o.value=v;sortSel.append(o);}
 sortSel.value=state.sort;sortSel.addEventListener('change',()=>{state.sort=sortSel.value;paint();});
 const dirBtn=b(state.sortDir==='desc'?'Desc ↓':'Asc ↑',()=>{state.sortDir=state.sortDir==='desc'?'asc':'desc';go('UI-020',f);});
 dirBtn.className='sort-dir-inline';dirBtn.title='Switch sort direction';
 sortRow.append(sortSel,dirBtn);sortGroup.append(sortLbl,sortRow);controls.append(sortGroup);
 root.append(controls);

 root.append(el('p',context().split(' | '+state.issue.key)[0]+' · Assigned to you. Direct lookups do not redefine this list.','summary-scope-bar'));
 if(['loading','error','offline'].includes(f)){note(root,f==='loading'?'Loading assigned issues for this account...':f==='offline'?'Offline. Assigned issues are unavailable in this prepared snapshot; local work remains available.':'Assigned issues could not be loaded. No empty or complete result is implied.',f==='error');root.append(link('Refresh sample','UI-020','normal','refresh'));return;}
 note(root,f==='incomplete'?'Incomplete: 1 of 2 prepared issues available. Refresh before relying on coverage.':'Complete sample query · last refreshed 30 Dec 2026, 10:15 Asia/Colombo.');
 const cols=el('div','','issue-column-head');cols.append(el('span','Issue / summary'),el('span','Status'),el('span','Due'),el('span','Logged'),el('span','Actions'));root.append(cols);
 const list=el('ul','','issue-list');root.append(list);
 function paint(){
   list.replaceChildren();
   let ordered=state.sort==='title'?[...base].sort((a,b)=>a.title.localeCompare(b.title)):[...base];
   if(state.sortDir==='asc')ordered.reverse();
   const found=ordered.filter(i=>(i.key+' '+i.title).toLowerCase().includes(search.value.toLowerCase())&&(state.status==='all'||issueStatus(i)===state.status));
   if(!found.length){list.append(el('li',f==='empty'?'No assigned issues in this complete sample.':'No matching assigned issues. Clear the filters to see the query.'));return;}
   for(const i of found){
     const item=el('li'),open=b('',()=>{pick(i,'UI-020',open.id);go('UI-022');});
     open.append(el('span',i.key,'key-badge'),el('span',' '+(f==='long'&&i.key==='EX-42'?'Review the complete local workspace and all of its account-qualified notes, worklogs, timer handoffs and recovery requirements':i.title)));
     open.id='issue-row-'+i.key;open.className='issue-open';open.setAttribute('aria-pressed',String(state.issue.key===i.key));
     const st=issueStatus(i),dotCls=st==='In progress'?'s-inprog':st==='Done'?'s-done':'s-todo';
     const statusCell=el('span','','issue-status-cell');statusCell.append(el('span','',`gh-dot ${dotCls}`),document.createTextNode(st));
     const rowActs=el('div','','issue-row-actions');
     const logBtn=b('',e=>{e.stopPropagation();pick(i,'UI-020',open.id);window.prototypeIssueEntry={...window.prototypeIssuePresentation.get(),description:i.title};go('UI-006','from-issue');},false,'plus');
     logBtn.className='btn-icon';logBtn.setAttribute('aria-label','Log work for '+i.key);logBtn.title='Log work for '+i.key;
     const timerBtn=b('',e=>{e.stopPropagation();window.prototypeLaunchIssueTimer?.(state.account,i.key);},false,'play');
     timerBtn.className='btn-icon issue-timer-btn';
     timerBtn.setAttribute('aria-label','Start timer for '+i.key);
     timerBtn.title='Start timer for '+i.key;
     rowActs.append(logBtn,timerBtn);
     item.append(open,statusCell,el('span',i.due,'issue-due-cell'),el('span',i.spent,'issue-spent-cell'),rowActs);
     list.append(item);
   }
 }
 paint();
}

S['UI-020']={layoutReviewed:true,status:()=>'Account-scoped Jira sample | no live connection',scenarios:[['normal','Complete assigned list'],['work','Work account'],['personal','Personal account'],['empty','Complete empty query'],['no-results','Filtered empty list'],['loading','Loading'],['error','Read failed'],['offline','Offline'],['long','Long issue title'],['incomplete','Incomplete query']],render(root,f){if(['work','personal'].includes(f)){state.account=f;state.issue=F.issues[f][0];}assigned(root,f);}};

S['UI-021']={layoutReviewed:true,scenarios:[['normal','Find by key'],['loading','Lookup pending'],['result','Found outside Assigned'],['not-found','Not found'],['error','Lookup failed'],['validation','Key required']],render(root,f){const p=panel(root,'Find issue by key',account().label+' | '+account().email+' | '+account().site);const form=el('form','','flow-form');form.noValidate=true;form.addEventListener('submit',e=>{e.preventDefault();go('UI-021',lookupResult()?'result':'not-found');});const key=field(form,'lookup-key','Issue key',f==='validation'?'':state.key,v=>state.key=v);key.placeholder='e.g. EX-99';if(f==='validation'){key.setAttribute('aria-invalid','true');note(form,'Enter an issue key, for example EX-99.',true);}const submit=el('button','','primary');submit.type='submit';submit.disabled=f==='loading';submit.append(U.icon('search',14),document.createTextNode(f==='loading'?'Finding...':'Find sample issue'));form.append(actions(submit));p.append(form);
 if(f==='result'){const found=lookupResult()||F.lookup[state.account];note(p,'Prepared lookup result: '+found.key+' | '+found.title+'. Assigned membership is unchanged.');const open=b('Open found issue',()=>{pick(found,'UI-021','lookup-open');go('UI-022');},true,'external');open.id='lookup-open';p.append(open);}if(f==='not-found'||f==='error')note(p,f==='not-found'?'No accessible issue in this sample. Verify the key and selected account.':'Lookup failed. Assigned membership and the typed key remain unchanged.',f==='error');}};

function inspectorContent(p,f,showClose=false){
 // Canonical IssueInspector layout: Identity header (+ close ×) + Details KV + inline Quick Log + Recent Worklogs
 const head=el('div','','insp-h');
 const ident=el('div','','inspector-identity');
 const external=link('Open in Jira','UI-022','open-jira','external');external.id='inspector-external';
 ident.append(el('span',state.issue.key,'key-badge'),el('span',account().label,'help'),external);
 if(showClose){
   const closeBtn=b('',()=>back(state.origin,state.origin==='UI-021'?'result':'normal',state.trigger),false,'x');
   closeBtn.className='btn-icon btn-ghost';closeBtn.setAttribute('aria-label','Close inspector');closeBtn.title='Close inspector';
   ident.append(closeBtn);
 }
 head.append(ident,el('h2',state.issue.title));
 p.append(head);

 const secDetails=el('section','','insp-sec');
 secDetails.append(el('h3','Details'));
 const dl=el('dl','','detail-list');
 const transition=link(issueStatus(state.issue),'UI-024');transition.id='inspector-transition';
 const history=link(state.issue.spent,'UI-023');history.id='inspector-history';
 const dtSt=el('dt','Status'),ddSt=el('dd');ddSt.append(transition);
 const dtSp=el('dt','Logged'),ddSp=el('dd');ddSp.append(history);
 dl.append(dtSt,ddSt,el('dt','Priority'),el('dd',state.issue.priority),el('dt','Due'),el('dd',state.issue.due),dtSp,ddSp,el('dt','Estimate'),el('dd',state.issue.estimate),el('dt','Remaining'),el('dd',state.issue.remaining));
 secDetails.append(dl);
 p.append(secDetails);

 const secLog=el('section','','insp-sec');
 secLog.append(el('h3','Quick log (local draft)'));
 const pair=el('div','','field-pair');
 const dur=field(pair,'insp-quick-dur','Duration',state.quickDur,v=>{state.quickDur=v;});dur.placeholder='1h 30m';
 field(pair,'insp-quick-date','Date',state.quickDate,v=>{state.quickDate=v;},'date');
 secLog.append(pair);
 const presets=el('div','','chip-group duration-presets');presets.setAttribute('aria-label','Quick duration presets');
 for(const val of ['15m','30m','1h']){const c=b(val,()=>{state.quickDur=val;dur.value=val;dur.focus();});c.className='chip';presets.append(c);}
 secLog.append(presets);
 const desc=field(secLog,'insp-quick-note','Description',state.quickNote,v=>{state.quickNote=v;},'textarea');desc.rows=2;desc.placeholder='What did you work on?';
 const log=b('Log locally',()=>{window.prototypeIssueEntry={...window.prototypeIssuePresentation.get(),description:state.quickNote||state.issue.title};go('UI-006','from-issue');},true,'check');log.id='inspector-log';
 const start=b('Start timer',()=>{window.prototypeLaunchIssueTimer?.(state.account,state.issue.key);},false,'play');start.id='inspector-timer';
 const notes=link('Notes','UI-025','normal','notebook');notes.id='inspector-notes';
 secLog.append(actions(log,start,notes));
 p.append(secLog);

 const secRecent=el('section','','insp-sec');
 secRecent.append(el('h3','Recent worklogs ('+F.worklogs.length+')'));
 for(const r of F.worklogs.slice(0,2)){
   const row=el('div','','insp-wl');
   const left=el('div');left.append(el('div',r.start,'help'),el('p',r.description));
   row.append(left,el('strong',r.duration,'mono-cell'));
   secRecent.append(row);
 }
 secRecent.append(link('All worklogs & estimates','UI-023','normal','clock'));
 p.append(secRecent);

 if(f==='unavailable'){for(const control of p.querySelectorAll('button')){if(control.id!=='inspector-notes'&&control.getAttribute('aria-label')!=='Close inspector')control.disabled=true;}note(p,'This issue is no longer accessible in the sample. Local notes remain; provider actions are unavailable.',true);}
}

const wide=matchMedia('(min-width:1100px)');wide.addEventListener('change',()=>{if(location.hash.slice(1).split('/')[0]==='UI-022'&&['normal','unavailable'].includes(location.hash.split('/')[1]||'normal'))window.dispatchEvent(new Event('hashchange'));});

S['UI-022']={layoutReviewed:true,scenarios:[['normal','Selected issue inspector'],['unavailable','Issue unavailable'],['open-jira','System browser handoff'],['opened','Handoff requested'],['destination-unavailable','Destination unavailable'],['invalid-url','Destination rejected'],['cancelled','Handoff cancelled'],['launch-error','Browser launch failed']],render(root,f){
 if(['open-jira','opened','destination-unavailable','invalid-url','cancelled','launch-error'].includes(f)){const d=dialog(root,'Open in Jira',()=>back('UI-022','normal','inspector-external'));d.append(el('p',context()));if(f==='opened'){note(d,'Prepared Windows handoff request completed. This HTML prototype opened no external page.');d.append(link('Return to issue','UI-022'));return;}if(f==='destination-unavailable'){note(d,'The selected account has no available trusted destination in this snapshot. No browser handoff is offered.',true);return;}if(f==='invalid-url'){note(d,'Destination is invalid or outside the selected account site. No browser handoff is offered.',true);return;}if(f==='cancelled'){note(d,'System-browser handoff cancelled in this preview. No external page was opened.');d.append(link('Return to issue','UI-022'));return;}if(f==='launch-error'){note(d,'System browser could not be opened in this preview. Your issue selection remains.',true);d.append(link('Return to issue','UI-022'));return;}d.append(el('section','Windows system-browser proxy: https://'+account().site+'/browse/'+state.issue.key,'os-proxy'),el('p','The native app will validate the account-specific destination before requesting Windows to open it. This prototype performs no navigation.'));d.append(actions(link('Simulate handoff completion','UI-022','opened'),link('Cancel','UI-022')));return;}
 if(wide.matches){const grid=el('div','','issue-inspector-grid'),left=el('section'),right=el('aside','','inspector-panel');assigned(left);inspectorContent(right,f,true);grid.append(left,right);root.append(grid);}else{assigned(root);const d=dialog(root,'Issue details',()=>back(state.origin,state.origin==='UI-021'?'result':'normal',state.trigger));inspectorContent(d,f,false);}
}};

S['UI-023']={layoutReviewed:true,scenarios:[['normal','History not loaded'],['loading','On-demand read'],['loaded','Complete transient history'],['incomplete','Partial history'],['empty','No worklogs'],['offline','Offline'],['error','Read failed']],render(root,f){const p=panel(root,'Worklogs & estimates',context());p.append(el('p','Estimate '+state.issue.estimate+' · Jira-wide spent '+state.issue.spent+' · Remaining '+state.issue.remaining+'. These issue totals are separate from selected-period personal worklogs.','help'));
 if(f==='normal'){note(p,'History is not loaded. Fetch on demand; full history is kept only in bounded session memory.');p.append(actions(link('Load sample worklogs','UI-023','loaded','refresh'),link('Back to issue','UI-022')));return;}
 if(['loading','offline','error','empty'].includes(f)){note(p,f==='loading'?'Reading the requested history...':f==='offline'?'Offline. Requested history is unavailable; no zero total is implied.':f==='error'?'Worklog read failed; coverage is unavailable.':'Complete requested scope: no worklogs.',f==='error');p.append(actions(link('Refresh sample','UI-023','loaded','refresh'),link('Back to issue','UI-022')));return;}
 note(p,f==='incomplete'?'Incomplete requested history. Do not interpret the partial list as a complete total.':'Complete requested sample scope · refreshed 30 Dec 2026, 10:15 Asia/Colombo.');
 const list=el('div','','today-entry-list');
 for(const r of F.worklogs){
   const card=el('article','','wl-entry');
   const r1=el('div','','wl-row1');
   r1.append(el('div',r.description,'wl-title'),el('span',r.duration,'wl-dur'));
   const r2=el('div','','wl-row2');
   r2.append(el('span',r.author+' · '+r.start,'wl-desc'));
   if(r.editable)r2.append(actions(link('Stage edit','UI-030','normal','edit'),link('Duplicate','UI-031','normal','copy'),link('Split','UI-032','normal','split')));
   else r2.append(el('span','Read-only (other author)','local-tag'));
   card.append(r1,r2);list.append(card);
 }
 p.append(list,actions(link('Refresh sample','UI-023','loaded','refresh'),link('Back to issue','UI-022')));}};

S['UI-024']={layoutReviewed:true,scenarios:[['normal','Available transitions'],['confirm','Separate exact issue approval'],['unsupported','Unsupported'],['empty','No permitted transition'],['applying','Request pending'],['success','Confirmed transition'],['rejected','Known rejection'],['unknown','Outcome unknown'],['checked','Explicit latest-status read']],render(root,f){if(f==='unknown')state.unknownTransitions[statusKey()]=true;if(f==='checked'){state.unknownTransitions[statusKey()]=false;state.statusOverrides[statusKey()]=state.transition;}if(f==='success')state.statusOverrides[state.account+'|'+state.issue.key]=state.transition;const d=dialog(root,'Change issue status',()=>back('UI-022','normal','inspector-transition'));d.append(el('p',context()));if(f==='checked'){note(d,'Explicit prepared read returned '+state.transition+'. The status is now known; this check sent no transition.');d.append(link('Return to issue','UI-022'));return;}if(state.unknownTransitions[statusKey()]&&['normal','confirm','applying'].includes(f)){note(d,'The previous transition outcome is still unknown. Read the latest issue status before reviewing a new attempt.');d.append(link('Check latest sample status','UI-024','checked'));return;}if(['unsupported','empty','success','rejected','unknown'].includes(f)){note(d,{unsupported:'Transitions are unsupported for this sample connection.',empty:'No transitions are available for the current issue.',success:'Prepared confirmation: the issue is now '+state.transition+'. No worklog was published.',rejected:'The transition was rejected in this sample. The previous status remains.',unknown:'The transition response was lost. Status is unknown; refresh to check before any explicit retry. No automatic resend.'}[f],f==='rejected');if(f==='unknown')d.append(link('Check latest sample status','UI-024','checked'));d.append(link('Return to issue','UI-022'));return;}if(f==='normal'){select(d,'issue-transition','Transition',[['In review','In review'],['Done','Done']],state.transition,v=>state.transition=v);d.append(link('Review issue transition','UI-024','confirm'));return;}note(d,'Separate issue action: '+state.issue.status+' → '+state.transition+'. This changes the remote issue status, not a worklog. Confirm this account and issue only.');const confirm=link(f==='applying'?'Applying...':'Confirm this issue transition','UI-024','success');confirm.disabled=f==='applying';d.append(actions(confirm,link('Cancel','UI-022')));}};
})();

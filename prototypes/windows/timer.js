/* JWD-142: one synthetic session, prepared values; no clock, native or storage APIs. */
(() => {
'use strict';
const {el,go,button:b,link,actions,note,field,select,panel,dialog,back}=window.prototypeUI,S=window.prototypeScreens;
const contexts={local:'Atlas / Planning',issue:'Work Jira | team-a.example.invalid | EX-42',personal42:'Personal Jira | personal@example.invalid | team-b.example.invalid | EX-42',personal99:'Personal Jira | personal@example.invalid | team-b.example.invalid | EX-99',personal7:'Personal Jira | personal@example.invalid | team-b.example.invalid | PN-7',work99:'Work Jira | work@example.invalid | team-a.example.invalid | EX-99',next:'Work Jira | team-a.example.invalid | EX-58',long:'Work Jira | team-a.example.invalid | EX-42 | Review the complete local workspace and handoff documentation'};
const initial=()=>({phase:'running',fresh:false,context:'local',reviewPhase:'running',purpose:'save',nextContext:'next',duration:'45m',description:'Plan the worklog review',noteText:'Remember to review the local workspace.',notesResolved:false,noteDirty:false,noteDecision:'',sleepResolved:true,sleepChoice:'',floating:true});
let state=initial();(window.prototypeResetters ||= []).push(()=>state=initial());
const begin=()=>{state.phase='running';state.fresh=true;state.duration='0m';state.description='';state.sleepChoice='';};
const complete=()=>{if(state.purpose==='quit'){state.phase='idle';go('UI-016','quit-saved');}else if(state.purpose==='switch'){begin();state.context=state.nextContext;go('UI-012','switched');}else{state.phase='idle';go('UI-012','saved');}};
const review=purpose=>{state.reviewPhase=state.phase;state.purpose=purpose;go('UI-012',purpose==='save'?'normal':purpose);};
const cancelReview=()=>{state.phase=state.reviewPhase;back('UI-011','normal','timer-review');};
const elapsed=f=>f==='long-hours'?'124:23:42':f==='day-hours'?'27:05:12':state.fresh?'00:00:00':state.sleepChoice==='included'?'01:05:00':'00:45:00';
window.prototypeTimerReading=()=>({phase:state.phase,elapsed:elapsed(),context:contexts[state.context]});
function timer(root,fixture='normal'){
 if(['idle','running','paused'].includes(fixture))state.phase=fixture;
 if(fixture==='issue')state.context='issue';if(fixture==='long')state.context='long';
 if(state.phase==='idle'&&state.context==='long')state.context='issue';
 const p=panel(root,'Timer','One local session. Saving here does not publish a worklog.');
 if(fixture==='error')note(p,'The timer command failed. The previous session remains available.',true);
 p.append(el('p',contexts[state.context],'timer-context'));
 if(state.phase==='idle'){note(p,'No active timer. Start with local work or an optional issue destination.');select(p,'timer-start-context','Start context',Object.entries(contexts).filter(([id])=>id!=='long'),state.context,v=>state.context=v);p.append(b('Start timer',()=>{begin();go('UI-011','running');},true));}
 else {const row=el('div','','timer-main-value');row.append(el('strong',elapsed(),'timer-elapsed'),el('span',state.phase==='paused'?'Paused':'Running'));p.append(row);const toggle=b(state.phase==='paused'?'Resume':'Pause',()=>{state.phase=state.phase==='paused'?'running':'paused';go('UI-011',state.phase);},true),stop=b('Stop and review',()=>review('save'));stop.id='timer-review';p.append(actions(toggle,stop));const more=el('details');more.append(el('summary','More timer actions'),actions(b('Switch to EX-58',()=>{state.nextContext='next';review('switch');}),b('Discard session',()=>review('discard'))));p.append(more);}
 p.append(actions(link('Floating preview','UI-013'),...(state.sleepResolved?[]:[link('Review sleep interval','UI-014')]),link('Windows lifecycle preview','UI-015'),link('Quit preview','UI-016')));
}
S['UI-011']={layoutReviewed:true,scenarios:[['normal','Shared session'],['idle','No active session'],['running','Running'],['paused','Paused'],['issue','Account-qualified context'],['long','Long context'],['error','Command failure']],render:timer};
S['UI-012']={layoutReviewed:true,scenarios:[['normal','Review local save'],['quit','Review before Quit'],['switch','Review before switch'],['discard','Confirm discard'],['validation','Duration required'],['saving','Saving locally'],['error','Local save failed'],['saved','Saved; session resolved'],['switched','Saved; next session running'],['discarded','Discarded explicitly']],render(root,f){
 if(['normal','switch','discard','quit'].includes(f))state.purpose=f==='normal'?'save':f;
 if(['validation','saving','error'].includes(f)&&state.purpose==='discard')state.purpose='save';
 const d=dialog(root,state.purpose==='switch'?'Review before switching':state.purpose==='discard'?'Discard timer session?':'Review timer',()=>{if(['saved','switched','discarded'].includes(f))go('UI-011');else cancelReview();});
 d.append(el('p',contexts[state.context]+(state.fresh?' | 30 Dec 2026, 10:15':' | 30 Dec 2026, 09:30')+' Asia/Colombo (UTC+05:30)'));
 if(f==='discarded'){note(d,'Session discarded in this sample. No worklog was saved or published.');d.append(link('Return to timer','UI-011','idle'));return;}
 if(['saved','switched'].includes(f)){note(d,f==='switched'?'Saved locally; previous session resolved. '+contexts[state.context]+' is now running. Nothing was published.':'Saved locally; session resolved. Nothing was published.');d.append(link('Return to timer','UI-011','normal'));return;}
 if(state.purpose==='discard'){note(d,'Discard this unsaved session? Its time and description will not become a local entry.');d.append(actions(b('Discard session',()=>{state.phase='idle';go('UI-012','discarded');}),b('Keep session',cancelReview)));return;}
 if(state.purpose==='switch')note(d,'Next: '+contexts[state.nextContext]+'. Save the current session locally before starting the next one; cancel keeps the current session.');
 const form=el('form','','flow-form');form.noValidate=true;form.addEventListener('submit',e=>{e.preventDefault();complete();});
 const duration=field(form,'timer-duration','Duration',f==='validation'?'':state.duration,v=>state.duration=v);field(form,'timer-description','Description',state.description,v=>state.description=v,'textarea');
 if(f==='validation'){duration.setAttribute('aria-invalid','true');note(form,'Enter a positive duration before saving, for example 45m.',true);}
 if(f==='error')note(form,'Local save failed. The session and your edits remain. No next session or Quit occurred.',true);
 const save=el('button',f==='saving'?'Saving locally...':state.purpose==='switch'?'Save locally and switch':state.purpose==='quit'?'Save locally and quit':'Save locally','primary');save.type='submit';save.disabled=f==='saving';form.append(actions(save,b('Cancel',cancelReview)));d.append(form);
 if(f==='saving')d.append(actions(link('Show save failure','UI-012','error'),b('Show saved outcome',complete)));
}};
S['UI-013']={layoutReviewed:true,scenarios:[['normal','Shared floating session'],['running','Running'],['paused','Paused'],['minimum','280 x 88 minimum'],['long','Long context'],['day-hours','27-hour duration'],['long-hours','124-hour duration'],['no-session','No active timer'],['error','Command failure'],['hidden','Floating closed; session retained']],render(root,f){
 if(['running','paused'].includes(f))state.phase=f;
 if(['minimum','long','day-hours','long-hours'].includes(f))state.phase='running';
 const p=panel(root,'Floating timer preview','Logical client frame only. Browser and Windows decoration are excluded; this does not prove native size, scaling or always-on-top behavior.');
 if(f==='hidden'){note(p,'Floating preview closed. The same session remains in the main app.');p.append(link('Show main timer','UI-011'));return;}
 const frame=el('section','','floating-frame'+(f==='minimum'?' minimum':''));frame.setAttribute('aria-label','Floating timer client preview');const identity=el('div',f==='long'?contexts.long:contexts[state.context],'floating-context');identity.title=identity.textContent;frame.append(identity);
 const row=el('div','','floating-value');const idle=f==='no-session'||state.phase==='idle';row.append(el('strong',idle?'00:00:00':elapsed(f),'timer-elapsed'),el('span',idle?'No timer':state.phase==='paused'?'Paused':'Running'));
 const toggle=b(idle?'Open app':state.phase==='paused'?'Resume':'Pause',()=>{if(idle){go('UI-011','idle');return;}state.phase=state.phase==='paused'?'running':'paused';go('UI-013',state.phase);},true);row.append(toggle);frame.append(row);p.append(frame,el('p',f==='minimum'?'280 x 88 logical client pixels':'320 x 96 logical client pixels','help'));
 if(f==='error')note(p,'Pause could not be applied. The previous timer state is retained; open the main app to review.',true);
 p.append(el('p','Long context is truncated here and available in full in the main app.','help'),actions(link('Show main timer','UI-011'),b('Close floating preview',()=>{state.floating=false;go('UI-013','hidden');})));
}};
S['UI-014']={layoutReviewed:true,scenarios:[['normal','Pending gap or resolved session'],['pending','Detected unresolved interval'],['included','Included once'],['excluded','Excluded once'],['repeated','Repeated wake after resolution'],['error','Decision failed']],render(root,f){
 if(['pending','error'].includes(f))state.sleepResolved=false;
 if(['included','excluded'].includes(f)){state.sleepResolved=true;state.sleepChoice=f;state.fresh=false;state.duration=f==='included'?'65m':'45m';}
 const p=panel(root,'Sleep interval preview','Windows wake simulation; screen lock alone is not a detected sleep interval.');
 if(state.sleepResolved||f==='repeated'){note(p,'No unresolved sleep interval. '+(state.sleepChoice==='included'?'The prepared interval was included once.':'The prepared interval was excluded once.')+' A repeated wake does not prompt or count it again.');p.append(link('Return to timer','UI-011'));return;}
 const d=dialog(root,'Review detected sleep interval',()=>go('UI-011'));d.append(el('p','Prepared interval: 30 Dec 2026, 10:00–10:20 Asia/Colombo (UTC+05:30), 20 min. Choose whether this belongs in your local timer.'));
 if(f==='error')note(d,'The decision could not be saved. The gap remains unresolved.',true);
 d.append(actions(link('Include 20 min','UI-014','included'),link('Exclude 20 min','UI-014','excluded'),link('Decide later','UI-011')));
}};
S['UI-015']={layoutReviewed:true,scenarios:[['normal','Tray menu preview'],['hidden','Main close hides to tray'],['second-launch','Second launch uses existing instance'],['error','Tray operation failed']],render(root,f){
 const p=panel(root,'Windows lifecycle preview','Simulation only: no tray icon, window hiding or instance ownership is created.');
 if(f==='hidden')note(p,'Main window hidden to tray in this storyboard. Timer, dirty note and drafted inputs remain available; no discard prompt is needed.');
 if(f==='second-launch')note(p,'Second launch focuses the existing application in this storyboard. No second timer or storage owner is created.');
 if(f==='error')note(p,'Tray operation failed in this sample. The main window remains available.',true);
 const proxy=el('section','','os-proxy'),toggle=b(state.phase==='idle'?'No active timer':state.phase==='paused'?'Resume timer':'Pause timer',()=>{state.phase=state.phase==='paused'?'running':'paused';go('UI-011',state.phase);});toggle.disabled=state.phase==='idle';proxy.append(el('h3','Tray menu (Windows proxy)'),actions(link('Show Worklog Studio','UI-011'),toggle,link('Quit...','UI-016')));p.append(proxy,actions(link('Preview main close','UI-015','hidden'),link('Preview second launch','UI-015','second-launch')));
}};
S['UI-016']={layoutReviewed:true,scenarios:[['normal','Quit current session'],['dirty-note','Unsaved note before Quit'],['note-error','Note save failed'],['note-saved','Note saved; timer choices'],['save-error','Timer save failed'],['quit-saved','Local save and Quit outcome'],['quit-paused','Paused and Quit outcome'],['quit-idle','Quit without timer outcome'],['cancelled','Quit cancelled'],['no-session','Quit without active timer']],render(root,f){
 if(f==='cancelled'){const p=panel(root,'Quit cancelled','The application remains open with the existing timer and unsaved content retained.');p.append(link('Return to timer','UI-011'));return;}
 if(['quit-saved','quit-paused','quit-idle'].includes(f)){state.phase=f==='quit-paused'?'paused':'idle';const p=panel(root,'Quit outcome preview',f==='quit-idle'?'Quit without a timer. No entry was created or published.':f==='quit-paused'?'Timer paused and retained for next launch. No local worklog was created or published.':'Local timer entry saved and session resolved. Nothing was published.');note(p,'OS proxy only. This HTML page remains open; no application process was closed.');p.append(link('Preview next launch','UI-011','normal'));return;}
 if(f==='no-session')state.phase='idle';
 if(['dirty-note','note-error'].includes(f))state.noteDirty=true;
 const dirty=state.noteDirty;
 if(state.phase==='idle'&&!dirty){const p=panel(root,'Quit without a timer','No active timer or unsaved note remains.');p.append(link('Review unsaved note','UI-016','dirty-note'),link('Quit application (preview)','UI-016','quit-idle'),link('Cancel Quit','UI-016','cancelled'));return;}
 const d=dialog(root,dirty?'Unsaved note before Quit':'Quit Worklog Studio?',()=>go('UI-016','cancelled'));
 if(dirty){d.append(el('p',state.noteContext||'Local note sample','help'));field(d,'quit-note','Unsaved local note',state.noteText,v=>{state.noteText=v;window.prototypeNotesEdit?.(v);},'textarea');if(f==='note-error')note(d,'Note save failed. Your text, timer and open application are retained.',true);d.append(actions(b('Save note and continue',()=>{state.notesResolved=true;state.noteDirty=false;state.noteDecision='saved';window.prototypeNotesDecision?.('save',state.noteText);go('UI-016','note-saved');},true),b('Discard note and continue',()=>{state.notesResolved=true;state.noteDirty=false;state.noteDecision='discarded';window.prototypeNotesDecision?.('discard');go('UI-016','note-saved');}),link('Cancel Quit','UI-016','cancelled')));return;}
 if(f==='note-saved')note(d,'Note '+(state.noteDecision||'saved')+' in this sample. Now choose what happens to the active timer.');
 if(f==='save-error')note(d,'Local timer save failed. The session, review edits and application remain available.',true);
 d.append(el('p',contexts[state.context]+' | Active timer '+(state.phase==='paused'?'paused':'running')+'. Choose one action.'));
 d.append(actions(b('Save locally and quit',()=>{state.reviewPhase=state.phase;state.purpose='quit';go('UI-012','quit');},true),b('Pause and quit',()=>{state.phase='paused';go('UI-016','quit-paused');}),link('Cancel','UI-016','cancelled')));
}};
window.prototypeTimerNotePreview=({dirty,text,context})=>{state.noteDirty=dirty;state.noteText=text;state.noteContext=context;};
window.prototypeLaunchIssueTimer=(account,key)=>{const prepared={work:{'EX-42':'issue','EX-58':'next','EX-99':'work99'},personal:{'EX-42':'personal42','EX-99':'personal99','PN-7':'personal7'}};state.nextContext=prepared[account][key];if(state.phase==='idle'){begin();state.context=state.nextContext;go('UI-011');}else review('switch');};
for(const id of ['UI-011','UI-012','UI-013','UI-014','UI-015','UI-016'])S[id].status=()=> 'Local timer | nothing published';
})();

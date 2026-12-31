/* JWD-140: explicit precomputed startup scenarios; presentation only. */
(() => {
  'use strict';
  const screens=window.prototypeScreens ||= {};
  const draft={name:'Rusiru',project:'Personal work'};
  (window.prototypeResetters ||= []).push(()=>{draft.name='Rusiru';draft.project='Personal work';});
  const node=(tag,text,cls)=>{const e=document.createElement(tag);if(text)e.textContent=text;if(cls)e.className=cls;return e;};
  const go=(id,state='normal')=>{location.hash=id+'/'+state;};
  const button=(text,fn,primary=false,ico='')=>{const U=window.prototypeUI;if(U&&ico)return U.button(text,fn,primary,ico);const b=node('button',text,primary?'primary':'');b.type='button';b.addEventListener('click',fn);return b;};
  const links=(items)=>{const a=node('div','','actions');for(const [label,id,state,ico,primary] of items)a.append(button(label,()=>go(id,state),Boolean(primary),ico||''));return a;};
  const panel=(root,title,description)=>{const wrap=node('div','','gate-wrap');const p=node('section','','flow-panel gate-card');const brand=node('div','','gate-brand');const img=node('img');img.src='assets/app-icon.svg';img.alt='';img.width=24;img.height=24;brand.append(img,node('strong','Worklog Studio'));p.append(brand,node('h2',title),node('p',description));wrap.append(p);root.append(wrap);return p;};
  const notice=(p,text,error=false)=>{const n=node('p',text,'flow-notice');n.setAttribute('role',error?'alert':'status');p.append(n);};
  const field=(form,id,label,value,onInput,help)=>{const wrap=node('div','','flow-field');const l=node('label',label);l.htmlFor=id;const input=node('input');input.id=id;input.value=value;input.autocomplete='off';input.addEventListener('input',()=>onInput(input.value));wrap.append(l,input);if(help)wrap.append(node('p',help,'help'));form.append(wrap);return input;};
  screens['UI-002']={layoutReviewed:true,scenarios:[['normal','Starting'],['ready','Ready'],['interrupted','Interrupted upgrade'],['unsupported','Newer data version'],['unavailable','Storage unavailable'],['corrupt','Data cannot be read'],['second-launch','Second launch simulation']],render(root,state){
    if(state==='normal'){const p=panel(root,'Opening your workspace','Checking the local workspace before showing your entries.');notice(p,'Starting sample. Your work is not being sent anywhere.');p.append(links([['Continue to ready sample','UI-002','ready']]));return;}
    if(state==='ready'){const p=panel(root,'Your workspace is ready','Continue with local work. Connect Jira later if you need it.');p.append(links([['First-launch sample','UI-003'],['Existing workspace sample','UI-005'],['Locked workspace sample','UI-004']]));return;}
    if(state==='second-launch'){const p=panel(root,'Worklog Studio is already open','The existing window comes to the front. A second workspace is not started.');notice(p,'OS handoff simulation only. No process or window ownership is exercised.');p.append(links([['Show existing window sample','UI-005']]));return;}
    const copy={interrupted:['The upgrade was interrupted','Your previous workspace is preserved. Retry the upgrade, or review recovery options.'],unsupported:['This workspace needs a newer app','Install a compatible version before opening this data. Your workspace has not been changed.'],unavailable:['Your workspace is unavailable','The local folder could not be opened. Check access or available disk space, then try again.'],corrupt:['Your workspace could not be read','Your existing data is preserved. Review a backup before restoring; no data is replaced automatically.']}[state] || ['Startup could not finish','Your local data is preserved.'];
    const p=panel(root,copy[0],copy[1]);notice(p,'Recovery sample. No migration, restore, deletion or file access is performed.',true);
    p.append(links(state==='unsupported'?[['Review manual upgrade','UI-053','normal','upload',true],['Back to startup','UI-002']]:[['Retry startup sample','UI-002','normal','refresh',true],['Review backup recovery','UI-050','normal','upload']]));
  }};
  screens['UI-003']={layoutReviewed:true,scenarios:[['normal','First launch'],['validation','Name missing'],['creating','Creating workspace'],['failure','Creation failed'],['created','Workspace created']],render(root,state){
    const p=panel(root,state==='created'?'Your local workspace is ready':'Create your local workspace','One personal workspace on this device. No online account or Jira connection is required.');
    if(state==='created'){notice(p,'Sample workspace created locally. No data was actually saved.');p.append(links([['Start logging local work','UI-005'],['Connect Jira later','UI-017']]));return;}
    const form=node('form','','flow-form');form.noValidate=true;form.addEventListener('submit',e=>{e.preventDefault();go('UI-003','created');});p.append(form);
    const name=field(form,'profile-name','Your name',state==='validation'?'':draft.name,v=>draft.name=v,'Used only to identify this local workspace.');
    if(state==='validation'){name.setAttribute('aria-invalid','true');name.setAttribute('aria-describedby','profile-name-error');const err=node('p','Enter a name for your workspace.','help');err.id='profile-name-error';err.setAttribute('role','alert');form.append(err);}
    field(form,'project-name','First project (optional)',draft.project,v=>draft.project=v,'You can also log unassigned work and add projects later.');
    const note=node('p','Optional app lock can be enabled after setup. Jira connections are managed inside Settings.','help');form.append(note);
    if(state==='failure')notice(form,'The sample workspace could not be created. Your inputs are still here. Check storage and try again.',true);
    if(state==='creating'){notice(form,'Creating the sample workspace...');const busy=button('Creating...',()=>{});busy.disabled=true;form.append(busy,links([['Show creation result','UI-003','created'],['Show creation failure','UI-003','failure']]));}
    else{const U=window.prototypeUI,actions=node('div','','actions');const submit=node('button','','primary');submit.type='submit';if(U)submit.append(U.icon('check',14));submit.append(document.createTextNode(state==='failure'?'Try again':'Create local workspace'));actions.append(submit,button('Back',()=>go('UI-002','ready')));form.append(actions);}
  }};
  screens['UI-004']={layoutReviewed:true,scenarios:[['normal','Locked'],['verifying','Windows verification simulation'],['cancelled','Verification cancelled'],['failed','Verification failed'],['unavailable','Verification unavailable'],['unlocked','Unlocked'],['lock-settings','Enable or disable app lock'],['enable','Enable lock verification'],['disable','Disable lock verification'],['enable-success','App lock enabled'],['disable-success','App lock disabled'],['enable-cancelled','Enable cancelled'],['disable-cancelled','Disable cancelled'],['enable-failed','Enable failed'],['disable-failed','Disable failed'],['enable-unavailable','Enable unavailable'],['disable-unavailable','Disable unavailable'],['open','Return to open workspace']],render(root,state){
    if(state.startsWith('enable-') || state.startsWith('disable-')){
      const enabling=state.startsWith('enable-');const outcome=state.split('-')[1];
      const p=panel(root,outcome==='success'?(enabling?'App lock is enabled':'App lock is disabled'):'App lock setting was not changed',outcome==='success'?(enabling?'Windows verification succeeded. Future access requires verification.':'Windows verification succeeded. Future access will not request the optional app lock.'):(enabling?'App lock remains off. Your open workspace is retained.':'App lock remains on. Your open workspace is retained.'));
      notice(p,'Windows verification '+(outcome==='success'?'succeeded':outcome)+'. Simulation only; no system setting changed.',outcome==='failed'||outcome==='unavailable');
      p.append(links([['Return to lock settings','UI-004','lock-settings'],['Return to Today','UI-005']]));return;
    }
    const unlocked=state==='unlocked'||state==='open';const changing=state==='enable'||state==='disable';const p=panel(root,unlocked?'Workspace unlocked':changing?(state==='enable'?'Enable app lock':'Disable app lock'):state==='lock-settings'?'Optional app lock':'Your workspace is locked',unlocked?'Continue where you left off.':changing?'Verify with Windows before changing the optional app lock. Your open workspace is retained.':state==='lock-settings'?'Use Windows verification to protect access on this device.':'Verify with Windows to view your work. Entries, issue details and notes stay hidden.');
    if(state==='lock-settings'){notice(p,'Settings sample. Changing the lock always requires Windows verification.');p.append(links([['Enable app lock sample','UI-004','enable'],['Disable app lock sample','UI-004','disable'],['Keep current setting','UI-004','open']]));return;}
    if(unlocked){notice(p,state==='open'?'Your workspace remains open. The app lock setting is unchanged.':'Sample verification succeeded. Active timer state is retained; no timer is restarted or saved.');p.append(links([['Return to Today','UI-005'],['Review app lock setting','UI-004','lock-settings']]));return;}
    if(['verifying','enable','disable'].includes(state)){
      const proxy=node('section','','os-proxy');proxy.setAttribute('aria-label','Windows Security simulation');proxy.append(node('h3','Windows Security - simulation'),node('p',state==='enable'?'Verify to enable app lock.':state==='disable'?'Verify to disable app lock.':'Verify to unlock Worklog Studio.'),node('p','No Windows prompt is opened. Choose a sample outcome.','help'));
      const setting=state==='enable'||state==='disable';proxy.append(links([['Verification succeeds','UI-004',setting?state+'-success':'unlocked'],['Cancel verification','UI-004',setting?state+'-cancelled':'cancelled'],['Verification fails','UI-004',setting?state+'-failed':'failed'],['Verification unavailable','UI-004',setting?state+'-unavailable':'unavailable']]));p.append(proxy);return;
    }
    notice(p,'An active timer is preserved while locked. Its context and work content stay hidden.');
    if(state==='cancelled')notice(p,'Verification was cancelled. Your workspace remains locked.');
    if(state==='failed')notice(p,'Windows verification did not succeed. Your workspace remains locked.',true);
    if(state==='unavailable')notice(p,'Windows verification is unavailable. Restore Windows verification and try again; the lock is not bypassed.',true);
    p.append(links([['Verify with Windows (sample)','UI-004','verifying','eye',true],['Back to startup','UI-002']]));
  }};
})();

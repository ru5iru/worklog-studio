/* Shared prototype DOM/presentation helpers; no product services. */
(() => {
'use strict';
const el=(tag,text,cls)=>{const n=document.createElement(tag);if(text)n.textContent=text;if(cls)n.className=cls;return n;};
const go=(id,scenario='normal')=>{location.hash=id+'/'+scenario;};
const button=(text,fn,primary=false)=>{const n=el('button',text,primary?'primary':'');n.type='button';n.addEventListener('click',fn);return n;};
const link=(text,id,scenario='normal')=>button(text,()=>go(id,scenario));
const actions=(...nodes)=>{const n=el('div','','actions');n.append(...nodes);return n;};
const note=(root,text,error=false)=>{const n=el('p',text,'flow-notice'+(error?' error-text':''));n.setAttribute('role',error?'alert':'status');root.append(n);return n;};
const field=(root,id,label,value,onInput,type='text')=>{const wrap=el('div','','flow-field'),l=el('label',label),n=el(type==='textarea'?'textarea':'input');l.htmlFor=id;n.id=id;if(type!=='textarea')n.type=type;n.value=value;n.addEventListener('input',()=>onInput(n.value));wrap.append(l,n);root.append(wrap);return n;};
const select=(root,id,label,choices,value,onChange)=>{const wrap=el('div','','flow-field'),l=el('label',label),n=el('select');l.htmlFor=id;n.id=id;for(const [v,t] of choices){const o=el('option',t);o.value=v;n.append(o);}n.value=value;n.addEventListener('change',()=>onChange(n.value));wrap.append(l,n);root.append(wrap);return n;};
const panel=(root,title,copy)=>{const n=el('section','','flow-panel');n.append(el('h2',title));if(copy)n.append(el('p',copy));root.append(n);return n;};
const dialog=(root,title,onClose)=>{const suffix=document.querySelectorAll('dialog[open]').length,unique=suffix?'-'+suffix:'';const n=el('dialog','','dialog-wide'),header=el('header'),h=el('h2',title);h.id='workflow-dialog-title'+unique;n.setAttribute('aria-labelledby',h.id);header.append(h,button('Close',()=>n.close()));n.append(header);let returned=false;const finish=()=>{if(!returned&&n.isConnected){returned=true;onClose();}};n.addEventListener('close',finish);n.addEventListener('cancel',e=>{e.preventDefault();n.close();finish();});const review=el('div','','dialog-review-control'),id=location.hash.slice(1).split('/')[0];select(review,'workflow-dialog-scenario'+unique,'Prototype scenario',(window.prototypeScreens[id]?.scenarios||[['normal','Normal']]),location.hash.split('/')[1]||'normal',s=>go(id,s));n.append(review);root.append(n);n.showModal();return n;};
const back=(id,scenario,focus)=>{window.prototypeFocusTarget=focus;go(id,scenario);};
window.prototypeUI={el,go,button,link,actions,note,field,select,panel,dialog,back};
})();

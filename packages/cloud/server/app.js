'use strict';
const byId = id => document.getElementById(id);
let session = sessionStorage.getItem('session') || '';
let registration = false;
const messages = {404:'No se encuentra el archivo, usuario o permiso.',414:'El nombre es demasiado largo para compartirlo.',412:'El archivo ya existe o ha cambiado. Actualiza la lista antes de continuar.',413:'El navegador admite archivos de hasta 64 MB.',507:'No queda espacio suficiente.',400:'Revisa los datos del formulario.',401:'Comprueba tus credenciales o vuelve a iniciar sesión.',403:'Esta función está desactivada en este servidor.',409:'El nombre ya existe o hay una operación pendiente.',429:'Espera unos segundos antes de volver a intentarlo.'};
const shapes = {
 brand:'M1.8 19Q12 -10 22.2 19M6 19Q12 2.5 18 19',
 folder:'M2 7V5a1 1 0 0 1 1-1h6l2 3h9a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2zM2 10h20',
 cloud:'M6 19a5 5 0 0 1-1-9.9A7 7 0 0 1 18.7 10a4.5 4.5 0 0 1-.7 9Z',
 user:'M16 8a4 4 0 1 1-8 0 4 4 0 0 1 8 0ZM4 21a8 7 0 0 1 16 0',
 people:'M13 8a3.5 3.5 0 1 1-7 0 3.5 3.5 0 0 1 7 0ZM2 20a7 6 0 0 1 14 0M16 5q6 3 0 6M18 14q4 1 4 6',
 server:'M3 4H21V10H3ZM3 14H21V20H3ZM6 7h1M6 17h1',
 laptop:'M4 17V5h16v12M2 18h20l-1 2H3Z',
 card:'M2 5h20v14H2ZM2 10h20M6 15h3',
 exit:'M10 4H4v16h6M10 12h12m-5-5 5 5-5 5',
 plus:'M12 5v14M5 12h14',right:'M9 6l6 6-6 6',down:'M6 9l6 6 6-6',back:'M19 12H5l6-6m-6 6 6 6',
 clock:'M3 11a9 9 0 1 1 2 7M3 5v6h6M12 7v5l3 2',
 file:'M5 2h9l5 5v15H5ZM14 2v6h5M9 13h6M9 17h5',
 trash:'M3 6h18M9 6V3h6v3M5 6l1 15h12l1-15M10 10v7m4-7v7',
 refresh:'M3 11a9 9 0 0 1 15-6l3 3m0-5v5h-5M21 13a9 9 0 0 1-15 6l-3-3m0 5v-5h5',
 search:'M18 11a7.5 7.5 0 1 1-15 0 7.5 7.5 0 0 1 15 0ZM16 16l5 5',
 upload:'M4 15v5h16v-5M12 15V3L7 8m5-5 5 5',download:'M4 15v5h16v-5M12 3v12l-5-5m5 5 5-5',
 info:'M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0M12 11v5m0-9v.5',
 layers:'M2 8l10-5 10 5-10 5ZM2 12l10 5 10-5M2 16l10 5 10-5',
 box:'M3 7l9-5 9 5v10l-9 5-9-5ZM3 7l9 5 9-5M12 12v10'
};
function el(tag, text, cls) {
  const node=document.createElement(tag);
  if(text!==undefined) node.textContent=text;
  if(cls) node.className=cls;
  return node;
}
function icon(name, node=el('i')) {
  node.dataset.icon=name;
  node.setAttribute('aria-hidden','true');
  node.innerHTML='<svg viewBox="0 0 24 24"><path d="'+shapes[name]+'"/></svg>';
  return node;
}
document.querySelectorAll('i[data-icon]').forEach(n=>icon(n.dataset.icon,n));
function identity(mark, title, caption) {
  const block=el('div',undefined,'identity'), info=el('div');
  info.append(el('strong',title),el('small',caption));
  block.append(mark,info);
  return block;
}
function size(n) {
  if(n<1000) return n+' B';
  const unit=n>=1e9?3:n>=1e6?2:1;
  return (n/1000**unit).toLocaleString('es',{maximumFractionDigits:1})+' '+['B','KB','MB','GB'][unit];
}
function initials(name) {
  return name.slice(0,2).toUpperCase();
}
let view='files', current=null, directory='/dav/', requestId=0, selected=null, review='', editing=null;
const titles={files:'Mis archivos', sharing:'Compartidos', history:'Versiones',trashbox:'Papelera',pair:'Vincular aplicación',account:'Mi cuenta','personal-cloud':'Nube propia',plans:'Planes'};
function menu(open) {
  byId('menu').hidden=!open;
  byId('profile').setAttribute('aria-expanded',String(open));
}
byId('profile').onclick=()=>menu(byId('menu').hidden);
document.addEventListener('click',e=>{if(!e.target.closest('.user-wrap'))menu(false)});
document.addEventListener('keydown',e=>{if(e.key==='Escape'&&!byId('menu').hidden){menu(false);byId('profile').focus()}});
function go(next) {
  menu(false);
  if(!session || !Object.hasOwn(titles,next)) return;
  if(next!=='account') hideKey();
  if(next!=='files')closePreview();
  if(next!=='sharing') clearInvitation();
  view=next;
  document.querySelectorAll('.view').forEach(n=>n.hidden=n.id!==view);
  document.querySelectorAll('nav button').forEach(b=>{
    if(b.dataset.go===view)b.setAttribute('aria-current','page');
    else b.removeAttribute('aria-current');
  });
  byId('crumb').textContent=titles[next];
  if(next==='files'){byId('listing').replaceChildren();run(()=>browse(directory))}
  if(next==='sharing')run(loadGrants);
  if(next==='history'||next==='trashbox')run(loadHistory);
  if(next==='pair')byId('code').focus();
}
document.querySelectorAll('[data-go]').forEach(b=>b.onclick=()=>go(b.dataset.go));
function openSection() {
  const next=location.hash==='#vincular'?'pair':location.hash==='#archivos'?'files':null;
  if(next){go(next);history.replaceState(null,'','/cuenta/')}
}
function plans(p) {
  document.querySelectorAll('[data-go="plans"]').forEach(b=>b.hidden=!p.billing);
  byId('portal').hidden=!p.billing||!p.customer;
  byId('offers').replaceChildren();
  if(!p.billing){if(view==='plans')go('account');return}
  for(const [id,title,amount,price,copy,mark] of [
    ['free','Gratis','2 GB','0 €','Para tus primeros documentos y notas.','cloud'],
    ['plus','Plus','100 GB','1,99 €','Para tus estudios y proyectos personales.','layers'],
    ['pro','Pro','200 GB','2,99 €','Para bibliotecas y proyectos más grandes.','box']
  ]) {
    const card=el('section',undefined,'offer');
    const chosen=p.plan===id;
    const button=el('button',chosen?'Plan actual':'Elegir '+title,chosen?'light':'');
    button.disabled=chosen;
    if(!chosen && p.plan!=='free')button.hidden=true;
    button.onclick=()=>checkout(id);
    card.append(icon(mark),el('h2',title),el('strong',amount),el('small',price+' / mes'),el('p',copy),button);
    byId('offers').append(card);
  }
}
function checkout(plan) {
  const before=session;
  run(async()=>{
    const result=await api(plan?'checkout':'portal',plan?{plan}:{});
    if(session!==before)return;
    const url=new URL(result.url);
    if(!['https://checkout.stripe.com','https://billing.stripe.com'].includes(url.origin))throw new Error('Stripe');
    location.assign(url.href);
  });
}
byId('portal').onclick=()=>checkout(null);

function run(task) {
  byId('status').textContent = '';
  task().catch(error => {
    byId('status').textContent = messages[error.message] || 'No se pudo completar la operación. Prueba de nuevo.';
    if (error.message === '401' && !dirty()) clearSession();
  });
}
async function api(action, data = {}) {
  const response = await fetch('/cuenta/api/' + action, {
    method:'POST', redirect:'error', credentials:'omit', cache:'no-store',
    headers:{'Content-Type':'application/json', Authorization:'Bearer ' + session},
    body:JSON.stringify(data)
  });
  if (!response.ok) throw new Error(String(response.status));
  return response.json();
}
function clearSession() {
  resetPair();
  menu(false);
  closePreview();
  clearInvitation();
  byId('query').value=byId('url').value=byId('upload').value='';
  for(const id of ['listing','location','devices','grants','versions','trash','username','title','owner','summary','usage','planname'])byId(id).replaceChildren();
  directory='/dav/';
  view='files';
  requestId++;
  if(editor.open)editor.close();
  sessionStorage.removeItem('session');
  session = '';
  hideKey();
  byId('home').hidden = true;
  byId('auth').hidden = false;
  form();
}
function form() {
  const create = registration && location.hash === '#crear';
  byId('intro').textContent=create?'Empieza con 2 GB gratis. Sin tarjeta.':'Accede a tus documentos desde este equipo.';
  byId('syntax').hidden=!create;
  byId('switch').hidden = !registration;
  byId('switch').href = create ? '#entrar' : '#crear';
  byId('switch').textContent = create ? 'Ya tengo cuenta' : 'Crear cuenta';
  byId('heading').textContent = byId('submit').textContent = create ? 'Crear cuenta' : 'Iniciar sesión';
  byId('password').autocomplete = create ? 'new-password' : 'current-password';
  byId('hint').hidden = !create;
  byId('submit').disabled = false;
}
function hideKey() {
  byId('result').textContent = '';
  byId('credentials').hidden = true;
}
async function show() {
  const before = session;
  const p = await api('profile');
  if (!before || before !== session) return;
  const first=byId('home').hidden;
  byId('auth').hidden=true;
  byId('home').hidden=false;
  for(const id of ['title','owner','username'])byId(id).textContent=p.name;
  document.querySelectorAll('.avatar:not(li .avatar)').forEach(n=>n.textContent=initials(p.name));
  const plan=({free:'Gratis',plus:'Plus',pro:'Pro'})[p.plan];
  byId('planname').textContent=byId('summary').textContent='Plan '+plan+' · '+size(p.quota);
  byId('usage').textContent=size(p.used)+' de '+size(p.quota);
  byId('bar').value=Math.min(1,p.used/Math.max(1,p.quota));
  if(!byId('url').value)byId('url').value=p.personal;
  plans(p);
  if(first&&!['#archivos','#vincular'].includes(location.hash))go('files');
  openSection();
  byId('devices').replaceChildren();
  for(const user of p.devices) {
    const row=el('li');
    row.append(identity(icon('laptop'),p.labels?.[user]||'WebDAV','Dispositivo · '+user.slice(-6)));
    const revoke = document.createElement('button');
    revoke.className = 'minor';
    revoke.textContent = 'Revocar';
    revoke.onclick = () => run(async () => { await api('revoke',{user}); hideKey(); await show(); });
    row.append(revoke);
    byId('devices').append(row);
  }
}
window.onhashchange = () => {
  if (session && !byId('home').hidden) openSection();
  else form();
};
byId('access').onsubmit = event => {
  event.preventDefault();
  run(async () => {
    byId('submit').disabled = true;
    try {
      const result = await api(registration && location.hash === '#crear' ? 'register' : 'login',
        {name:byId('name').value.trim(),password:byId('password').value});
      byId('password').value = '';
      session = result.session;
      sessionStorage.setItem('session',session);
      if (!['#vincular', '#archivos'].includes(location.hash)) history.replaceState(null,'','/cuenta/');
      await show();
    } finally { byId('submit').disabled = false; }
  });
};
byId('issue').onclick = () => run(async () => {
  const before=session;
  const result = await api('device');
  if(before!==session||view!=='account')return;
  byId('result').textContent = 'Servidor: ' + location.origin + '/dav/\nUsuario: ' + result.user + '\nClave: ' + result.token;
  byId('credentials').hidden = false;
  await show();
});
byId('hide').onclick = hideKey;
byId('personal').onsubmit = event => {
  event.preventDefault();
  run(async () => {
    await api('personal',{url:byId('url').value});
    byId('status').textContent = 'Dirección guardada.';
  });
};
byId('logout').onclick = () => run(async () => {
  try { await api('logout'); } finally { clearSession(); }
});
run(async () => {
  registration = (await api('settings')).registration;
  form();
  if (session) {
    await show();
    if (!byId('portal').hidden) {
      await api('refresh');
      await show();
    }
  }
});

async function dav(path,method,body,tag) {
  if(!path.startsWith('/dav/')||!session)throw new Error('401');
  const headers={Authorization:'Bearer '+session};
  if(method==='PROPFIND')headers.Depth='1';
  if(method==='PUT') {
    if(tag)headers['If-Match']=tag;
    else headers['If-None-Match']='*';
  }
  const response=await fetch(path,{method,headers,body,credentials:'omit',cache:'no-store',redirect:'error'});
  if(!response.ok)throw new Error(String(response.status));
  return response;
}
function fileMark(ext) {
  const mark=el('span',undefined,'file-icon');
  mark.setAttribute('aria-hidden','true');
  const colors={docx:'#4564d4',xlsx:'#16936b',pptx:'#d87337',pdf:'#d94c58',trama:'#8554ce',txt:'#547192',md:'#5178d4',dxf:'#087e9e'};
  const color=Object.hasOwn(colors,ext)?colors[ext]:'#526791';
  const art=ext==='xlsx'?'<path d="M7 17h16v13H7zM7 21h16M7 26h16M14 17v13"/>':
    ext==='pptx'?'<path d="M8 16h14v11H8zM15 27v4M11 31h8"/>':
    ext==='trama'?'<path d="M15 15l9 5-9 5-9-5zM6 24l9 5 9-5"/>':
    '<path d="M8 17h14M8 22h14M8 27h9"/>';
  mark.innerHTML='<svg viewBox="0 0 30 36">'+(ext==='folder'?'<path d="M0 9q0-3 3-3h8l4 4h12q3 0 3 3v14q0 3-3 3H3q-3 0-3-3Z" fill="#418ae2"/><rect y="12" width="30" height="18" rx="3" fill="#72b4ff"/>':
    '<path fill="'+color+'" d="M2 4Q2 1 5 1h13l10 10v21q0 3-3 3H5q-3 0-3-3Z"/><path fill="#fff" opacity=".55" d="M18 1v7q0 3 3 3h7Z"/><g stroke="white" fill="none" stroke-width="1.5" stroke-linecap="round">'+art+'</g>')+'</svg>';
  return mark;
}
function filter() {
  const q=byId('query').value.toLocaleLowerCase().trim();
  for(const row of byId('listing').children)row.hidden=!row.dataset.name.includes(q);
  if(current&&!current.name.toLocaleLowerCase().includes(q))closePreview();
}
byId('query').oninput=filter;
function closePreview() {
  current=null;
  byId('preview').hidden=true;
  byId('paper').replaceChildren();
  byId('filename').textContent=byId('fileinfo').textContent='';
  document.querySelectorAll('.entry[aria-pressed]').forEach(b=>b.setAttribute('aria-pressed','false'));
}
function formatDate(raw) {
  return new Date(raw).toLocaleDateString('es-ES',{day:'numeric',month:'short',year:'numeric'});
}
async function browse(path) {
  const opening=session, id=++requestId;
  const response=await dav(path,'PROPFIND');
  const xml=new DOMParser().parseFromString(await response.text(),'application/xml');
  if(opening!==session||id!==requestId)return;
  if(path!==directory)byId('query').value='';
  directory=path;
  byId('parent').hidden=path==='/dav/';
  byId('location').textContent=path==='/dav/'?'Todos los archivos':decodeURIComponent(path.slice(5,-1)).split('/').join('  /  ');
  const listing=byId('listing'), entries=[];
  closePreview();
  listing.replaceChildren();
  for(const entry of xml.getElementsByTagNameNS('DAV:','response')) {
    const prop=k=>entry.getElementsByTagNameNS('DAV:',k)[0]?.textContent;
    const href=prop('href');
    if(!href||href===path||!href.startsWith(path))continue;
    const folder=href.endsWith('/');
    const name=decodeURIComponent(href.slice(path.length).replace(/\/$/,''));
    if(!name||name.includes('/')||name==='..'||name==='.')continue;
    const access=entry.getElementsByTagNameNS('urn:nodalia','access')[0]?.textContent;
    const ext=folder?'folder':name.split('.').pop().toLowerCase();
    entries.push({name,href,folder,access,ext,tag:prop('getetag'),path:decodeURIComponent(href.slice(5)),
      bytes:Number(prop('getcontentlength')), date:formatDate(prop('getlastmodified'))});
  }
  entries.sort((a,b)=>Number(b.folder)-Number(a.folder)||a.name.localeCompare(b.name,'es'));
  for(const f of entries) {
    const row=el('li'),button=el('button',undefined,'entry'),label=el('span');
    row.dataset.name=f.name.toLocaleLowerCase();
    label.append(fileMark(f.ext),el('span',f.name));
    if(f.access)label.append(icon('people'));
    button.append(label,el('small',f.date),el('small',f.folder?'—':size(f.bytes)));
    button.setAttribute('aria-label',f.name);
    if(!f.folder)button.setAttribute('aria-pressed','false');
    button.onclick=()=>run(()=>f.folder?browse(f.href):preview(f,button));
    row.append(button);
    listing.append(row);
  }
  if(!entries.length)listing.textContent='Carpeta vacía';
  filter();
}
async function preview(f,button) {
  closePreview();
  current=f;
  button.setAttribute('aria-pressed','true');
  byId('preview').hidden=false;
  byId('paper').replaceChildren(fileMark(f.ext));
  byId('filename').textContent=f.name;
  byId('fileinfo').textContent=[f.ext.toUpperCase(),size(f.bytes),f.access==='read'?'Solo lectura':f.access?'Edición':''].filter(Boolean).join(' · ');
  byId('share-file').hidden=byId('discard').hidden=!!f.access||!f.tag;
  byId('open-text').hidden=true;
  byId('download').disabled=f.bytes>64000000;
  if(matchMedia('(max-width:820px)').matches)byId('preview').scrollIntoView({block:'nearest'});
  if(!['txt','md'].includes(f.ext)||f.bytes>1000000||!f.tag)return;
  const r=await dav(f.href,'GET');
  if(r.headers.get('ETag')!==f.tag||Number(r.headers.get('Content-Length'))>1000000)throw new Error('412');
  const bytes=new Uint8Array(await r.arrayBuffer());
  if(current!==f||bytes.includes(0))return;
  try {f.text=new TextDecoder('utf-8',{fatal:true,ignoreBOM:true}).decode(bytes)}catch{return}
  byId('paper').replaceChildren(el('div',f.text.slice(0,700),'sheet'));
  byId('open-text').hidden=false;
}
byId('parent').onclick=()=>run(()=>browse(directory.slice(0,directory.slice(0,-1).lastIndexOf('/')+1)));
byId('share-file').onclick=()=>{
  if(!current||current.access)return;
  clearInvitation();
  selected={path:current.path,tag:current.tag};
  byId('source').textContent=current.path;
  byId('invite').hidden=false;
  go('sharing');
  byId('guest').focus();
};
byId('discard').onclick=()=>run(async()=>{
  const opening=session;
  if(!current||!confirm('¿Mover «'+current.path+'» a la papelera? Se revocarán los permisos compartidos.'))return;
  await api('archive/trash',{path:current.path,tag:current.tag});
  await refreshFiles(opening);
});
byId('download').onclick=()=>run(async()=>{
  const f=current;
  if(!f||f.bytes>64000000)throw new Error('413');
  const download=await dav(f.href,'GET');
  if(Number(download.headers.get('Content-Length'))>64000000)throw new Error('413');
  const blob=await download.blob();
  if(current!==f)return;
  const a=el('a');
  a.href=URL.createObjectURL(blob);
  a.download=f.name;
  a.click();
  setTimeout(()=>URL.revokeObjectURL(a.href),30000);
});
byId('upload').onchange=event=>run(async()=>{
  const file=event.target.files[0],opening=session;
  event.target.value='';
  if(!file)return;
  if(file.size>64000000)throw new Error('413');
  await dav(directory+encodeURIComponent(file.name),'PUT',file);
  await refreshFiles(opening);
});
const editor=byId('editor'),content=byId('content'),save=byId('save');
byId('open-text').onclick=()=>{
  editing=current;
  byId('edit-name').textContent=editing.name;
  content.value=editing.text;
  editing.base=content.value;
  save.hidden=content.readOnly=editing.access==='read';
  byId('saved').textContent=save.hidden?'Solo lectura':'Ctrl + S  /  ⌘ + S';
  editor.showModal();
  content.focus();
};
function dirty(){return editing&&!content.readOnly&&editing.base!==content.value}
window.addEventListener('beforeunload',event=>{if(dirty()){event.preventDefault();event.returnValue=true}});
function dismiss(event) {
  if(save.disabled||(dirty()&&!confirm('¿Cerrar sin guardar los cambios?')))event.preventDefault();
}
editor.oncancel=dismiss;
editor.querySelector('form').onsubmit=dismiss;
editor.onclose=()=>{
  const edited=editing;
  editing=null;
  content.value='';
  byId('edit-name').textContent='';
  if(session&&edited&&view==='files') {
    const row=Array.from(byId('listing').querySelectorAll('button')).find(b=>b.getAttribute('aria-label')===edited.name);
    if(row)row.lastElementChild.textContent=size(edited.bytes);
  }
};
editor.onkeydown=e=>{
  if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='s'){
    e.preventDefault();
    if(!save.hidden)save.click();
  }
};
content.oninput=()=>{byId('saved').textContent=dirty()?'Sin guardar':''};
save.onclick=async()=>{
  if(!dirty()||save.disabled||!editing.tag)return;
  const f=editing, value=content.value;
  const text=f.text.includes('\r\n')?value.replaceAll('\n','\r\n'):value;
  const bytes=new TextEncoder().encode(text);
  if(bytes.length>1000000){byId('saved').textContent='El editor admite hasta 1 MB.';return}
  save.disabled=true;
  try {
    const result=await dav(f.href,'PUT',bytes,f.tag);
    if(editing!==f)return;
    f.tag=result.headers.get('ETag');
    f.text=text;f.base=value;f.bytes=bytes.length;
    byId('saved').textContent=dirty()?'Hay cambios posteriores sin guardar.':'Guardado en la nube';
    byId('paper').replaceChildren(el('div',text.slice(0,700),'sheet'));
    byId('fileinfo').textContent=f.ext.toUpperCase()+' · '+size(f.bytes);
    run(show);
  }catch(e){
    byId('saved').textContent=e.message==='412'?'Otra persona guardó cambios. Copia tu texto antes de volver a abrir.':'No se pudo guardar. Conserva una copia de tu texto.';
  }finally{save.disabled=false}
};

function resetPair(message = '') {
  review = '';
  byId('code').value = '';
  byId('request').textContent = '';
  byId('consent').hidden = true;
  byId('pair-form').hidden = false;
  byId('pair-result').textContent = message;
}
byId('pair-form').onsubmit = event => {
  event.preventDefault();
  const code = byId('code').value.trim().toUpperCase();
  const opening = session;
  run(async () => {
    const response = await api('link/preview', {code});
    if (opening !== session || review) return;
    if (response.state !== 'pending') return resetPair('El código ha caducado o no es válido.');
    review = code;
    byId('pair-result').textContent = '';
    byId('pair-form').hidden = true;
    byId('request').textContent = response.app + ' · ' + code + ' · ' + byId('title').textContent;
    byId('consent').hidden = false;
  });
};
for (const action of ['approve', 'deny']) {
  byId(action).onclick = () => run(async () => {
    const code = review;
    if (!code) return;
    const result = await api('link/' + action, {code});
    if (review !== code) return;
    const statuses = {approved: 'Autorizado. Vuelve a la aplicación y confirma tu cuenta.',
      denied: 'Solicitud rechazada.', unavailable:'El código ha caducado o ya se ha utilizado.'};
    resetPair(statuses[result.state]);
  });
}
window.addEventListener('focus', () => {
  if (session && !byId('home').hidden && !byId('url').matches(':focus')) run(show);
});


function clearInvitation() {
  selected = null;
  byId('source').textContent = '';
  byId('invite').reset();
  byId('invite').hidden = true;
}
function action(row, label, work) {
  const button = document.createElement('button');
  button.className = 'minor';
  button.textContent = label;
  const opening = session;
  button.onclick = () => run(async () => {
    if (!opening || opening !== session) return;
    button.disabled = true;
    try { await work(); } finally { button.disabled = false; }
  });
  row.append(button);
}
async function refreshFiles(opening) {
  if (!opening || opening !== session) return;
  await Promise.all([show(),view==='files'?browse(directory):null,loadGrants(),loadHistory()]);
}
async function loadGrants() {
  if (view!=='sharing' || !session) return;
  const opening = session;
  const {shares} = await api('share/list');
  if (opening !== session) return;
  const list = byId('grants');
  list.replaceChildren();
  for (const item of shares) {
    const row = document.createElement('li');
    const incoming = item.guest === byId('title').textContent;
    const person = incoming ? 'De ' + item.owner : 'Para ' + item.guest;
    const role = item.role === 'edit' ? 'Edición' : 'Solo lectura';
    const who=incoming?item.owner:item.guest;
    row.append(identity(el('span',initials(who),'avatar'),person,item.path),el('span',role),
      el('span',item.accepted?'Activo':'Pendiente',item.accepted?'chip':'chip waiting'));
    if (incoming && !item.accepted) {
      action(row, 'Aceptar', async () => {
        await api('share/accept', {id:item.id});
        await refreshFiles(opening);
      });
    }
    action(row, incoming ? (item.accepted ? 'Salir' : 'Rechazar') : 'Retirar acceso', async () => {
      if (!confirm('¿Finalizar el acceso a «' + item.path + '»?')) return;
      await api('share/remove', {id:item.id});
      await refreshFiles(opening);
    });
    list.append(row);
  }
  if (!shares.length) list.textContent = 'Sin archivos compartidos';
}
byId('invite').onsubmit = event => {
  event.preventDefault();
  const opening = session;
  const target = selected;
  if (!target) return;
  run(async () => {
    await api('share/invite', {...target, guest:byId('guest').value.trim(), role:byId('role').value});
    if (session !== opening || target !== selected) return;
    clearInvitation();
    await loadGrants();
  });
};
async function loadHistory() {
  if (!['history','trashbox'].includes(view) || !session) return;
  const opening = session;
  const {items} = await api('archive/list');
  if (opening !== session) return;
  const versions = byId('versions'), trash = byId('trash');
  versions.replaceChildren();
  trash.replaceChildren();
  for (const item of items) {
    const row = document.createElement('li');
    const deleted = item.kind === 'trash';
    const date = new Date(item.created * 1000).toLocaleString('es');
    row.append(identity(fileMark(item.path.split('.').pop().toLowerCase()),item.path,date+' · '+size(item.size)));
    if (!deleted || !item.tag) {
      action(row, 'Restaurar', async () => {
        if (item.tag && !confirm('¿Restaurar «' + item.path + '»? La versión actual pasará al historial.')) return;
        await api('archive/restore', {id:item.id, tag:item.tag || ''});
        await refreshFiles(opening);
      });
    } else {
      row.append('La ruta está ocupada');
    }
    action(row, 'Eliminar definitivamente', async () => {
      if (!confirm('¿Eliminar esta copia de «' + item.path + '» para siempre?')) return;
      await api('archive/purge', {id:item.id});
      await loadHistory();
    });
    (deleted ? trash : versions).append(row);
  }
  if (!versions.childElementCount) versions.textContent = 'Sin versiones anteriores';
  if (!trash.childElementCount) trash.textContent = 'Papelera vacía';
}
byId('reload-shares').onclick = () => run(loadGrants);
byId('reload-trash').onclick = byId('reload-history').onclick = () => run(loadHistory);

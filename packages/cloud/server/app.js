'use strict';
const byId = id => document.getElementById(id);
let session = sessionStorage.getItem('session') || '';
let registration = false;
const messages = {404:'No se encuentra el archivo, usuario o permiso.',414:'El nombre es demasiado largo para compartirlo.',412:'El archivo ya existe o ha cambiado. Actualiza la lista antes de continuar.',413:'El navegador admite archivos de hasta 64 MB.',507:'No queda espacio suficiente.',400:'Revisa los datos del formulario.',401:'Comprueba tus credenciales o vuelve a iniciar sesión.',403:'Esta función está desactivada en este servidor.',409:'El nombre ya existe o hay una operación pendiente.',429:'Espera unos segundos antes de volver a intentarlo.'};
// Local vector paths from packages/icons/suite. All names resolve to static artwork.
const suite = {
  folder: [["M5 3.5h3.7c.7 0 1.3.3 1.8.8l1.3 1.4H18a3 3 0 0 1 3 3v8H3V5.5a2 2 0 0 1 2-2z","blue",0],["M4.1 9.75h15.8a2 2 0 0 1 2 2.2l-.7 6.3a2.8 2.8 0 0 1-2.8 2.5H5.6a2.8 2.8 0 0 1-2.8-2.5l-.7-6.3a2 2 0 0 1 2-2.2z","sky",0]],
  search: [["M3.5 10a6.5 6.5 0 1 0 13 0a6.5 6.5 0 1 0 -13 0z","slate",2.9],["M16.5 16.5l4 4","cyan",3.6]],
  cloud: [["M7 20a5.25 5.25 0 0 1-.6-10.45A6.75 6.75 0 0 1 19.3 10.9 4.6 4.6 0 0 1 17.75 20z","sky",0],["M14.25 6a3.75 3.75 0 1 0 7.5 0a3.75 3.75 0 1 0 -7.5 0z","amber",0]],
  user: [["M3.5 19.75A7.25 7.25 0 0 1 10.75 13.5h2.5a7.25 7.25 0 0 1 7.25 6.25 2 2 0 0 1-2 2.25h-13a2 2 0 0 1-2-2.25z","slate",0],["M7 7a5 5 0 1 0 10 0a5 5 0 1 0 -10 0z","blue",0]],
  people: [["M3 8.6a2.7 2.7 0 1 0 5.4 0a2.7 2.7 0 1 0 -5.4 0z","amber",0],["M1.75 19.25v-1.5a4.5 4.5 0 0 1 4.5-4.5h1.5v7H2.75a1 1 0 0 1-1-1z","amber",0],["M15.6 8.6a2.7 2.7 0 1 0 5.4 0a2.7 2.7 0 1 0 -5.4 0z","sky",0],["M22.25 19.25v-1.5a4.5 4.5 0 0 0-4.5-4.5h-1.5v7h5a1 1 0 0 0 1-1z","sky",0],["M8.25 6.5a3.75 3.75 0 1 0 7.5 0a3.75 3.75 0 1 0 -7.5 0z","teal",0],["M6.5 19.9v-1.4a5.5 5.5 0 0 1 11 0v1.4a1.6 1.6 0 0 1-1.6 1.6H8.1a1.6 1.6 0 0 1-1.6-1.6z","teal",0]],
  server: [["M12 8v4M5.5 16v-1.5a2.5 2.5 0 0 1 2.5-2.5h8a2.5 2.5 0 0 1 2.5 2.5V16","slate",2.2],["M10.3 2.25H13.7A1.8 1.8 0 0 1 15.5 4.05V6.7A1.8 1.8 0 0 1 13.7 8.5H10.3A1.8 1.8 0 0 1 8.5 6.7V4.05A1.8 1.8 0 0 1 10.3 2.25z","teal",0],["M4.05 15.5H6.95A1.8 1.8 0 0 1 8.75 17.3V19.95A1.8 1.8 0 0 1 6.95 21.75H4.05A1.8 1.8 0 0 1 2.25 19.95V17.3A1.8 1.8 0 0 1 4.05 15.5zM17.05 15.5H19.95A1.8 1.8 0 0 1 21.75 17.3V19.95A1.8 1.8 0 0 1 19.95 21.75H17.05A1.8 1.8 0 0 1 15.25 19.95V17.3A1.8 1.8 0 0 1 17.05 15.5z","slate",0]],
  exit: [["M12.5 3.5H6.75a3.25 3.25 0 0 0-3.25 3.25v10.5a3.25 3.25 0 0 0 3.25 3.25h5.75","slate",2.8],["M10.25 12h10M16.5 7.75L20.75 12l-4.25 4.25","coral",2.8]],
  clock: [["M4.1 8.2A8.75 8.75 0 1 1 3.25 12M3.5 3.7v4.7h4.7","slate",2.7],["M12 7.75V12l3 2","blue",2.5]],
  file: [["M6.25 2h5.5a1 1 0 0 1 1 1v4.5a3 3 0 0 0 3 3h4a1 1 0 0 1 1 1V19a3 3 0 0 1-3 3H6.25a3 3 0 0 1-3-3V5a3 3 0 0 1 3-3z","blue",0],["M7.25 14h9.5M7.25 18h6","paper",1.6],["M14.25 3.1c0-.9 1-1.3 1.7-.7l4.3 4.9c.6.7.2 1.7-.7 1.7h-3.8a1.5 1.5 0 0 1-1.5-1.5z","sky",0]],
  trash: [["M4.75 9h14.5l-.9 10.2A2.8 2.8 0 0 1 15.6 21.75H8.4a2.8 2.8 0 0 1-2.8-2.55z","slate",0],["M9.75 12.75l.25 5M14.25 12.75l-.25 5","paper",1.6],["M9.5 1.9h5c.6 0 1.1.3 1.4.8l.5 1.05h3.35a1.5 1.5 0 0 1 1.5 1.5v.75a1.5 1.5 0 0 1-1.5 1.5H4.25A1.5 1.5 0 0 1 2.75 6v-.75a1.5 1.5 0 0 1 1.5-1.5H7.6l.5-1.05c.3-.5.8-.8 1.4-.8z","coral",0]],
  refresh: [["M20 12.5a8 8 0 1 1-2.6-6.4","slate",2.8],["M20.5 2.75v6h-6","green",2.8]],
  upload: [["M3.5 15.5V18A2.5 2.5 0 0 0 6 20.5h12a2.5 2.5 0 0 0 2.5-2.5v-2.5","slate",2.7],["M12 15.5V4M7.75 8L12 3.75 16.25 8","blue",2.7]],
  download: [["M3.5 14.5v3a3.25 3.25 0 0 0 3.25 3.25h10.5a3.25 3.25 0 0 0 3.25-3.25v-3","slate",2.9],["M10.5 3.5a1.5 1.5 0 0 1 3 0v5.75h2.6c1 0 1.5 1.2.8 1.9l-4 4.2a1.25 1.25 0 0 1-1.8 0l-4-4.2c-.7-.7-.2-1.9.8-1.9h2.6z","cyan",0]],
  info: [["M2.25 12a9.75 9.75 0 1 0 19.5 0a9.75 9.75 0 1 0 -19.5 0z","slate",0],["M12 11.75v5","blue",2.8],["M10.4 7.4a1.6 1.6 0 1 0 3.2 0a1.6 1.6 0 1 0 -3.2 0z","blue",0]],
  layers: [["M11.361 12.078A1.4 1.4 0 0 1 12.639 12.078L20.188 15.949A0.9 0.9 0 0 1 20.188 17.551L12.639 21.422A1.4 1.4 0 0 1 11.361 21.422L3.812 17.551A0.9 0.9 0 0 1 3.812 15.949z","lilac",0],["M11.361 7.578A1.4 1.4 0 0 1 12.639 7.578L20.188 11.449A0.9 0.9 0 0 1 20.188 13.051L12.639 16.922A1.4 1.4 0 0 1 11.361 16.922L3.812 13.051A0.9 0.9 0 0 1 3.812 11.449z","violet",0],["M11.336 2.607A1.4 1.4 0 0 1 12.664 2.607L20.278 6.708A0.9 0.9 0 0 1 20.278 8.292L12.664 12.393A1.4 1.4 0 0 1 11.336 12.393L3.722 8.292A0.9 0.9 0 0 1 3.722 6.708z","coral",0]],
  xlsx: [["M3.05 10H6.95A0.8 0.8 0 0 1 7.75 10.8V14.2A0.8 0.8 0 0 1 6.95 15H3.05A0.8 0.8 0 0 1 2.25 14.2V10.8A0.8 0.8 0 0 1 3.05 10z","mint",0],["M10.05 10H13.95A0.8 0.8 0 0 1 14.75 10.8V14.2A0.8 0.8 0 0 1 13.95 15H10.05A0.8 0.8 0 0 1 9.25 14.2V10.8A0.8 0.8 0 0 1 10.05 10z","mint",0],["M17.05 10H20.95A0.8 0.8 0 0 1 21.75 10.8V14.2A0.8 0.8 0 0 1 20.95 15H17.05A0.8 0.8 0 0 1 16.25 14.2V10.8A0.8 0.8 0 0 1 17.05 10z","mint",0],["M3.05 16.5H6.95A0.8 0.8 0 0 1 7.75 17.3V20.7A0.8 0.8 0 0 1 6.95 21.5H4.45A2.2 2.2 0 0 1 2.25 19.3V17.3A0.8 0.8 0 0 1 3.05 16.5z","mint",0],["M10.05 16.5H13.95A0.8 0.8 0 0 1 14.75 17.3V20.7A0.8 0.8 0 0 1 13.95 21.5H10.05A0.8 0.8 0 0 1 9.25 20.7V17.3A0.8 0.8 0 0 1 10.05 16.5z","mint",0],["M17.05 16.5H20.95A0.8 0.8 0 0 1 21.75 17.3V19.3A2.2 2.2 0 0 1 19.55 21.5H17.05A0.8 0.8 0 0 1 16.25 20.7V17.3A0.8 0.8 0 0 1 17.05 16.5z","mint",0],["M4.85 2.75H19.15A2.6 2.6 0 0 1 21.75 5.35V7.7A0.8 0.8 0 0 1 20.95 8.5H3.05A0.8 0.8 0 0 1 2.25 7.7V5.35A2.6 2.6 0 0 1 4.85 2.75z","green",0]],
  pptx: [["M5.25 2.75H18.75A3 3 0 0 1 21.75 5.75V13.75A3 3 0 0 1 18.75 16.75H5.25A3 3 0 0 1 2.25 13.75V5.75A3 3 0 0 1 5.25 2.75z","slate",0],["M12 16.75v3M8 21h8","slate",2.6],["M9.25 7.76A1.1 1.1 0 0 1 10.88 6.797L14.498 8.786A1.1 1.1 0 0 1 14.498 10.714L10.88 12.703A1.1 1.1 0 0 1 9.25 11.74z","coral",0]],
  laptop: [["M3.05 10H20.95A0.8 0.8 0 0 1 21.75 10.8V17.55A3.2 3.2 0 0 1 18.55 20.75H5.45A3.2 3.2 0 0 1 2.25 17.55V10.8A0.8 0.8 0 0 1 3.05 10z","steel",0],["M5.25 3.25H18.75A3 3 0 0 1 21.75 6.25V7.7A0.8 0.8 0 0 1 20.95 8.5H3.05A0.8 0.8 0 0 1 2.25 7.7V6.25A3 3 0 0 1 5.25 3.25z","blue",0],["M4.85 5.9a0.9 0.9 0 1 0 1.8 0a0.9 0.9 0 1 0 -1.8 0zM7.85 5.9a0.9 0.9 0 1 0 1.8 0a0.9 0.9 0 1 0 -1.8 0z","paper",0]],
  card: [["M5.75 2h10A2.75 2.75 0 0 1 18.5 4.75V20.9c0 .7-.8 1.1-1.4.7L15 20.2l-2.2 1.4a1 1 0 0 1-1.1 0L9.5 20.2l-2.2 1.4a1 1 0 0 1-1.1 0L4.3 20.4A3 3 0 0 1 3 18V4.75A2.75 2.75 0 0 1 5.75 2z","slate",0],["M7 6.75h7.5M7 10.5h3.5","paper",1.6],["M10.75 15.25a5.5 5.5 0 1 0 11 0a5.5 5.5 0 1 0 -11 0z","amber",0],["M18 13.3a2.4 2.4 0 1 0 0 3.9M13.4 14.6h3M13.4 16.1h3","paper",1.2]],
  box: [["M4.05 3H19.95A1.8 1.8 0 0 1 21.75 4.8V6.7A1.8 1.8 0 0 1 19.95 8.5H4.05A1.8 1.8 0 0 1 2.25 6.7V4.8A1.8 1.8 0 0 1 4.05 3z","amber",0],["M4.3 10H19.7A0.8 0.8 0 0 1 20.5 10.8V18.2A2.8 2.8 0 0 1 17.7 21H6.3A2.8 2.8 0 0 1 3.5 18.2V10.8A0.8 0.8 0 0 1 4.3 10z","slate",0],["M9.5 13.75h5","paper",2]]
};
const shapes = {
 lock:'M5 10h14v11H5zM8 10V7a4 4 0 0 1 8 0v3M12 14v3',
 close:'M6 6l12 12M6 18L18 6',plus:'M12 5v14M5 12h14',right:'M9 6l6 6-6 6',down:'M6 9l6 6 6-6',back:'M19 12H5l6-6m-6 6 6 6',
};
let markId = 0;
function drawing(name, tint) {
  if(name==='brand') {
    // The Arco n from assets/nodalia-mark.svg. The cloud replaces only its lower node.
    const id='cloud-node-'+(++markId);
    return `<svg viewBox="0 0 590 590" class="nodalia" aria-hidden="true">
      <defs><linearGradient id="${id}" x1="0" y1="0" x2="1" y2="0.35">
        <stop stop-color="#46c7dd"/><stop offset="1" stop-color="#8269fa"/>
      </linearGradient></defs>
      <g transform="translate(-45 566) scale(1 -1)">
        <path fill="currentColor" d="M217 0H51V535H217V490Q232 503 248.0 516.0Q264 529 286.0 537.5Q308 546 343 546Q408 546 458.5 513.5Q509 481 538.0 423.5Q567 366 567 292V209H401V292Q401 343 384.5 376.0Q368 409 343 409Q315 409 289.0 405.5Q263 402 243.5 396.0Q224 390 217 383Z"/>
        <path fill="url(#${id})" d="M388 0Q319 0 319 59Q319 119 389 119Q413 167 467 167Q534 167 551 103Q621 104 621 52Q621 0 554 0Z"/>
      </g></svg>`;
  }
  if(!Object.hasOwn(suite,name))return '<svg viewBox="0 0 24 24"><path d="'+shapes[name]+'"/></svg>';
  const svg=suite[name].map(([d,token,w])=>{
    const color='var(--icon-'+(tint && token==='blue'?tint:token)+')';
    return '<path d="'+d+'" '+(w?'stroke="'+color+'" stroke-width="'+w+'" fill="none"':'fill="'+color+'"')+'/>';
  });
  return '<svg viewBox="0 0 24 24" class="nodalia">'+svg.join('')+'</svg>';
}
function el(tag, text, cls) {
  const node=document.createElement(tag);
  if(text!==undefined) node.textContent=text;
  if(cls) node.className=cls;
  return node;
}
function icon(name, node=el('i')) {
  node.dataset.icon=name;
  node.setAttribute('aria-hidden','true');
  node.innerHTML=drawing(name);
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
const titles={files:'Mis archivos', sharing:'Compartidos', history:'Versiones',trashbox:'Papelera',pair:'Vincular aplicación',account:'Mi cuenta','personal-cloud':'Integraciones',plans:'Planes'};
function menu(open) {
  byId('menu').hidden=!open;
  byId('profile').setAttribute('aria-expanded',String(open));
}
byId('profile').onclick=()=>menu(byId('menu').hidden);
document.addEventListener('click',e=>{if(!e.target.closest('.user-wrap'))menu(false)});
document.addEventListener('keydown',e=>{if(e.key==='Escape'&&!byId('menu').hidden){e.preventDefault();menu(false);byId('profile').focus()}});
function go(next) {
  menu(false);
  if(!session || !Object.hasOwn(titles,next)) return;
  if(next!=='account') hideKey();
  if(next!=='files'){requestId++;closePreview()}
  if(next!=='sharing') clearInvitation();
  if(next!=='personal-cloud')integrations.leave();
  view=next;
  document.querySelectorAll('.view').forEach(n=>n.hidden=n.id!==view);
  document.querySelectorAll('nav button').forEach(b=>{
    if(b.dataset.go===view)b.setAttribute('aria-current','page');
    else b.removeAttribute('aria-current');
  });
  byId('crumb').textContent=titles[next];
  if(next==='files'){
    closePreview();
    byId('listing').replaceChildren();
    byId('empty').hidden=true;
    run(()=>browse(directory));
  }
  if(next==='personal-cloud')integrations.home();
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
  integrations.reset();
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
  integrations.profile(p);
  if(first&&!['#archivos','#vincular'].includes(location.hash))go(integrations.returning()?'personal-cloud':'files');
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
    integrations.reference(byId('url').value.trim());
    byId('status').textContent = byId('url').value.trim()?'Dirección guardada.':'Dirección eliminada.';
  });
};
byId('logout').onclick = () => run(async () => {
  try { await api('logout'); } finally { clearSession(); }
});
run(async () => {
  integrations.init();
  registration = (await api('settings')).registration;
  form();
  if (session) {
    await show();
    await integrations.complete();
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
  const types={folder:'folder',xlsx:'xlsx',ods:'xlsx',csv:'xlsx',pptx:'pptx',odp:'pptx',trama:'layers'};

  const tints={pdf:'red',txt:'slate',md:'slate',dxf:'teal'};
  mark.innerHTML=drawing(Object.hasOwn(types,ext)?types[ext]:'file',Object.hasOwn(tints,ext)?tints[ext]:null);
  return mark;
}
function normalized(text) {
  // Keep ñ distinct while matching stressed vowels with an ordinary keyboard.
  return text.toLocaleLowerCase('es').normalize('NFD').replace(/[\u0301\u0308]/g,'').normalize('NFC');
}
function filter() {
  const q=normalized(byId('query').value.trim());
  let matches=0;
  for(const row of byId('listing').children) {
    row.hidden=!row.dataset.name.includes(q);
    if(!row.hidden)matches++;
  }
  if(current&&!normalized(current.name).includes(q))closePreview();
  byId('empty').hidden=matches!==0;
  byId('empty-message').textContent=matches?'':q?'No hay coincidencias en esta carpeta.':'Carpeta vacía';
  byId('clear-search').hidden=!q;
}
byId('query').oninput=filter;
byId('clear-search').onclick=()=>{
  byId('query').value='';
  filter();
  byId('query').focus();
};
function dismissPreview() {
  const row=byId('listing').querySelector('[aria-pressed=true]');
  closePreview();
  row?.focus();
}
byId('close-preview').onclick=dismissPreview;
document.addEventListener('keydown',e=>{
  if(e.defaultPrevented||view!=='files'||byId('home').hidden||editor.open||!byId('menu').hidden)return;
  if((e.ctrlKey||e.metaKey)&&!e.altKey&&!e.shiftKey&&e.key.toLowerCase()==='f'){
    e.preventDefault();
    byId('query').focus();
    byId('query').select();
  } else if(e.key==='Escape' && current && !(e.target===byId('query')&&e.target.value)){
    e.preventDefault();
    dismissPreview();
  }
});
function breadcrumb(path) {
  const destination=byId('location');
  destination.replaceChildren();
  const segments=path.slice(5).split('/').filter(Boolean);
  let link='/dav/';
  for(let n=0;n<=segments.length;n++){
    if(n) {
      destination.append(icon('right'));
      link+=segments[n-1]+'/';
    }
    const label=n?decodeURIComponent(segments[n-1]):'Todos los archivos';
    if(n===segments.length) {
      destination.append(el('span',label));
    } else {
      const target=link;
      const button=el('button',label,'link');
      button.onclick=()=>run(()=>browse(target));
      destination.append(button);
    }
  }
}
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
  breadcrumb(path);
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
    row.dataset.name=normalized(f.name);
    label.append(fileMark(f.ext),el('span',f.name));
    if(f.access)label.append(icon('people'));
    button.append(label,el('small',f.date),el('small',f.folder?'—':size(f.bytes)));
    button.setAttribute('aria-label',f.name);
    if(!f.folder)button.setAttribute('aria-pressed','false');
    button.onclick=()=>run(()=>f.folder?browse(f.href):preview(f,button));
    row.append(button);
    listing.append(row);
  }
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
  byId('send-copy').hidden=!!f.access||!f.tag||f.bytes>64000000;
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
  if(f.tag&&download.headers.get('ETag')!==f.tag)throw new Error('412');
  if(Number(download.headers.get('Content-Length'))>64000000)throw new Error('413');
  const blob=await download.blob();
  if(blob.size!==f.bytes)throw new Error('412');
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

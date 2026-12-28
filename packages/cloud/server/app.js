'use strict';
const byId = id => document.getElementById(id);
let session = sessionStorage.getItem('session') || '';
let registration = false;
const messages = {412:'Ya existe un archivo con ese nombre. Cámbialo antes de subirlo.',413:'El navegador admite archivos de hasta 64 MB.',507:'No queda espacio suficiente.',400:'Revisa los datos del formulario.',401:'Comprueba tus credenciales o vuelve a iniciar sesión.',403:'Esta función está desactivada en este servidor.',409:'El nombre ya existe o hay una operación pendiente.',429:'Espera unos segundos antes de volver a intentarlo.'};
function run(task) {
  byId('status').textContent = '';
  task().catch(error => {
    byId('status').textContent = messages[error.message] || 'No se pudo completar la operación. Prueba de nuevo.';
    if (error.message === '401') clearSession();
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
  byId('pairing').open = false;
  byId('devices').replaceChildren();
  byId('url').value = '';
  byId('files').open = false;
  byId('listing').replaceChildren();
  byId('upload').value = '';
  directory = '/dav/';
  sessionStorage.removeItem('session');
  session = '';
  hideKey();
  byId('home').hidden = true;
  byId('auth').hidden = false;
  form();
}
function form() {
  const create = registration && location.hash === '#crear';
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
  byId('auth').hidden = true;
  byId('home').hidden = false;
  byId('title').textContent = p.name;
  openSection();
  byId('usage').textContent = (p.used/1e9).toLocaleString('es') + ' GB de ' + (p.quota/1e9).toLocaleString('es') + ' GB';
  byId('bar').value = Math.min(1, p.used/Math.max(1,p.quota));
  if (!byId('url').value) byId('url').value = p.personal;
  byId('plans').hidden = !p.billing;
  byId('offers').hidden = p.plan !== 'free';
  byId('portal').hidden = !p.customer;
  byId('devices').replaceChildren();
  for (const user of p.devices) {
    const row = document.createElement('li');
    row.textContent = (p.labels?.[user] || 'WebDAV') + ' · ' + user;
    const revoke = document.createElement('button');
    revoke.className = 'minor';
    revoke.textContent = 'Revocar';
    revoke.onclick = () => run(async () => { await api('revoke',{user}); hideKey(); await show(); });
    row.append(revoke);
    byId('devices').append(row);
  }
}
function openSection() {
  if (location.hash === '#archivos') {
    byId('files').open = true;
    byId('files').querySelector('summary').focus();
    history.replaceState(null,'','/cuenta/');
  }
  if (location.hash === '#vincular') {
    byId('pairing').open = true;
    byId('code').focus();
    history.replaceState(null,'','/cuenta/');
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
  const result = await api('device');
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
for (const button of document.querySelectorAll('[data-plan],#portal')) {
  button.onclick = () => run(async () => {
    const plan = button.dataset.plan;
    const result = await api(plan ? 'checkout' : 'portal', plan ? {plan} : {});
    const url = new URL(result.url);
    if (!['https://checkout.stripe.com','https://billing.stripe.com'].includes(url.origin)) throw new Error('Stripe');
    location.assign(url.href);
  });
}
byId('logout').onclick = () => run(async () => {
  try { await api('logout'); } finally { clearSession(); }
});
run(async () => {
  registration = (await api('settings')).registration;
  form();
  if (session) {
    await show();
    if (!byId('plans').hidden && !byId('portal').hidden) {
      await api('refresh');
      await show();
    }
  }
});

let directory = '/dav/';
async function dav(path, method, body) {
  if (!path.startsWith('/dav/') || !session) throw new Error('401');
  const headers = {Authorization:'Bearer ' + session};
  if (method === 'PROPFIND') headers.Depth = '1';
  if (method === 'PUT') headers['If-None-Match'] = '*';
  const response = await fetch(path,{method,headers,body,credentials:'omit',cache:'no-store',redirect:'error'});
  if (!response.ok) throw new Error(String(response.status));
  return response;
}
async function browse(path) {
  const opening = session;
  const response = await dav(path, 'PROPFIND');
  const xml = new DOMParser().parseFromString(await response.text(), 'application/xml');
  if (opening !== session) return;
  directory = path;
  byId('parent').hidden = path === '/dav/';
  byId('location').textContent = decodeURIComponent(path.slice(4));
  const listing = byId('listing');
  listing.replaceChildren();
  for (const entry of xml.getElementsByTagNameNS('DAV:', 'response')) {
    const href = entry.getElementsByTagNameNS('DAV:', 'href')[0].textContent;
    if (href === path || !href.startsWith(path)) continue;
    const folder = href.endsWith('/');
    const name = decodeURIComponent(href.slice(path.length).replace(/\/$/, ''));
    if (!name || name.includes('/') || name === '..' || name === '.') continue;
    const row = document.createElement('li');
    const button = document.createElement('button');
    button.className = 'minor';
    button.textContent = name + (folder ? '/' : '');
    button.onclick = () => run(async () => {
      if (folder) return browse(href);
      const size = Number(entry.getElementsByTagNameNS('DAV:', 'getcontentlength')[0].textContent);
      if (size > 64000000) throw new Error('413');
      const download = await dav(href, 'GET');
      if (Number(download.headers.get('Content-Length')) > 64000000) throw new Error('413');
      const link = document.createElement('a');
      link.href = URL.createObjectURL(await download.blob());
      link.download = name;
      link.click();
      setTimeout(() => URL.revokeObjectURL(link.href), 30000);
    });
    row.append(button);
    listing.append(row);
  }
  if (!listing.childElementCount) listing.textContent = 'Carpeta vacía';
}
byId('files').ontoggle = () => {
  if (byId('files').open) run(() => browse(directory));
};
byId('parent').onclick = () => run(() => browse(directory.slice(0,-1).slice(0,directory.slice(0,-1).lastIndexOf('/') + 1)));
byId('upload').onchange = event => run(async () => {
  const file = event.target.files[0];
  event.target.value = '';
  if (!file) return;
  if (file.size > 64000000) throw new Error('413');
  const target = directory;
  await dav(target + encodeURIComponent(file.name), 'PUT', file);
  await browse(target);
});

let review = '';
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

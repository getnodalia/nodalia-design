'use strict';
const byId = id => document.getElementById(id);
let session = sessionStorage.getItem('session') || '';
let registration = false;
const messages = {400:'Revisa los datos del formulario.',401:'Comprueba tus credenciales o vuelve a iniciar sesión.',403:'Esta función está desactivada en este servidor.',409:'El nombre ya existe o hay una operación pendiente.',429:'Espera unos segundos antes de volver a intentarlo.'};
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
  const p = await api('profile');
  byId('auth').hidden = true;
  byId('home').hidden = false;
  byId('title').textContent = p.name;
  byId('usage').textContent = (p.used/1e9).toLocaleString('es') + ' GB de ' + (p.quota/1e9).toLocaleString('es') + ' GB';
  byId('bar').value = Math.min(1, p.used/Math.max(1,p.quota));
  byId('url').value = p.personal;
  byId('plans').hidden = !p.billing;
  byId('offers').hidden = p.plan !== 'free';
  byId('portal').hidden = !p.customer;
  byId('devices').replaceChildren();
  for (const user of p.devices) {
    const row = document.createElement('li');
    row.textContent = user;
    const revoke = document.createElement('button');
    revoke.className = 'minor';
    revoke.textContent = 'Revocar';
    revoke.onclick = () => run(async () => { await api('revoke',{user}); hideKey(); await show(); });
    row.append(revoke);
    byId('devices').append(row);
  }
}
window.onhashchange = form;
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
      history.replaceState(null,'','/cuenta/');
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

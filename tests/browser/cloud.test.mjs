// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict';
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from 'playwright-core';

const cwd = fileURLToPath(new URL('../../packages/cloud/server/', import.meta.url));

test('Nodalia Cloud · local registration, device access and revocation', async t => {
  const tmp = mkdtempSync(join(tmpdir(), 'nodalia-test-'));
  t.after(() => rmSync(tmp, {recursive: true, force: true}));
  const server = spawn('python3', ['-u', '-c', [
    'import server, storage, sys',
    'storage.initialize(sys.argv[1])',
    'with server.Server(("127.0.0.1", 0), sys.argv[1], True) as s:',
    '    print(s.origin)',
    '    s.serve_forever()',
  ].join('\n'), join(tmp, 'data.db')], { cwd, stdio: ['ignore', 'pipe', 'inherit'] });
  t.after(() => server.kill());
  const origin = await Promise.race([
    new Promise((resolve, reject) => {
      server.once('error', reject);
      server.stdout.once('data', chunk => resolve(chunk.toString().trim()));
    }),
    sleep(10000, null, {ref:false}).then(() => { throw new Error('Cloud startup timeout'); }),
  ]);
  assert.match(origin, /^http:\/\/127\.0\.0\.1:\d+$/);
  const browser = await chromium.launch();
  t.after(() => browser.close());
  const page = await browser.newPage({viewport: {width: 390, height: 840}});
  page.setDefaultTimeout(8000);
  const errors = [];
  page.on('pageerror', err => errors.push(err.message));
  await page.goto(origin + '/cuenta/#crear');
  await page.locator('#name').fill('prueba');
  await page.locator('#password').fill('local-test-account');
  await page.getByRole('button', {name:'Crear cuenta'}).click();
  await page.locator('#profile').click();
  await page.locator('#menu [data-go="account"]').click();
  await page.locator('#account summary').click();
  await page.getByText('Generar clave de dispositivo').click();
  await page.locator('#credentials').waitFor();
  const [, user, key] = (await page.locator('#result').textContent()).split('\n').map(s => s.split(': ')[1]);
  const headers = {Authorization: 'Basic ' + Buffer.from(user + ':' + key).toString('base64')};
  const url = origin + '/dav/informe.docx';
  assert.equal((await fetch(url, {method:'PUT', headers, body:'prueba'})).status, 201);
  assert.equal(await (await fetch(url, {headers})).text(), 'prueba');
  assert.equal(await page.locator('#plans').isVisible(), false);
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  await page.goto(origin + '/cuenta/#archivos');
  await page.locator('#files').waitFor();
  await page.getByRole('button', {name:'informe.docx'}).waitFor();
  await page.locator('#upload').setInputFiles({
    name:'otro.xlsx', mimeType:'application/octet-stream', buffer:Buffer.from('desde la web')
  });
  await page.getByRole('button', {name:'otro.xlsx'}).waitFor();
  assert.equal(await (await fetch(origin + '/dav/otro.xlsx', {headers})).text(), 'desde la web');
  page.on('dialog', dialog => dialog.accept());
  const tag = (await fetch(url, {method:'HEAD', headers})).headers.get('ETag');
  assert.equal((await fetch(url, {method:'PUT', headers:{...headers, 'If-Match':tag}, body:'cambio'})).status, 204);
  await page.locator('nav [data-go="history"]').click();
  await page.locator('#versions').getByText('Restaurar', {exact:true}).waitFor();
  const restored = page.waitForResponse(r => r.url().endsWith('/archive/list') && r.status() === 200);
  await page.locator('#versions').getByText('Restaurar', {exact:true}).click();
  await restored;
  assert.equal(await (await fetch(url, {headers})).text(), 'prueba');
  const row = page.getByRole('button', {name:'otro.xlsx',exact:true});
  await page.locator('nav [data-go="files"]').click();
  await row.click();
  const deleted = page.waitForResponse(r => r.url().endsWith('/archive/trash') && r.status() === 200);
  await page.locator('#discard').click();
  await deleted;
  await page.locator('nav [data-go="trashbox"]').click();
  await page.locator('#trash').getByText('Restaurar', {exact:true}).waitFor();
  assert.equal((await fetch(origin + '/dav/otro.xlsx', {headers})).status, 404);
  await page.locator('#trash').getByText('Restaurar', {exact:true}).click();
  await page.locator('#trash').getByText('Papelera vacía').waitFor();
  await page.locator('nav [data-go="files"]').click();
  await row.waitFor();
  assert.equal(await (await fetch(origin + '/dav/otro.xlsx', {headers})).text(), 'desde la web');
  const guest = await browser.newPage();
  guest.setDefaultTimeout(8000);
  await guest.goto(origin + '/cuenta/#crear');
  await guest.locator('#name').fill('colega');
  await guest.locator('#password').fill('local-test-account-2');
  await guest.getByRole('button', {name:'Crear cuenta'}).click();
  await guest.locator('#home').waitFor();
  await row.click();
  await page.locator('#share-file').click();
  await page.locator('#guest').fill('colega');
  await page.locator('#role').selectOption('edit');
  await page.getByText('Enviar invitación').click();
  await page.locator('#grants li').waitFor();
  await guest.locator('nav [data-go="sharing"]').click();
  await guest.getByText('Aceptar', {exact:true}).click();
  await guest.locator('#grants').getByText('Salir', {exact:true}).waitFor();
  await guest.locator('nav [data-go="files"]').click();
  await guest.locator('#listing').getByText(/otro.xlsx/).waitFor();
  await page.getByText('Retirar acceso').click();
  await page.locator('#grants li').waitFor({state:'detached'});
  await guest.close();
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  await page.locator('#profile').click();
  await page.locator('#menu [data-go="account"]').click();
  await page.getByRole('button', {name:'Revocar', exact:true}).click();
  await page.locator('#devices li').waitFor({state:'detached'});
  assert.equal((await fetch(url, {headers})).status, 401);
  const link = async (step, data) => {
    const response = await fetch(origin + '/cuenta/api/link/' + step, {
      method: 'POST', headers: {'Content-Type':'application/json', Origin:origin}, body:JSON.stringify(data),
    });
    assert.equal(response.status, 200);
    return response.json();
  };
  const challenge = await link('begin', {app:'launcher'});
  const device = {device_code:challenge.device_code};
  await page.goto(origin + '/cuenta/#vincular');
  await page.locator('#pair').waitFor();
  await page.locator('#code').fill(challenge.user_code);
  await page.getByText('Revisar solicitud').click();
  await page.locator('#approve').waitFor();
  assert.equal((await link('check', device)).state, 'pending');
  await page.locator('#approve').click();
  await page.getByText(/Autorizado/).waitFor();
  const approval = await link('check', device);
  assert.equal(approval.name, 'prueba');
  const grant = await link('finish', {...device, name:approval.name});
  const auth = 'Basic ' + Buffer.from(grant.user + ':' + grant.token).toString('base64');
  assert.equal((await fetch(url, {headers:{Authorization:auth}})).status, 200);
  assert.equal((await page.content()).includes(grant.token), false);
  await page.locator('#profile').click();
  await page.getByText('Cerrar sesión').click();
  await page.locator('#auth').waitFor();
  assert.deepEqual(errors, []);
});

test('Nodalia Cloud · Python protocol and folder integration', () => {
  execFileSync('python3', ['-m', 'unittest', '-v'], {cwd, stdio:'inherit', timeout:90000});
});

test('Nodalia Cloud · fresh Compose volume survives restart', t => {
  if (spawnSync('docker', ['compose', 'version']).status !== 0) {
    t.skip('Docker Compose v2 required for container integration');
    return;
  }
  execFileSync('sh', ['test_docker.sh'], {cwd, stdio:'inherit', timeout:240000});
});

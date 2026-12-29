// SPDX-License-Identifier: MIT
// Private preview fixtures. Always use an ephemeral loopback server and generated accounts.
import assert from 'node:assert/strict';
import test from 'node:test';
import { spawn } from 'node:child_process';
import { mkdtempSync, rmSync, mkdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright-core';

const cwd = fileURLToPath(new URL('../../packages/cloud/server/', import.meta.url));
const seed = String.raw`
import accounts, server, storage, sys, io, time, recovery
file = sys.argv[1]
storage.initialize(file)
s = server.Server(("127.0.0.1",0),file,True)
for user in ["atlas","brisa","norte","ala"]:
    accounts.login(file, {"name":user,"password":"temporary-preview-only"}, True)
with storage.transaction(file,True) as db:
    def write(path, data, age):
        body = io.BytesIO(data)
        body.seek(0,2)
        storage.change(db,"atlas",path,"PUT",{},body)
        db.execute("UPDATE nodes SET changed=? WHERE space=? AND path=?", (int(time.time())-86400*age,"atlas",path))
    def invite(path, who, role, accepted):
        tag = storage.get(db,"atlas",path)["tag"]
        result = recovery.share(db,"atlas","invite",{"guest":who,"role":role,"tag":tag,"path":path})
        if accepted:
            recovery.share(db,who,"accept",result)
    for folder in ("Diseños","Referencias"):
        storage.change(db,"atlas",folder,"MKCOL",{})
    storage.change(db,"atlas","Diseños/Ala 04","MKCOL",{})
    write("Diseños/Ala 04/Larguero.dxf",bytes(74000),1)
    write("Boceto inicial.dxf",bytes(342000),6)
    storage.change(db,"atlas","Boceto inicial.dxf","DELETE",{})
    write("Ensayo antiguo.pdf",bytes(1050000),5)
    storage.change(db,"atlas","Ensayo antiguo.pdf","DELETE",{})
    write("Memoria del ala.docx", bytes(810000), 3)
    write("Memoria del ala.docx", bytes(930000), 2)
    write("Cálculo de cargas.xlsx", bytes(352000), 2)
    write("Cálculo de cargas.xlsx", bytes(384000), 1)
    write("Perfil alar.pdf", bytes(2300000), 3)
    write("Revisión de diseño.pptx", bytes(4800000), 2)
    write("Notas de vuelo.txt", b"Primer vuelo", 3)
    write("Notas de vuelo.txt", """Notas de vuelo

Ala experimental   /   Serie 04

En el primer vuelo de la mañana, el viento apenas movía la manga. El avión se mantuvo estable durante el viraje sobre el valle.

Para el próximo ensayo

01   Revisar la incidencia del ala.
02   Comparar los datos de presión.
03   Preparar la segunda pasada.

La próxima sesión será al amanecer.""".encode(), 0)
    invite("Memoria del ala.docx","brisa","edit",True)
    invite("Notas de vuelo.txt","norte","edit",True)
    invite("Perfil alar.pdf","ala","read",False)
    db.execute("UPDATE snapshots SET created=created-rowid*12345")
print(s.origin,flush=True)
s.serve_forever()
`;

test('Cloud account screens and conditional web editing on an isolated instance', {timeout: 60000}, async t=>{
  const tmp=mkdtempSync(join(tmpdir(),'nodalia-preview-'));
  t.after(()=>rmSync(tmp,{recursive:true,force:true}));
  const server=spawn('python3',['-u','-c',seed,join(tmp,'test.sqlite')], {cwd,stdio:['ignore','pipe','inherit']});
  t.after(()=>server.kill());
  const origin=await new Promise((ok,fail)=>{
    server.once('error',fail);
    server.once('exit',()=>fail(new Error('Preview exited')));
    server.stdout.once('data',chunk=>ok(chunk.toString().trim()));
  });
  assert.match(origin,/^http:\/\/127\.0\.0\.1:\d+$/);
  const browser=await chromium.launch();
  t.after(()=>browser.close());
  const page=await browser.newPage({viewport:{width:1376,height:898},deviceScaleFactor:1.5,locale:'es-ES'});
  const errors=[];
  page.on('pageerror',e=>errors.push(e.message));
  page.setDefaultTimeout(7500);
  // Only test plans are visible. Never call a payment provider.
  await page.route('**/*',async route=>{
    const url=new URL(route.request().url());
    if(url.origin!==origin||url.pathname.endsWith('/checkout')||url.pathname.endsWith('/portal'))return route.abort();
    if(url.pathname==='/cuenta/api/profile'){
      const response=await route.fetch();
      const p=await response.json();
      return route.fulfill({response,json:{...p,billing:true,used:638000000,devices:['demo-001','demo-002','demo-003'],labels:{'demo-001':'Nodalia Launcher','demo-002':'Letra','demo-003':'Nodalix'}}});
    }
    await route.continue();
  });
  const dir=process.env.GITHUB_EVENT_NAME==='pull_request'
    ? fileURLToPath(new URL('../../apps/catalog/dist/cloud-preview/',import.meta.url)) : tmp;
  mkdirSync(dir,{recursive:true});
  async function capture(name) {
    await page.mouse.move(3,3);
    await page.evaluate(()=>document.fonts.ready);
    assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),name);
    await page.screenshot({path:join(dir,'Nodalia-'+name+'.png'),fullPage:true,animations:'disabled'});
  }
  const go=key=>page.locator('nav [data-go="'+key+'"]').click();
  const select=async()=>{
    await page.getByRole('button',{name:'Notas de vuelo.txt',exact:true}).click();
    await page.locator('#open-text').waitFor();
  };
  await page.goto(origin+'/cuenta/#crear');
  await page.locator('#submit:enabled').waitFor();
  await capture('Registro');
  await page.setViewportSize({width:390,height:844});
  await capture('RegistroMovil');
  await page.setViewportSize({width:1376,height:898});
  await page.locator('#switch').click();
  await page.getByRole('button',{name:'Iniciar sesión',exact:true}).waitFor();
  await capture('Acceso');
  await page.locator('#name').fill('atlas');
  await page.locator('#password').fill('temporary-preview-only');
  await page.locator('#submit').click();
  await page.locator('#home').waitFor();
  await select();
  await capture('Archivos');
  await page.keyboard.press('Escape');
  assert.equal(await page.locator('#preview').isVisible(),false);
  assert.equal(await page.evaluate(()=>document.activeElement?.getAttribute('aria-label')),'Notas de vuelo.txt');
  await page.keyboard.press('Control+f');
  assert.equal(await page.evaluate(()=>document.activeElement?.id),'query');
  await page.keyboard.type('calculo');
  assert.deepEqual(await page.locator('#listing li:visible button').evaluateAll(items=>items.map(b=>b.ariaLabel)),['Cálculo de cargas.xlsx']);
  await page.locator('#query').fill('sin resultado');
  await page.locator('#clear-search').waitFor();
  await capture('Busqueda');
  await page.locator('#clear-search').click();
  assert.equal(await page.locator('#query').inputValue(),'');
  await page.getByRole('button',{name:'Diseños',exact:true}).click();
  await page.getByRole('button',{name:'Ala 04',exact:true}).click();
  await page.getByRole('button',{name:'Larguero.dxf',exact:true}).click();
  await page.locator('#close-preview').waitFor();
  await capture('Carpeta');
  await page.locator('#close-preview').click();
  await page.locator('#location button').first().click();
  await select();
  await page.emulateMedia({colorScheme:'dark'});
  await capture('Oscuro');
  await page.emulateMedia({colorScheme:'light'});
  await page.locator('#open-text').click();
  await page.locator('#content').press('Control+End');
  await page.keyboard.type(' ');
  await page.keyboard.press('Control+s');
  await page.getByText('Guardado en la nube',{exact:true}).waitFor();
  await capture('Editor');
  await page.locator('#editor form button').click();
  await page.locator('#share-file').click();
  await page.locator('#grants li').first().waitFor();
  await page.locator('#role').selectOption('edit');
  await page.locator('#guest').fill('orion');
  await page.locator('#source').click();
  await capture('Colaboracion');
  await go('history');
  await page.locator('#versions li').first().waitFor();
  await capture('Versiones');
  await go('trashbox');
  await page.locator('#trash li').first().waitFor();
  await capture('Papelera');
  await go('files');
  await select();
  await page.locator('#profile').click();
  await capture('Menu');
  await page.locator('#menu [data-go="plans"]').click();
  await capture('Planes');
  await go('account');
  await capture('Cuenta');
  await go('personal-cloud');
  await capture('NubePropia');
  await go('files');
  await page.setViewportSize({width:390,height:844});
  await page.locator('#listing li').first().waitFor();
  for (const width of [320,360,390]) {
    await page.setViewportSize({width,height:844});
    assert.ok(await page.locator('nav button:visible').evaluateAll(tabs=>tabs.length===4 &&
      tabs.every(b=>b.scrollWidth<=b.clientWidth+1)), 'mobile tabs '+width);
  }
  await capture('Movil');
  await page.locator('#profile').click();
  await page.locator('#menu [data-go="plans"]').click();
  await capture('PlanesMovil');
  await page.locator('#profile').click();
  await capture('MenuMovil');
  assert.deepEqual(errors,[]);
});

// SPDX-License-Identifier: MIT
// The server owns OAuth. A directory handle, when available, never leaves the browser.
const integrations = (() => {
  const sources = {
    google: ['Google Drive','Archivos creados con Nodalia o autorizados para la aplicación. Envíos de hasta 5 MB.'],
    dropbox: ['Dropbox','Archivos de la carpeta de Nodalia en Dropbox.'],
    icloud: ['iCloud Drive','Elige la carpeta de iCloud Drive en Finder o en iCloud para Windows.'],
    onedrive: ['OneDrive','Archivos de la carpeta de Nodalia en OneDrive.'],
    nextcloud: ['Nextcloud','Elige tu carpeta local de Nextcloud.'],
    box: ['Box','Elige una carpeta de Box Drive en este equipo.'],
    owncloud: ['ownCloud','Elige una carpeta sincronizada por el cliente de ownCloud.'],
    webdav: ['WebDAV','Puedes usar una unidad montada o una carpeta sincronizada por tu equipo.']
  };
  // Standalone vector identifiers, with no remote fonts, badges or tracking calls.
  const art = {
    google:'<path fill="#00ac47" d="M8 2l4 7-4 7H0z"/><path fill="#ffba00" d="M16 2l8 14h-8l-4-7z"/><path fill="#2684fc" d="M8 16h8l4 6H4z"/><path fill="#0066da" d="M0 16h8l-4 6z"/><path fill="#ea4335" d="M16 16h8l-4 6z"/><path fill="#00832d" d="M8 2h8l-4 7z"/>',
    dropbox:'<path fill="#1769fa" d="m6 2 6 3.8-6 3.8-6-3.8zm12 0 6 3.8-6 3.8-6-3.8zM6 9.6l6 3.8-6 3.8-6-3.8zm12 0 6 3.8-6 3.8-6-3.8zM12 14.8l6 3.8-6 3.8-6-3.8z"/>',
    icloud:'<path fill="#55b5fa" d="M7 19a6 6 0 0 1-1.6-11.8 7.5 7.5 0 0 1 14 2.3A4.9 4.9 0 0 1 18 19Z"/><path fill="#2479f4" d="M1 14c7 2 13-6 18-4.6A4.9 4.9 0 0 1 18 19H6a5.8 5.8 0 0 1-5-5"/>',
    onedrive:'<circle cx="13.8" cy="11.5" r="7.5" fill="#1448a7"/><path fill="#087dde" d="M1 16A6.2 6.2 0 0 1 10 8l11 6-7 5H6z"/><path fill="#28b6fa" d="M2 17 16 11a5.3 5.3 0 1 1 2.5 9H6a6 6 0 0 1-4-3"/>',
    nextcloud:'<g stroke="#008fd4" stroke-width="2.2" fill="none"><circle cx="12" cy="12" r="4.7"/><circle cx="4" cy="12" r="2.8"/><circle cx="20" cy="12" r="2.8"/></g>',
    box:'<g stroke="#2478ea" stroke-width="2" fill="none" stroke-linecap="round"><path d="M2 6v8m15-3 5 6m-5 0 5-6"/><circle cx="5" cy="14" r="3"/><circle cx="12.5" cy="14" r="3"/></g>',
    owncloud:'<g fill="#4a6b9b" stroke="var(--white)" stroke-width=".8"><circle cx="12" cy="9" r="5"/><circle cx="6" cy="13" r="4.5"/><circle cx="18" cy="13" r="4.5"/><circle cx="12" cy="15" r="5.5"/></g>'
  };
  const endpoints = {google:'https://accounts.google.com',dropbox:'https://www.dropbox.com',onedrive:'https://login.microsoftonline.com'};
  const folders = new Map();
  let active='', owner='', links={}, sending=null, resume=null, generation=0, busy=false, referenceUrl='';
  const route=location.pathname.match(/^\/cuenta\/connect\/(google|dropbox|onedrive)$/);
  if(route){
    const params=new URLSearchParams(location.search);
    resume={provider:route[1],state:params.get('state')||'',code:params.get('code')||''};
    history.replaceState(null,'','/cuenta/');
  }
  function mark(key){
    const node=el('span',undefined,'provider-icon');
    node.setAttribute('aria-hidden','true');
    node.innerHTML=key==='webdav'?drawing('server'):'<svg viewBox="0 0 24 24">'+art[key]+'</svg>';
    return node;
  }
  function init(){
    byId('provider-stack').replaceChildren(...['google','dropbox','icloud','onedrive'].map(mark));
    byId('integration-back').onclick=()=>{if(active)home();else go('files')};
    byId('end-list').onclick=closeList;
    byId('cancel-copy').onclick=()=>byId('copy-dialog').close('cancel');
    byId('copy-name').oninput=event=>event.target.setCustomValidity('');
    byId('send-copy').onclick=()=>{
      if(!current||current.access||!current.tag)return;
      sending=current;
      go('personal-cloud');
    };
  }
  function reset(){
    leave();
    folders.clear();
    owner='';
    links={};
    resume=null;
    referenceUrl='';
    byId('providers').replaceChildren();
  }
  function closeList(){
    if(byId('copy-dialog').open)byId('copy-dialog').close('cancel');
    byId('provider-files').hidden=true;
    byId('remote-list').replaceChildren();
    byId('more').onclick=null;
  }
  function leave(){
    generation++;
    active='';
    sending=null;
    closeList();
    busy=false;
    for(const id of ['connection-status','provider-mode','integrations-intro','folder-actions','online-actions'])
      byId(id).replaceChildren();
  }
  // Persist the selected directory on this browser only, scoped to the signed-in user.
  async function localStore(user, key, value){
    const db=await new Promise((ok,fail)=>{
      const req=indexedDB.open('nodalia-folders',1);
      req.onupgradeneeded=()=>req.result.createObjectStore('directories');
      req.onerror=()=>fail(req.error);
      req.onsuccess=()=>ok(req.result);
    });
    try {
      return await new Promise((ok,fail)=>{
        const tx=db.transaction('directories',value===undefined?'readonly':'readwrite');
        const table=tx.objectStore('directories'),id=[user,key];
        const operation=value===undefined?table.get(id):value===null?table.delete(id):table.put(value,id);
        tx.oncomplete=()=>ok(operation.result);
        tx.onabort=()=>fail(tx.error);
      });
    } finally {db.close()}
  }
  function profile(data){
    const previous=links;
    links=data.providers||{};
    referenceUrl=data.personal;
    if(data.name===owner&&view==='personal-cloud'&&!busy){
      if(!active)cards();
      else if(previous[active]?.binding!==links[active]?.binding){
        sending=null;
        home();
        message('Ha cambiado la cuenta vinculada. Vuelve a elegir el destino.');
      }
    }
    if(data.name!==owner){
      owner=data.name;
      folders.clear();
      const before=session;
      if(window.showDirectoryPicker){
        for(const key of Object.keys(sources)){
          localStore(owner,key).then(folder=>{
            if(folder&&session===before&&!folders.has(key)){
              folders.set(key,folder);
              if(view==='personal-cloud'&&!busy)active===key?open(key,false):!active&&cards();
            }
          }).catch(()=>{});
        }
      }
    }
  }
  function cards(){
    const area=byId('providers');
    area.replaceChildren();
    for(const [key,[name]] of Object.entries(sources)){
      const status=links[key];
      const saved=folders.get(key);
      const note=status?.linked?(status.enabled?'Cuenta vinculada':'Conexión pausada'):
        saved?'Carpeta · '+saved.name:
        key==='webdav'?(referenceUrl?'Dirección guardada':'Servidor propio'):
        status?.enabled?'Cuenta o carpeta':window.showDirectoryPicker?'Carpeta sincronizada':'Selector del sistema';
      const card=el('button',undefined,'provider-card');
      card.dataset.provider=key;
      const copy=el('span');
      copy.append(el('strong',name),el('small',note));
      if((status?.linked&&status.enabled)||saved)card.classList.add('configured');
      card.append(mark(key),copy,icon('right'));
      card.onclick=()=>open(key);
      area.append(card);
    }
  }
  function home(){
    generation++;
    busy=false;
    closeList();
    active='';
    byId('integrations-index').hidden=false;
    byId('connection').hidden=true;
    byId('connection-status').textContent='';
    byId('integration-back').hidden=!sending;
    byId('integrations-intro').textContent=sending?'Enviar una copia de «'+sending.name+'» a…':
      'Elige dónde están tus archivos. Tú decides qué copiar y cuándo hacerlo.';
    cards();
  }
  function message(text){byId('connection-status').textContent=text}
  function action(label,fn,kind=''){
    const button=el('button',label,kind);
    button.type='button';
    button.onclick=()=>perform(fn,button);
    return button;
  }
  async function perform(fn,button){
    if(busy)return;
    const before=session,id=generation;
    busy=true;
    if(button)button.disabled=true;
    const valid=()=>before===session&&id===generation;
    message('Un momento…');
    try{
      const result=await fn(valid);
      if(valid())message(result||'');
    }catch(error){
      if(!valid())return;
      if(error.name==='AbortError')message('');
      else if(error.name==='NotAllowedError')message('No se ha concedido acceso. Vuelve a elegir la carpeta.');
      else if(error.message==='401'){clearSession()}
      else message(({424:'Vuelve a autorizar la cuenta del proveedor.',502:'El proveedor no ha respondido. Comprueba los archivos antes de repetir una copia.',
        412:'Comprueba si ya existe una copia. Si el archivo o la cuenta han cambiado, recarga la página.',
        409:'Ya existe un archivo con ese nombre. Elige otro.',413:'El archivo supera el límite de esta transferencia.'})[error.message]||
        messages[error.message]||'No se ha completado la operación. Revisa los permisos y vuelve a intentarlo.');
    }finally{
      if(valid())busy=false;
      if(button)button.disabled=false;
    }
  }
  async function authorize(valid){
    const provider=active;
    if(sending&&!confirm('Al volver tendrás que seleccionar de nuevo el archivo. ¿Continuar?'))return;
    const r=await api('integrations/begin',{provider});
    if(!valid())return;
    const url=new URL(r.url);
    if(url.origin!==endpoints[provider])throw new Error('403');
    location.assign(url.href);
  }
  async function complete(){
    if(!resume)return;
    const payload=resume;
    resume=null;
    open(payload.provider);
    await perform(async valid=>{
      const r=await api('integrations/finish',payload);
      if(!valid())return;
      if(r.cancelled)return 'Has cancelado la autorización.';
      await show();
      if(valid()){open(payload.provider);message('Cuenta vinculada.')}
    });
  }
  async function disconnect(valid){
    const key=active;
    if(!confirm('¿Desconectar '+sources[key][0]+' de Nodalia? Se conservarán tus archivos.'))return;
    await api('integrations/disconnect',{provider:key,binding:links[key].binding});
    if(!valid())return;
    await show();
    if(valid()){open(key);message('Cuenta desconectada. Puedes retirar también el permiso desde el proveedor.')}
  }
  function open(key,focus=true){
    generation++;
    busy=false;
    active=key;
    closeList();
    message('');
    byId('integration-back').hidden=false;
    byId('connection').hidden=false;
    byId('integrations-index').hidden=true;
    const [name,info]=sources[key],status=links[key],folder=folders.get(key);
    byId('provider-mark').replaceChildren(mark(key));
    byId('provider-name').textContent=name;
    byId('provider-mode').textContent=status?.linked?(status.enabled?'Cuenta vinculada':'Conexión pausada'):
      status?.enabled?'Cuenta o carpeta':'En este dispositivo';
    byId('online-panel').hidden=!status;
    byId('provider-scope').textContent=status?.enabled?info:'Este servidor aún no tiene activada la autorización directa. Puedes utilizar el selector del sistema.';
    const online=byId('online-actions');
    online.replaceChildren();
    if(status?.enabled){
      if(status.linked){
        online.append(sending?action('Enviar a '+name,sendRemote):action('Ver archivos',v=>listRemote(v,'')));
        online.append(action('Volver a autorizar',authorize,'minor'));
      }else online.append(action('Conectar '+name,authorize));
    }
    if(status?.linked)online.append(action('Desconectar',disconnect,'minor remove'));
    byId('personal').hidden=key!=='webdav'||!!sending;
    const help=status?'Selecciona una carpeta local de '+name+' sincronizada en tu equipo.':info;
    byId('folder-help').textContent=folder?'Carpeta elegida en este navegador · '+folder.name:
      sending?(window.showSaveFilePicker?'Elige la carpeta de '+name+' en el cuadro de guardado.':
        'Descarga la copia y guárdala en '+name+' desde tu dispositivo.'):
      window.showDirectoryPicker?help+' El navegador recordará tu elección.':'Elige '+name+' desde el selector de archivos de tu dispositivo.';
    const bar=byId('folder-actions');
    bar.replaceChildren();
    if(window.showDirectoryPicker){
      if(folder){
        bar.append(sending?action('Guardar como…',saveAs):action('Examinar carpeta',v=>listFolder(folder,v)));
        bar.append(action('Olvidar carpeta',async valid=>{
          await localStore(owner,key,null);
          if(valid()){folders.delete(key);open(key);message('Carpeta olvidada. Los archivos siguen en su sitio.')}
        },'minor remove'));
      }else if(!sending)bar.append(action('Elegir carpeta',async valid=>{
        const dir=await window.showDirectoryPicker({id:'nodalia-'+key,mode:'read'});
        if(!valid())return;
        let saved=true;
        try{await localStore(owner,key,dir)}catch{saved=false}
        if(valid()){
          folders.set(key,dir);
          open(key);
          message(saved?'Carpeta vinculada en este navegador.':'La carpeta estará disponible hasta cerrar esta pestaña.');
        }
      },status?.enabled?'light':''));
    }
    if(!sending)bar.append(action('Elegir archivo…',chooseFile,bar.childElementCount||status?.enabled?'minor':''));
    else if(!folder)bar.append(action(window.showSaveFilePicker?'Guardar como…':'Descargar copia',saveAs,status?.enabled?'light':''));
    if(focus)byId('provider-name').focus();
  }
  function row(name,bytes,choose){
    const item=el('li');
    const label=identity(fileMark(name.split('.').pop().toLowerCase()),name,size(bytes));
    const button=action('Importar',choose,'minor');
    button.setAttribute('aria-label','Importar '+name);
    if(bytes>64000000){button.disabled=true;button.textContent='Más de 64 MB'}
    item.append(label,button);
    byId('remote-list').append(item);
  }
  function list(title){
    closeList();
    byId('provider-files').hidden=false;
    byId('provider-list-title').textContent=title;
    byId('more').hidden=true;
  }
  function empty(){
    return byId('remote-list').childElementCount?'':'No hay archivos compatibles en esta carpeta.';
  }
  async function listRemote(valid,page){
    const r=await api('integrations/list',{provider:active,binding:links[active].binding,page});
    if(!valid())return;
    if(!page)list('Archivos de '+sources[active][0]);
    for(const f of r.items)row(f.name,f.size,ok=>importFile(f,ok));
    byId('more').hidden=!r.next;
    byId('more').onclick=()=>perform(v=>listRemote(v,r.next),byId('more'));
    return r.next?'':empty();
  }
  async function listFolder(dir,valid){
    if(await dir.requestPermission({mode:'read'})!=='granted')throw new DOMException('','NotAllowedError');
    if(!valid())return;
    list(dir.name);
    const entries=dir.values();
    async function batch(ok){
      for(let i=0;i<50;i++){
        const step=await entries.next();
        if(!ok())return;
        if(step.done){byId('more').hidden=true;return empty()}
        const entry=step.value;
        if(entry.kind==='directory'){
          const li=el('li');
          const btn=action(entry.name,v=>listFolder(entry,v),'link');
          btn.prepend(fileMark('folder'));
          li.append(btn);
          byId('remote-list').append(li);
        }else{
          const file=await entry.getFile();
          if(!ok())return;
          row(file.name,file.size,v=>importFile(file,v));
        }
      }
      byId('more').hidden=false;
      byId('more').onclick=()=>perform(batch,byId('more'));
    }
    return batch(valid);
  }
  function chooseFile(valid){
    const input=el('input');
    input.type='file';
    input.hidden=true;
    // Keep the control attached until the system picker has returned the selection.
    const bar=byId('folder-actions');
    bar.querySelector('input[type=file]')?.remove();
    bar.append(input);
    input.oncancel=()=>input.remove();
    input.onchange=()=>{
      const f=input.files[0];
      input.remove();
      if(valid()&&f)perform(ok=>importFile(f,ok));
    };
    try{input.click()}catch(error){input.remove();throw error}
  }
  function copyName(file,destination,importing){
    const dialog=byId('copy-dialog'),field=byId('copy-name');
    byId('copy-title').textContent=(importing?'Importar a ':'Enviar a ')+destination;
    byId('copy-context').textContent=file.name+' · '+size(file.size??file.bytes);
    byId('confirm-copy').textContent=importing?'Importar':'Enviar copia';
    field.value=file.name;
    field.setCustomValidity('');
    byId('copy-form').onsubmit=event=>{
      const name=field.value.trim();
      if(!name||['.','..'].includes(name)||/[\\/\x00-\x1f]/.test(name)||new TextEncoder().encode(name).length>255){
        event.preventDefault();
        field.setCustomValidity('Elige un nombre más corto y sin barras.');
        field.reportValidity();
      }
    };
    dialog.returnValue='cancel';
    return new Promise(resolve=>{
      dialog.onclose=()=>{
        const result=dialog.returnValue==='copy'?field.value.trim():'';
        dialog.onclose=null;
        byId('copy-context').textContent=field.value='';
        resolve(result);
      };
      dialog.showModal();
      field.focus();
      field.setSelectionRange(0,field.value.lastIndexOf('.')>0?field.value.lastIndexOf('.'):field.value.length);
    });
  }
  async function importFile(file,valid){
    if(file.size>64000000)throw new Error('413');
    const name=await copyName(file,'Mis archivos',true);
    if(!name||!valid())return;
    if(file.key)await api('integrations/import',{provider:active,binding:links[active].binding,key:file.key,name});
    else await dav('/dav/'+encodeURIComponent(name),'PUT',file);
    if(!valid())return;
    directory='/dav/';
    byId('query').value='';
    await show();
    return '«'+name+'» se ha copiado en Mis archivos.';
  }
  async function sendRemote(valid){
    const f=sending,provider=active,binding=links[active].binding;
    if(provider==='google'&&f.bytes>5000000)return 'Para más de 5 MB, guarda la copia en la carpeta sincronizada.';
    const name=await copyName(f,sources[provider][0],false);
    if(!name||!valid())return;
    await api('integrations/export',{provider,binding,path:f.path,tag:f.tag,name});
    if(valid()){sending=null;home();message('Copia enviada a '+sources[provider][0]+'.')}
  }
  async function saveAs(valid){
    const f=sending;
    const target=window.showSaveFilePicker?await window.showSaveFilePicker({
      suggestedName:f.name,startIn:folders.get(active)||'documents'}):null;
    if(!valid())return;
    const r=await dav(f.href,'GET');
    if(r.headers.get('ETag')!==f.tag||Number(r.headers.get('Content-Length'))>64000000)throw new Error('412');
    const blob=await r.blob();
    if(!valid())return;
    if(blob.size!==f.bytes)throw new Error('412');
    if(target){
      const writer=await target.createWritable();
      try{await writer.write(blob);if(!valid()){await writer.abort();return}await writer.close()}
      catch(e){await writer.abort().catch(()=>{});throw e}
    }else{
      const a=el('a');
      a.href=URL.createObjectURL(blob);
      a.download=f.name;
      a.click();
      setTimeout(()=>URL.revokeObjectURL(a.href),30000);
    }
    if(valid()){sending=null;home();message(target?'Copia guardada.':'Descarga solicitada. Elige la carpeta de destino en tu dispositivo.')}
  }
  return {init,reset,leave,profile,home,complete,returning:()=>!!resume,reference:v=>{referenceUrl=v}};
})();

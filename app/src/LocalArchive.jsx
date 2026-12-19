import React,{useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
export function LocalArchive({root,perform,setPreview,refresh,notify,busy}){
 const [path,setPath]=useState(''),[layout,setLayout]=useState(''),[message,setMessage]=useState('');
 async function pick(){await perform(async()=>{const p=await invoke('pick_file',{kind:'mod'});if(p){setPath(p);setMessage('');}});}
 async function install(){await perform(async()=>{
  setMessage('');
  if(!root)throw Error('Najpierw wybierz folder launchera.');
  const frameworks=await invoke('existing_frameworks',{path:root});
  const has=(repo,luau=false)=>frameworks.some(f=>f.repository.toLowerCase()===repo&&(!luau||f.luau));
  if(['vise-plugin','vise-script'].includes(layout)&&!has('letilav0/vise',layout==='vise-script'))throw Error('Brakuje VISE lub VISE Luau. Zainstaluj zależność z katalogu.');
  if(layout==='vicehook-plugin'&&!has('0x000null/vicehook'))throw Error('Brakuje ViceHook. Zainstaluj go z katalogu.');
  if(layout==='shvi-plugin'&&!has('modpapi/scripthook-vi'))throw Error('Brakuje ScriptHook VI. Zainstaluj go z katalogu.');
  const staged=await invoke('stage_local_archive',{path});
  const prepared=await invoke('prepare_package',{stageId:staged.id,layout,gamePath:root});
  const files=await invoke('preview_install',{stageId:prepared.id,gamePath:root});
  const ok=await new Promise(resolve=>setPreview({name:'Archiwum lokalne',files,resolve}));
  if(!ok){setMessage('Instalacja anulowana.');return;}
  await invoke('install_new_files',{stageId:prepared.id,gamePath:root});
  await refresh();setMessage('Mod został zainstalowany.');notify('success','Zainstalowano mod z archiwum.');
 });}
 return <section className="panel settings-panel"><h2>Instalacja z archiwum</h2>
  <p>Wybierz paczkę ZIP, 7z lub RAR. Dla 7z i RAR wymagany jest 7-Zip w Program Files.</p>
  <button disabled={busy} onClick={pick}>Wybierz archiwum</button><p><code>{path||'Nie wybrano pliku'}</code></p>
  <label>Loader i układ paczki<select value={layout} onChange={e=>setLayout(e.target.value)}>
   <option value="">Wybierz układ</option><option value="archive">Gotowe foldery mods / plugins / scripts</option>
   <option value="native">Mod natywny</option><option value="vise-plugin">Wtyczka VISE</option>
   <option value="vise-script">Skrypt VISE Luau</option><option value="vicehook-plugin">Wtyczka ViceHook</option>
   <option value="shvi-plugin">Wtyczka ScriptHook VI</option>
  </select></label>
  <button className="primary" disabled={busy||!root||!path||!layout} onClick={install}>Sprawdź i zainstaluj</button>
  {message&&<p role="status">{message}</p>}
 </section>;
}

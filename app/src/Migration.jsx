import React,{useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
export function Migration(){
 const [kind,setKind]=useState('mods'),[source,setSource]=useState(''),[dest,setDest]=useState('');
 const [plan,setPlan]=useState(null),[busy,setBusy]=useState(false),[message,setMessage]=useState('');
 async function run(fn){setBusy(true);setMessage('');try{await fn();}catch(e){setMessage(String(e).replace(/^Error: /,''));}finally{setBusy(false);}}
 async function pick(set){await run(async()=>{const p=await invoke('pick_folder');if(p){set(p);setPlan(null);}});}
 async function preview(){await run(async()=>{setPlan(null);setPlan(await invoke('preview_migration',{source,dest,kind}));});}
 async function copy(){if(!plan)return;await run(async()=>{
  const count=await invoke('copy_migration',{source,dest,kind,token:plan.token});
  setPlan(null);setMessage('Skopiowano plików: '+count+'. Oryginały pozostały na miejscu.');
 });}
 const count=status=>plan?.items.filter(x=>x.status===status).length||0;
 return <section>
  <div className="page-heading"><div><span className="eyebrow">NARZĘDZIA</span><h1>Przenoszenie modów i zapisów</h1><p>Kopiuj dane między folderami VODKA, LARP i innych launcherów.</p></div></div>
  <div className="panel settings-panel">
   <p>Zamknij grę. Wybierz odpowiadające sobie foldery obu launcherów. Nie wszystkie mody są zgodne z innym loaderem.</p>
   <label>Rodzaj folderu<select value={kind} disabled={busy} onChange={e=>{setKind(e.target.value);setSource('');setDest('');setPlan(null);setMessage('');}}>
    <option value="mods">mods · mody</option><option value="plugins">plugins · wtyczki</option>
    <option value="scripts">scripts · skrypty</option><option value="saves">saves · zapisy</option>
   </select></label>
   <h3>Folder źródłowy</h3><p><code>{source||'Nie wybrano'}</code></p><button disabled={busy} onClick={()=>pick(setSource)}>Wybierz źródło</button>
   <h3>Folder docelowy</h3><p><code>{dest||'Nie wybrano'}</code></p><button disabled={busy} onClick={()=>pick(setDest)}>Wybierz cel</button>
   <div className="actions"><button className="primary" disabled={busy||!source||!dest} onClick={preview}>Sprawdź przed kopiowaniem</button></div>
   {message&&<p role="status">{message}</p>}
   {plan&&<section><h3>Podgląd</h3><p>Nowe: {count('new')} · Identyczne: {count('identical')} · Konflikty: {count('conflict')}</p>
    <p>Konfliktujące i identyczne pliki zostaną pominięte. Pliki źródłowe pozostaną na miejscu.</p>
    <div className="preview-files">{plan.items.map(x=><p key={x.path}><code>{x.path}</code> · {({new:'nowy',identical:'identyczny',conflict:'konflikt'})[x.status]}</p>)}</div>
    <button className="primary" disabled={busy||!count('new')} onClick={copy}>Skopiuj nowe pliki</button>
   </section>}
  </div>
 </section>;
}

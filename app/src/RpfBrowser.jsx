import React,{useState} from 'react';
import {invoke} from '@tauri-apps/api/core';

export function RpfBrowser(){
 const [exe,setExe]=useState(''),[archive,setArchive]=useState(''),[nested,setNested]=useState([]);
 const [listing,setListing]=useState(null),[query,setQuery]=useState(''),[offset,setOffset]=useState(0);
 const [preview,setPreview]=useState(null),[busy,setBusy]=useState(false),[message,setMessage]=useState('');
 async function run(action){setBusy(true);setMessage('');try{await action();}catch(e){setMessage(String(e).replace(/^Error: /,''));}finally{setBusy(false);}}
 async function pick(kind){await run(async()=>{
  const path=await invoke('pick_file',{kind});if(!path)return;
  if(kind==='exe')setExe(path);else setArchive(path);
  setListing(null);setNested([]);setOffset(0);setPreview(null);
 });}
 async function list(chain=nested,q=query,start=0){
  const result=await invoke('list_entries',{exe,archive,nested:chain,query:q,offset:start});
  setNested(chain);setOffset(start);setListing(result);setPreview(null);
 }
 const args=index=>({exe,archive,nested,index});
 return <section>
  <div className="page-heading"><div><span className="eyebrow">NARZĘDZIA GRY</span><h1>Archiwa RPF</h1><p>Przeglądaj archiwa i twórz zmienione kopie RPF.</p></div></div>
  <div className="panel settings-panel">
   <label className="field-label">Plik gry</label><p><code>{exe||'Nie wybrano game_scarlett_master.exe'}</code></p>
   <button disabled={busy} onClick={()=>pick('exe')}>Wybierz plik gry</button>
   <label className="field-label">Archiwum</label><p><code>{archive||'Nie wybrano archiwum RPF'}</code></p>
   <button disabled={busy} onClick={()=>pick('rpf')}>Wybierz RPF</button>
   <button className="primary" disabled={busy||!exe||!archive} onClick={()=>run(()=>list([],query,0))}>Otwórz archiwum</button>
  </div>
  {message&&<p role="status">{message}</p>}
  {listing&&<div className="panel settings-panel">
   <form className="path-form" onSubmit={e=>{e.preventDefault();run(()=>list(nested,query,0));}}>
    <input aria-label="Szukaj hasza lub rozszerzenia" placeholder="Szukaj hasza lub rozszerzenia…" value={query} onChange={e=>setQuery(e.target.value)}/>
    <button disabled={busy}>Szukaj</button>
   </form>
   <p>{listing.total} wpisów · poziom {nested.length+1}</p>
   {nested.length>0&&<button disabled={busy} onClick={()=>run(()=>list(nested.slice(0,-1),query,0))}>Wstecz</button>}
   <div className="preview-files">{listing.entries.map(row=><div className="diagnostic-finding" key={row.index}>
    <strong>{row.name}.{row.extension.replace(/^\./,'')||'bin'}</strong> · {row.bytes.toLocaleString('pl-PL')} B
    <div className="actions">
     <button disabled={busy} onClick={()=>run(async()=>{setPreview(await invoke('read_entry',args(row.index)));})}>Podgląd</button>
     <button disabled={busy||nested.length>=8} onClick={()=>run(()=>list([...nested,row.index],query,0))}>Otwórz jako RPF</button>
     <button disabled={busy} onClick={()=>run(async()=>{const p=await invoke('export_entry',args(row.index));setMessage('Zapisano: '+p);})}>Eksportuj</button>
     {!nested.length&&<button disabled={busy} onClick={()=>run(async()=>{
      const replacement=await invoke('pick_file',{kind:'replacement'});if(!replacement)return;
      if(!window.confirm('Utworzyć nową kopię RPF ze zmienionym wpisem? Przebudowana kopia wymaga loadera obsługującego wyłączenie weryfikacji podpisu.'))return;
      const p=await invoke('rebuild_copy',{exe,archive,index:row.index,replacement});setMessage('Zapisano sprawdzoną kopię: '+p);
     })}>Zastąp w kopii RPF</button>}
    </div>
   </div>)}</div>
   <div className="actions"><button disabled={busy||offset===0} onClick={()=>run(()=>list(nested,query,Math.max(0,offset-300)))}>Poprzednie</button>
    <button disabled={busy||offset+300>=listing.total} onClick={()=>run(()=>list(nested,query,offset+300))}>Następne</button></div>
   {preview&&<section><h3>Podgląd · {preview.size} B</h3>{preview.text!==null?<pre className="translated-guide">{preview.text}</pre>:<p>Plik binarny. Możesz wyeksportować go do folderu Pobrane.</p>}</section>}
  </div>}
  <p className="muted">Odczyt i eksport do 64 MiB na wpis. Silnik RPF9 · vicerpf-core, MIT.</p>
 </section>;
}

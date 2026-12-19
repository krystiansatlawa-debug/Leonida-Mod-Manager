import React,{useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {mergeJson} from './config-merge.mjs';
export function ConfigEditor({record,onDone,close}){
 const files=record.files.filter(f=>/\.(ini|cfg|json|toml|xml|meta)$/i.test(f.path));
 const [path,setPath]=useState(''),[text,setText]=useState(''),[hash,setHash]=useState(''),[busy,setBusy]=useState(false),[error,setError]=useState('');
 const [mergeOpen,setMergeOpen]=useState(false),[base,setBase]=useState(''),[incoming,setIncoming]=useState(''),[mergeInfo,setMergeInfo]=useState('');
 function merge(){try{const result=mergeJson(base,text,incoming);setText(result.text);setMergeInfo(result.conflicts.length?'Konflikty wymagające ręcznej korekty: '+result.conflicts.join(', '):'Połączono niezależne zmiany. Sprawdź wynik przed zapisem.');setError('');}catch(e){setError(String(e));}}
 async function read(p){
  setPath(p);setHash('');setText('');setError('');setMergeOpen(false);setMergeInfo('');setBase('');setIncoming('');if(!p)return;
  setBusy(true);try{const data=await invoke('read_mod_config',{installId:record.id,path:p});setText(data.text);setHash(data.hash);}
  catch(e){setError(String(e));}finally{setBusy(false);}
 }
 async function save(){
  setBusy(true);setError('');try{
   await invoke('write_mod_config',{installId:record.id,path,text,expected:hash});
   await onDone();close();
  }catch(e){setError(String(e));}finally{setBusy(false);}
 }
 return <div>
  <p>Edytuj pliki UTF-8 zarządzane przez Leonidę. Przed zapisem powstanie kopia moda. Edytowany plik zostanie zachowany przy aktualizacji.</p>
  {files.length?<><label>Plik konfiguracji<select value={path} disabled={busy} onChange={e=>read(e.target.value)}>
   <option value="">Wybierz plik</option>{files.map(f=><option key={f.path}>{f.path}</option>)}
  </select></label>
  {hash&&<textarea className="translated-guide" rows={14} aria-label="Treść konfiguracji" value={text} onChange={e=>setText(e.target.value)}/>}
  {hash&&/\.json$/i.test(path)&&<div><button disabled={busy} onClick={()=>setMergeOpen(!mergeOpen)}>Scal konfigurację JSON</button>
   {mergeOpen&&<section><p>Wklej wspólną wersję bazową oraz wersję drugiego moda. Bieżący edytor jest wersją lokalną.</p>
    <label>Wersja bazowa<textarea className="translated-guide" rows={4} value={base} onChange={e=>setBase(e.target.value)}/></label>
    <label>Druga wersja<textarea className="translated-guide" rows={4} value={incoming} onChange={e=>setIncoming(e.target.value)}/></label>
    <button disabled={!base||!incoming} onClick={merge}>Pokaż scalony wynik w edytorze</button>
    {mergeInfo&&<p role="status">{mergeInfo}</p>}</section>}</div>}
  <button className="primary" disabled={busy||!hash} onClick={save}>Zapisz konfigurację</button></>:<p>Ten mod nie ma obsługiwanych plików konfiguracji.</p>}
  {error&&<p role="alert">{error}</p>}
 </div>;
}

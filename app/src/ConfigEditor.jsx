import React,{useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
export function ConfigEditor({record,onDone,close}){
 const files=record.files.filter(f=>/\.(ini|cfg|json|toml|xml|meta)$/i.test(f.path));
 const [path,setPath]=useState(''),[text,setText]=useState(''),[hash,setHash]=useState(''),[busy,setBusy]=useState(false),[error,setError]=useState('');
 async function read(p){
  setPath(p);setHash('');setText('');setError('');if(!p)return;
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
  <button className="primary" disabled={busy||!hash} onClick={save}>Zapisz konfigurację</button></>:<p>Ten mod nie ma obsługiwanych plików konfiguracji.</p>}
  {error&&<p role="alert">{error}</p>}
 </div>;
}

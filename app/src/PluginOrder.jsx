import React,{useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
export function PluginOrder({root,perform,busy,notify}){
 const [names,setNames]=useState(null),[restore,setRestore]=useState(false);
 async function reload(){const x=await invoke('list_plugin_order',{path:root});setNames(x.names);setRestore(x.can_restore);}
 function move(i,d){setNames(old=>{const next=[...old];[next[i],next[i+d]]=[next[i+d],next[i]];return next;});}
 return <section className="panel settings-panel"><h2>Kolejność wtyczek VISE</h2>
  <p>VISE ładuje wtyczki według nazw. Zmiana kolejności zmienia nazwy wyłącznie zewnętrznych plików ASI w folderze plugins. Wtyczki zarządzane przez Leonida pozostają bez zmian.</p>
  <button disabled={busy||!root} onClick={()=>perform(reload)}>Sprawdź wtyczki</button>
  {names&&<>{!names.length&&<p>Brak zewnętrznych wtyczek do uporządkowania.</p>}
   {names.map((n,i)=><div className="backup-row" key={n}><code>{n}</code>
    <button disabled={busy||restore||i===0} onClick={()=>move(i,-1)}>↑</button><button disabled={busy||restore||i===names.length-1} onClick={()=>move(i,1)}>↓</button></div>)}
   {!restore?<button className="primary" disabled={busy||!names.length} onClick={()=>perform(async()=>{
    if(!window.confirm('Zmienić nazwy wskazanych wtyczek? Możesz je później przywrócić.'))return;
    const msg=await invoke('apply_plugin_order',{path:root,names});notify('success',msg);await reload();
   })}>Zastosuj kolejność</button>:<button disabled={busy} onClick={()=>perform(async()=>{
    const msg=await invoke('restore_plugin_order',{path:root});notify('success',msg);await reload();
   })}>Przywróć nazwy</button>}</>}
 </section>;
}

import React,{useEffect,useState} from 'react';
import {invoke} from './logged-invoke.mjs';
export function AppLog({perform,busy,notify}){
 const [view,setView]=useState(null),[auto,setAuto]=useState(false);
 async function read(){setView(await invoke('read_app_log'));}
 useEffect(()=>{if(!auto)return;const t=setInterval(()=>read().catch(()=>{}),3000);return()=>clearInterval(t);},[auto]);
 return <section className="panel settings-panel"><h2>Dziennik Leonidy</h2>
  <p>Historia operacji i błędów aplikacji. Logi są obracane po 1 MiB i przechowywane do 14 dni.</p>
  <div className="actions">
   <button disabled={busy} onClick={()=>perform(read)}>Pokaż dziennik</button>
   <button disabled={busy} onClick={()=>perform(()=>invoke('open_app_logs'))}>Otwórz folder logów</button>
   <button disabled={busy} onClick={()=>perform(async()=>{if(!window.confirm('Eksportować raport do folderu Pobrane? Przed udostępnieniem sprawdź jego treść.'))return;const p=await invoke('export_app_report');notify('success','Raport zapisany.',p);})}>Eksportuj raport</button>
  </div>
  {view&&<><p><code>{view.path}</code></p><label className="test-choice"><input type="checkbox" checked={auto} onChange={e=>setAuto(e.target.checked)}/>Odświeżaj na żywo</label>
   {view.truncated&&<p>Pokazano ostatnie 256 KiB.</p>}
   <pre className="translated-guide" style={{maxHeight:320,overflow:'auto',whiteSpace:'pre-wrap'}}>{view.text||'Dziennik jest pusty.'}</pre></>}
 </section>;
}

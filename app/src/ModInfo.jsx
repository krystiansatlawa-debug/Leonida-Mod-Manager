import React,{useEffect,useRef,useState} from 'react';
import {modStats,readRating,saveRating} from './mod-stats.mjs';
import {request} from './github.mjs';
import {translateGuide} from './translate-guide.mjs';
export function ModStats({mod}){
 const {downloads,stars}=modStats(mod);
 return <div className="mod-stats"><small>↓ {downloads===null?'Brak danych':downloads.toLocaleString('pl-PL')} pobrań wydania</small>{stars!==null&&<small>★ {stars.toLocaleString('pl-PL')} gwiazdek</small>}</div>;
}
export function ModInfo({mod}){
 const key=mod.fullName?.toLowerCase()||mod.url||mod.id;
 const [rating,setRating]=useState(()=>readRating(localStorage,key)),[guide,setGuide]=useState(''),[status,setStatus]=useState('');
 const abort=useRef(null);
 useEffect(()=>{setRating(readRating(localStorage,key));setGuide('');setStatus('');return()=>abort.current?.abort();},[key]);
 async function translate(){
  abort.current?.abort();const c=new AbortController();abort.current=c;setStatus('Pobieranie instrukcji…');
  try{
   const data=await request('https://api.github.com/repos/'+mod.fullName.split('/').map(encodeURIComponent).join('/')+'/readme',c.signal);
   if(data.size>24000)throw Error('Instrukcja jest zbyt długa do tłumaczenia w aplikacji.');
   const bytes=Uint8Array.from(atob(data.content.replace(/\s/g,'')),x=>x.charCodeAt(0));
   const text=await translateGuide(new TextDecoder().decode(bytes),{signal:c.signal,onProgress:(i,n)=>setStatus('Tłumaczenie '+i+'/'+n)});
   if(!c.signal.aborted){setGuide(text);setStatus('');}
  }catch(e){if(!c.signal.aborted)setStatus(String(e).replace(/^Error: /,''));}
 }
 return <section className="panel settings-panel"><ModStats mod={mod}/>
  <h3>Twoja ocena</h3><div className="actions" aria-label="Ocena moda">{[1,2,3,4,5].map(n=><button key={n} aria-label={'Ocena '+n+' na 5'} aria-pressed={rating===n} onClick={()=>{saveRating(localStorage,key,n);setRating(n);}}>{n<=rating?'★':'☆'}</button>)}{rating>0&&<button onClick={()=>{saveRating(localStorage,key,0);setRating(0);}}>Usuń ocenę</button>}</div>
  <small>Ocena jest zapisana na tym urządzeniu.</small>
  {mod.source==='GitHub'&&<><h3>Instrukcja po polsku</h3><button disabled={status.startsWith('Tłumaczenie')||status.startsWith('Pobieranie')} onClick={translate}>Przetłumacz README</button>
  <small>Tłumaczenie przez MyMemory wysyła tekst publicznej instrukcji do usługi.</small>{status&&<p role="status">{status}</p>}{guide&&<pre className="translated-guide">{guide}</pre>}</>}
 </section>;
}

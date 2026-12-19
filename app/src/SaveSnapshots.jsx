import React,{useEffect,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
export function SaveSnapshots({perform,notify,busy,profiles=[],onLink}){
 const [items,setItems]=useState([]),[name,setName]=useState(''),[folder,setFolder]=useState('');
 const [selected,setSelected]=useState(''),[plan,setPlan]=useState(null),[profile,setProfile]=useState('');
 async function reload(){setItems(await invoke('list_snapshots'));}
 useEffect(()=>{reload().catch(()=>{});},[]);
 async function pick(){await perform(async()=>{const p=await invoke('pick_folder');if(p){setFolder(p);setPlan(null);}});}
 async function save(){await perform(async()=>{const item=await invoke('save_snapshot',{source:folder,name});if(profile&&onLink)onLink(profile,item.id);await reload();setName('');notify('success','Zapisano kopię zapisów.');});}
 async function preview(){await perform(async()=>{setPlan(null);setPlan(await invoke('preview_snapshot',{id:selected,dest:folder}));});}
 async function restore(){await perform(async()=>{const msg=await invoke('restore_snapshot',{id:selected,dest:folder,token:plan.token});setPlan(null);await reload();notify('success',msg);});}
 return <section className="panel settings-panel"><h2>Osobne kopie zapisów</h2>
  <p>Wybierz folder zapisów gry lub moda. Kopie pozostają w Leonida. Zamknij grę przed przywracaniem.</p>
  <button disabled={busy} onClick={pick}>Wybierz folder zapisów</button><p><code>{folder||'Nie wybrano'}</code></p>
  <label>Powiąż z profilem<select value={profile} onChange={e=>{setProfile(e.target.value);const p=profiles.find(x=>x.id===e.target.value);if(p?.saveSnapshotId){setSelected(p.saveSnapshotId);setPlan(null);} }}>
   <option value="">Bez profilu</option>{profiles.map(p=><option key={p.id} value={p.id}>{p.name}</option>)}
  </select></label>
  <label>Nazwa kopii<input value={name} maxLength={60} onChange={e=>setName(e.target.value)} placeholder="Np. Fabularny"/></label>
  <button disabled={busy||!folder||!name.trim()} onClick={save}>Utwórz kopię</button>
  {profile&&profiles.find(p=>p.id===profile)?.saveSnapshotId&&<button disabled={busy} onClick={()=>{setSelected(profiles.find(p=>p.id===profile).saveSnapshotId);setPlan(null);}}>Wybierz kopię tego profilu</button>}
  <label>Kopia do przywrócenia<select value={selected} onChange={e=>{setSelected(e.target.value);setPlan(null);}}>
   <option value="">Wybierz kopię</option>{items.map(x=><option key={x.id} value={x.id}>{x.name} · {new Date(x.created*1000).toLocaleString('pl-PL')}</option>)}
  </select></label>
  <button disabled={busy||!selected||!folder} onClick={preview}>Porównaj z folderem</button>
  {plan&&<div><p>Nowe: {plan.items.filter(x=>x.status==='new').length} · Zmienione: {plan.items.filter(x=>x.status==='conflict').length}</p>
   <div className="preview-files">{plan.items.map(x=><p key={x.path}>{x.path} · {({new:'nowy',identical:'identyczny',conflict:'zastąpi'})[x.status]}</p>)}</div>
   <p>Przed przywróceniem powstanie kopia bieżących zapisów. Dodatkowe pliki pozostaną na miejscu.</p>
   <button className="primary" disabled={busy} onClick={restore}>Przywróć z kopią bezpieczeństwa</button></div>}
 </section>;
}

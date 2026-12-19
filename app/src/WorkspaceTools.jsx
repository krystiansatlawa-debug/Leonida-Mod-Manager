import React,{useState} from 'react';
export const themes=[['leonida','Leonida'],['dark','Ciemny'],['light','Jasny']];
export function Dashboard({records,updates,root,go,launch,busy,noticeCount}){
 const available=updates.filter(x=>x.status==='available').length;
 return <>
  <div className="page-heading"><div><span className="eyebrow">TWOJA BIBLIOTEKA</span><h1>Pulpit</h1><p>Stan modów i szybki dostęp do VODKA.</p></div><button className="primary" disabled={!root||busy} onClick={launch}>▶ Uruchom VODKA</button></div>
  <div className="dashboard-stats">
   {[['Zarządzane mody',records.length,'Zainstalowane'],['Aktualizacje',available,'Zainstalowane'],['Powiadomienia',noticeCount,'Powiadomienia']].map(([label,count,page])=><button key={label} onClick={()=>go(page)}><small>{label}</small><strong>{count}</strong><span>Otwórz →</span></button>)}
  </div>
  {!root&&<section className="panel settings-panel"><h2>Połącz VODKA</h2><p>Wybierz folder programu, aby zarządzać modami.</p><button className="primary" onClick={()=>go('Ustawienia')}>Ustaw folder</button></section>}
  <section className="panel settings-panel"><h2>Szybkie działania</h2><div className="actions"><button onClick={()=>go('Odkrywaj')}>Odkrywaj mody</button><button disabled={!root} onClick={()=>go('Test modów')}>Test modów</button><button disabled={!root} onClick={()=>go('Zainstalowane')}>Sprawdź bibliotekę</button></div></section>
 </>;
}
export function TestMods({records,session,selected,setSelected,busy,start,restore,launch}){
 const available=records.filter(r=>!session[r.id]);
 return <section>
  <div className="page-heading"><div><span className="eyebrow">DIAGNOSTYKA</span><h1>Test modów</h1><p>Wyłącz wybrane mody, uruchom grę i sprawdź, czy problem nadal występuje.</p></div></div>
  <section className="panel settings-panel"><h2>Wybierz podejrzane mody</h2>
   <div className="actions"><button disabled={busy||!available.length} onClick={()=>setSelected(available.slice(0,Math.ceil(available.length/2)).map(r=>r.id))}>Wybierz połowę</button><button disabled={busy} onClick={()=>setSelected([])}>Wyczyść wybór</button></div>
   {available.map(r=><label className="test-choice" key={r.id}><input type="checkbox" checked={selected.includes(r.id)} onChange={e=>setSelected(old=>e.target.checked?[...old,r.id]:old.filter(id=>id!==r.id))}/>{r.source?.repository||r.id}</label>)}
   {!available.length&&<p>Brak włączonych modów zarządzanych przez Leonida.</p>}
   <button className="primary" disabled={busy||!selected.length} onClick={start}>Wyłącz wybrane do testu</button>
  </section>
  {Object.keys(session).length>0&&<section className="panel settings-panel"><h2>Mody wyłączone do testu</h2>{Object.entries(session).map(([id,item])=><p key={id}>{item.name}</p>)}<p>Po zamknięciu gry możesz przywrócić cały zestaw.</p><div className="actions"><button disabled={busy} onClick={launch}>Uruchom VODKA</button><button className="primary" disabled={busy} onClick={restore}>Przywróć mody</button></div></section>}
 </section>;
}

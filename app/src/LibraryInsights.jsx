import React from 'react';
import {frameworks} from './recipes.mjs';
export function DependencyMap({records,recipes}){
 return <><h2>Mapa zależności</h2><p>Wymagania zapisane podczas instalacji modów.</p>
 {records.map(r=>{
  const repo=r.source?.repository,config=repo&&recipes[repo.toLowerCase()];
  return <section className="diagnostic-finding" key={r.id}><strong>{repo||r.id}</strong>
   {config?.requires?.length?config.requires.map(d=><p key={d.framework}>↳ {frameworks[d.framework]?.name||d.framework} · minimum {d.minimum}
    {' · '}{records.some(x=>x.source?.repository?.toLowerCase()===frameworks[d.framework]?.repository.toLowerCase())?'Zarządzany loader wykryty':'Sprawdź loader'}</p>):<p>Brak zapisanych wymagań.</p>}
  </section>;
 })}{!records.length&&<p>Brak zarządzanych modów.</p>}</>;
}
export function ReleaseComparison({comparison}){
 return <><p>{comparison.current} → {comparison.latest}</p><p>{comparison.message}</p>
 {comparison.notes&&<pre>{comparison.notes}</pre>}</>;
}

import React from 'react';
import leonidaMark from './assets/leonida-mark.png';
const paths = {
 compass: <><circle cx="12" cy="12" r="9"/><path d="m16 8-2 6-6 2 2-6z"/></>,
 library: <><rect x="3" y="4" width="7" height="16" rx="2"/><rect x="14" y="4" width="7" height="16" rx="2"/><path d="M6 8h1m10 0h1"/></>,
 download: <><path d="M12 3v12m-5-5 5 5 5-5M4 16v5h16v-5"/></>,
 refresh: <><path d="M20 7v5h-5M4 17v-5h5"/><path d="M6 6a8 8 0 0 1 13 3M5 15a8 8 0 0 0 13 3"/></>,
 settings: <><circle cx="12" cy="12" r="3"/><path d="m9 3-1 3-3 1-2 3 2 2-1 3 3 3 3-1 2 2 3-1 1-3 3-1 2-3-2-2 1-3-3-3-3 1-2-2z"/></>,
};
export function Icon({name}) { return <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">{paths[name]||paths.library}</svg>; }
export function pageTitle(page) { return ({Zainstalowane:'Moje mody', Pobrane:'Pobieranie', Kolejka:'Pobieranie', Obserwowane:'Aktualizacje'})[page]||page; }
export function Sidebar({page, change, queued, path, version}) {
 const menu = [['Pulpit','compass'],['Odkrywaj','compass'],['Zainstalowane','library'],['Profile','library'],['Pobrane','download'],['Test modów','refresh'],['Archiwa RPF','library'],['Migracja','refresh'],['Powiadomienia','refresh'],['Ustawienia','settings']];
 return <aside className="sidebar"><div className="brand"><img className="leonida-mark" src={leonidaMark} alt=""/><div>LEONIDA<span>MOD MANAGER</span></div></div><small className="nav-caption">TWOJA BIBLIOTEKA</small><nav aria-label="Menu główne">{menu.map(([key,icon])=>{
 const active=page===key||(key==='Pobrane'&&page==='Kolejka')||(key==='Ustawienia'&&page==='Diagnostyka');
 return <button key={key} className={'nav'+(active?' active':'')} aria-current={active?'page':undefined} onClick={()=>change(key)}><Icon name={icon}/><span>{pageTitle(key)}</span>{key==='Pobrane'&&queued>0&&<b className="nav-count">{queued}</b>}</button>;
 })}</nav><div className="sidebar-footer"><div className={'connection '+(path?'ready':'')}><i/><span>VODKA<span>{path?'Folder wybrany':'Wybierz folder w ustawieniach'}</span></span></div><small>Leonida · {version}</small></div></aside>;
}

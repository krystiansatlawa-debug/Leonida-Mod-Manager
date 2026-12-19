import React,{useEffect,useState} from 'react';
import {request} from './github.mjs';
export function mediaFromReadme(text,repo){
 const images=[],videos=[];
 for(const match of text.matchAll(/!\[[^\]]*\]\(([^\s)]+)(?:\s+[^)]*)?\)/g)){
  try{
   const url=new URL(match[1], 'https://raw.githubusercontent.com/'+repo+'/HEAD/');
   if(url.protocol==='https:'&&['raw.githubusercontent.com','github.com','user-images.githubusercontent.com','private-user-images.githubusercontent.com'].includes(url.hostname)&&!images.includes(url.href))images.push(url.href);
  }catch{}
 }
 for(const match of text.matchAll(/https:\/\/(?:www\.)?(?:youtube\.com\/watch\?v=[\w-]+|youtu\.be\/[\w-]+|github\.com\/user-attachments\/assets\/[\w-]+)/g)){
  if(!videos.includes(match[0]))videos.push(match[0]);
 }
 return {images:images.slice(0,6),videos:videos.slice(0,4)};
}
const cache=new Map();
const pending=new Map();
let active=0;
const queue=[];
function schedule(task){
 return new Promise((resolve,reject)=>{
  const run=()=>{active++;task().then(resolve,reject).finally(()=>{active--;queue.shift()?.();});};
  if(active<3)run();else queue.push(run);
 });
}
export function projectMedia(mod){
 if(mod.source!=='GitHub'||!mod.fullName)return Promise.resolve(null);
 const key=mod.fullName.toLowerCase(),hit=cache.get(key);
 if(hit&&Date.now()-hit.at<1800000)return Promise.resolve(hit.media);
 if(pending.has(key))return pending.get(key);
 const promise=schedule(async()=>{
  const data=await request('https://api.github.com/repos/'+mod.fullName.split('/').map(encodeURIComponent).join('/')+'/readme');
  const bytes=Uint8Array.from(atob(data.content.replace(/\s/g,'')),c=>c.charCodeAt(0));
  const media=mediaFromReadme(new TextDecoder().decode(bytes),mod.fullName);
  if(cache.size>=100)cache.delete(cache.keys().next().value);
  cache.set(key,{at:Date.now(),media});return media;
 }).finally(()=>pending.delete(key));
 pending.set(key,promise);return promise;
}
export function CardThumbnail({mod}){
 const ref=React.useRef(null),[image,setImage]=useState(null);
 useEffect(()=>{
  let disposed=false,started=false;
  const observer=new IntersectionObserver(entries=>{
   if(started||!entries.some(e=>e.isIntersecting))return;
   started=true;observer.disconnect();
   projectMedia(mod).then(m=>{if(!disposed)setImage(m?.images[0]||null);}).catch(()=>{});
  },{rootMargin:'100px'});
  if(ref.current)observer.observe(ref.current);
  return()=>{disposed=true;observer.disconnect();};
 },[mod.fullName,mod.source]);
 return <span ref={ref} className="card-thumbnail">{image&&<img src={image} alt="" loading="lazy" referrerPolicy="no-referrer" onError={()=>setImage(null)}/>}</span>;
}
export function ModMedia({mod}){
 const [media,setMedia]=useState(null);
 useEffect(()=>{
  setMedia(null);
  if(mod.source!=='GitHub'||!mod.fullName)return;
  let disposed=false;
  projectMedia(mod).then(m=>{if(!disposed)setMedia(m);}).catch(()=>{});
  return()=>{disposed=true;};
 },[mod.fullName,mod.source]);
 if(!media||(!media.images.length&&!media.videos.length))return null;
 const open=async url=>{
  if(window.__TAURI_INTERNALS__){try{const {invoke}=await import('@tauri-apps/api/core');await invoke('open_media_url',{url});}catch{}}
  else window.open(url,'_blank','noopener,noreferrer');
 };
 return <section className="mod-media"><h3>Materiały autora</h3><div className="media-thumbs">{media.images.map(url=><button key={url} onClick={()=>open(url)}><img src={url} alt="Zdjęcie projektu" loading="lazy" referrerPolicy="no-referrer"/></button>)}</div>{media.videos.map(url=><button key={url} onClick={()=>open(url)}>▶ Otwórz film</button>)}</section>;
}

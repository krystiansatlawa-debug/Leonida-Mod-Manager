import React,{useEffect,useState} from 'react';
import {request} from './github.mjs';
function mediaFromReadme(text,repo){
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
export function ModMedia({mod}){
 const [media,setMedia]=useState(null);
 useEffect(()=>{
  setMedia(null);
  if(mod.source!=='GitHub'||!mod.fullName)return;
  const controller=new AbortController();
  request('https://api.github.com/repos/'+mod.fullName.split('/').map(encodeURIComponent).join('/')+'/readme',controller.signal).then(data=>{
   const bytes=Uint8Array.from(atob(data.content.replace(/\s/g,'')),c=>c.charCodeAt(0));
   if(!controller.signal.aborted)setMedia(mediaFromReadme(new TextDecoder().decode(bytes),mod.fullName));
  }).catch(()=>{});
  return()=>controller.abort();
 },[mod.fullName,mod.source]);
 if(!media||(!media.images.length&&!media.videos.length))return null;
 const open=async url=>{
  if(window.__TAURI_INTERNALS__){try{const {invoke}=await import('@tauri-apps/api/core');await invoke('open_media_url',{url});}catch{}}
  else window.open(url,'_blank','noopener,noreferrer');
 };
 return <section className="mod-media"><h3>Materiały autora</h3><div className="media-thumbs">{media.images.map(url=><button key={url} onClick={()=>open(url)}><img src={url} alt="Zdjęcie projektu" loading="lazy" referrerPolicy="no-referrer"/></button>)}</div>{media.videos.map(url=><button key={url} onClick={()=>open(url)}>▶ Otwórz film</button>)}</section>;
}

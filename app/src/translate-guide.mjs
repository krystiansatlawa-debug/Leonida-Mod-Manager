import {utf8Limit} from './descriptions.mjs';
export function guideParts(markdown){
 const parts=[];let code=false;
 for(const block of markdown.split(/(\x60\x60\x60[\s\S]*?\x60\x60\x60)/g)){
  if(!block.trim())continue;
  if(block.startsWith('\x60\x60\x60')){parts.push({literal:true,text:block});continue;}
  let rest=block;
  while(rest){let part=utf8Limit(rest,480);if(!part)break;
   if(part.length<rest.length){const cut=part.lastIndexOf('\n');if(cut>part.length/2)part=part.slice(0,cut+1);}
   parts.push({literal:false,text:part});rest=rest.slice(part.length);
  }
 }
 return parts;
}
export async function translateGuide(markdown,{signal,storage=localStorage,fetcher=fetch,onProgress=()=>{}}={}){
 const parts=guideParts(markdown);if(parts.length>40)throw Error('Instrukcja jest zbyt długa do tłumaczenia w aplikacji.');
 const out=[];
 for(const [i,p] of parts.entries()){
  if(signal?.aborted)throw Error('Anulowano');
  if(p.literal){out.push(p.text);continue;}
  const key='leonida.guide.pl:'+p.text;let saved=null;
  try{saved=JSON.parse(storage.getItem(key)||'null');}catch{}
  if(saved&&Date.now()-saved.at<30*86400000){out.push(saved.text);continue;}
  onProgress(i+1,parts.length);
  const response=await fetcher('https://api.mymemory.translated.net/get?'+new URLSearchParams({q:p.text,langpair:'en|pl'}),{signal});
  if(!response.ok)throw Error('Usługa tłumaczenia jest niedostępna.');
  const data=await response.json(),text=data.responseData?.translatedText;
  if(Number(data.responseStatus)!==200||typeof text!=='string'||!text.trim())throw Error('Nie udało się przetłumaczyć instrukcji.');
  out.push(text);
  try{storage.setItem(key,JSON.stringify({text,at:Date.now()}));}catch{}
 }
 return out.join('\n');
}

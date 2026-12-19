import {catalog} from './catalog.mjs';
const entries=new Map();
const TTL=3*60*1000;
export async function cachedCatalog(term,page,sort,source,signal,links,options={}){
 const key=JSON.stringify([term,page,sort,source,links,Boolean(options.discover)]);
 const hit=entries.get(key);
 if(hit&&Date.now()-hit.at<TTL&&!signal?.aborted)return hit.data;
 const data=await catalog(term,page,sort,source,signal,links,options);
 if(!signal?.aborted&&data.errors.length===0){
  if(entries.size>=40)entries.delete(entries.keys().next().value);
  entries.set(key,{at:Date.now(),data});
 }
 return data;
}
export function clearCatalogCache(){entries.clear();}

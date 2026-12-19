import {request} from './github.mjs';
import {latestRelease} from './metadata.mjs';
const cache = new Map();
const TTL = 15 * 60 * 1000;
export function compareVersions(a,b) {
 const parse=x=>/^v?(\d+(?:\.\d+){0,3})(?:\+[\w.-]+)?$/i.exec(String(x||''))?.[1].split('.').map(Number);
 const x=parse(a),y=parse(b); if(!x||!y)return null;
 for(let i=0;i<Math.max(x.length,y.length);i++){const d=(x[i]||0)-(y[i]||0);if(d)return Math.sign(d);}return 0;
}
export function latestEndpoint(mod) {
 if(mod.source==='GitHub') return 'https://api.github.com/repos/'+mod.fullName+'/releases/latest';
 if(mod.source==='GitLab') return 'https://gitlab.com/api/v4/projects/'+encodeURIComponent(mod.fullName)+'/releases?per_page=100';
 if(mod.source==='GTA HUB') return 'https://git.gtahub.st/api/v1/repos/'+mod.fullName+'/releases?limit=100';
 throw Error('Brak obsługi wydań tego źródła.');
}
export async function newestRelease(mod,signal,fetcher=request,force=false) {
 const key=latestEndpoint(mod), old=cache.get(key);
 if(!force&&old&&Date.now()-old.at<TTL)return old.value;
 let rows;
 try{rows=await fetcher(key,signal);}catch(e){if(!signal?.aborted&&/HTTP 404/.test(String(e)))rows=[];else throw e;}
 if(!Array.isArray(rows))rows=[rows];
 const value=latestRelease(rows);
 if(signal?.aborted)throw Error('Anulowano');
 cache.set(key,{at:Date.now(),value});return value;
}
export async function enrichVersions(items,signal,fetcher=request) {
 const out=items.slice();let next=0;
 await Promise.all(Array.from({length:Math.min(4,items.length)},async()=>{
  while(next<items.length){const index=next++, item=items[index];if(signal?.aborted)return;
   try{const release=await newestRelease(item,signal,fetcher);out[index]={...item,release,version:release?.tag_name||null,versionStatus:release?'known':'none'};}
   catch(e){if(signal?.aborted)return;out[index]={...item,version:null,versionStatus:'unknown'};}
  }
 }));return out;
}
export async function installedUpdates(records,signal,fetcher=request){
 const rows=[];const seen=new Set();
 for(const mod of records){
  if(signal?.aborted)throw Error('Anulowano');
  const source=mod.source;
  if(!source?.repository||!source?.tag){rows.push({id:mod.id,status:'unknown',message:'Brak zapisanego źródła lub wersji.'});continue;}
  const key=source.repository.toLowerCase();if(seen.has(key))continue;seen.add(key);
  try{
   const release=await newestRelease({source:'GitHub',fullName:source.repository},signal,fetcher,true);
   const comparison=compareVersions(release?.tag_name,source.tag);
   // Unknown tag formats require manual review; never silently downgrade.
   const status=!release?'unknown':release.tag_name===source.tag||comparison===0?'current':comparison===1?'available':comparison===-1?'newer_installed':'review';
   rows.push({id:mod.id,repository:source.repository,current:source.tag,latest:release?.tag_name,release,status,message:status==='review'?'Nie można automatycznie porównać oznaczeń wydań.':''});
  }catch(e){if(signal?.aborted)throw e;rows.push({id:mod.id,repository:source.repository,status:'error',message:String(e)});}
 }return rows;
}

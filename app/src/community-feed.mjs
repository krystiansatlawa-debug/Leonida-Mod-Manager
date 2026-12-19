import {githubIdentity} from './identity.mjs';
export const feedUrl='https://api.github.com/repos/dazacode/gta6-mods-catalog/contents/data/index.json';
export const feedOrigin='https://github.com/dazacode/gta6-mods-catalog';
let cached=null;
export function feedItems(data,term='',page=1,sort='updated'){
 if(data?.schema_version!==1||!Array.isArray(data.entries))throw Error('Nieobsługiwany format katalogu społeczności.');
 const seen=new Set(),words=term.toLowerCase().split(/\s+/).filter(Boolean);
 const rows=data.entries.flatMap(e=>{
  const repo=githubIdentity(e?.repo);
  if(e?.status!=='verified'||!repo||!Array.isArray(e.targets)||!e.targets.some(t=>t==='pc'||t==='pc-port')||seen.has(repo))return [];
  seen.add(repo);
  if(!words.every(w=>[e.name,e.summary,repo,e.category].join(' ').toLowerCase().includes(w)))return [];
  return [{id:'github:'+repo,name:String(e.name||repo.split('/')[1]),owner:repo.split('/')[0],fullName:repo,url:'https://github.com/'+repo,description:String(e.summary||'Brak opisu'),source:'GitHub',origin:feedOrigin,updated:data.generated_at,topics:[],catalogTarget:e.targets}];
 });
 if(sort==='stars')rows.sort((a,b)=>a.name.localeCompare(b.name));
 return {items:rows.slice((page-1)*8,page*8),more:page*8<rows.length};
}
export async function communityFeed(fetcher,signal,term,page,sort){
 let data=cached&&Date.now()-cached.at<900000?cached.data:null;
 if(!data){
  const r=await fetcher(feedUrl,signal);
  if(r.encoding!=='base64'||r.size>1000000)throw Error('Nieprawidłowy katalog społeczności.');
  data=JSON.parse(new TextDecoder().decode(Uint8Array.from(atob(r.content.replace(/\s/g,'')),c=>c.charCodeAt(0))));
  if(signal?.aborted)throw Error('Anulowano');
  cached={data,at:Date.now()};
 }
 return feedItems(data,term,page,sort);
}

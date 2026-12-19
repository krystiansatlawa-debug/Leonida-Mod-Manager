import {communityFeed} from './community-feed.mjs';
import {searchVariants,normalize,request} from './github.mjs';
import {dedupe} from './identity.mjs';
import {localItems} from './saved.mjs';
import {enrichVersions} from './releases.mjs';
export function gtaRelevant(x){return /(?:\bgta[\s_-]*(?:vi|6)\b|\bgrand theft auto[\s_-]*(?:vi|6)\b|\bgtavi\b)/i.test([x.name,x.description,x.fullName,...(x.topics||[])].join(' '));}
export async function catalog(term,page,sort,source,signal,links=[],options={}){
 const fetcher=options.request||request;
 const jobs=[];
 if(source==='all'||source==='github')jobs.push(['GitHub',async()=>{
  const results=await Promise.allSettled(searchVariants(term,page,sort).map(url=>fetcher(url,signal)));
  if(results.every(r=>r.status==='rejected'))throw results[0].reason;
  const items=results.flatMap(r=>r.status==='fulfilled'?(r.value.items||[]).map(x=>({...normalize(x),id:'github:'+x.id,source:'GitHub'})):[]);
  const more=results.some(r=>r.status==='fulfilled'&&page*8<Math.min(r.value.total_count||0,1000));
  return {items,more,warnings:results.flatMap(r=>r.status==='rejected'?['GitHub: '+String(r.reason?.message||r.reason)]:[])};
 }]);
 if(source==='all'||source==='community')jobs.push(['Katalog społeczności',()=>communityFeed(fetcher,signal,term,page,sort)]);
 if(source==='all'||source==='gitlab')jobs.push(['GitLab',async()=>{const url='https://gitlab.com/api/v4/projects?'+new URLSearchParams({search:term||'GTA VI',simple:'true',visibility:'public',per_page:'24',page:String(page),order_by:sort==='stars'?'star_count':'last_activity_at',sort:'desc'});const d=await fetcher(url,signal);return {items:d.map(x=>({id:'gitlab:'+x.id,name:x.name,owner:x.namespace?.full_path,description:x.description||'Brak opisu',stars:x.star_count,url:x.web_url,fullName:x.path_with_namespace,updated:x.last_activity_at,source:'GitLab'})),more:d.length===24}}]);
 if(source==='all'||source==='saved')jobs.push(['Zapisane',async()=>localItems(links,term,page)]);
 if(source==='all'||source==='gtahub')jobs.push(['GTA HUB',async()=>{
  const data=await fetcher('https://git.gtahub.st/api/v1/repos/search?'+new URLSearchParams({q:term||'gta',limit:'24',page:String(page)}),signal);
  return {items:(data.data||[]).map(x=>({id:'gtahub:'+x.id,name:x.name,owner:x.owner?.login,description:x.description||'',stars:x.stars_count,url:x.html_url,fullName:x.full_name,updated:x.updated_at,source:'GTA HUB',canonicalUrl:x.original_url||null})),more:(data.data||[]).length===24};
 }]);
 if((source==='all'||source==='portals')&&page===1&&options.discover)jobs.push(['Portale',async()=>{
  const pages=await Promise.allSettled(['https://gta6-mods.fr/en/','https://viper-mods.com/','https://gtavimods.org/','https://vicemods.net/'].map(url=>options.discover(url)));
  const found=dedupe(pages.flatMap(r=>r.status==='fulfilled'?r.value:[])).slice(0,20);
  const projects=await Promise.allSettled(found.map(async x=>{
   const id=new URL(x.url).pathname.split('/').filter(Boolean).slice(0,2).join('/');
   const data=await fetcher('https://api.github.com/repos/'+id,signal);
   return {...normalize(data),id:'github:'+data.id,source:'GitHub',origin:x.origin};
  }));
  return {items:projects.filter(r=>r.status==='fulfilled').map(r=>r.value).filter(gtaRelevant).filter(x=>!term||[x.name,x.description].join(' ').toLowerCase().includes(term.toLowerCase())),more:false,warnings:pages.flatMap((r,i)=>r.status==='rejected'?['Portal '+(i+1)+': '+String(r.reason)]:[])};
 }]);
 const results=await Promise.allSettled(jobs.map(j=>j[1]()));const errors=[],items=[];let more=false;
 results.forEach((r,i)=>{if(r.status==='fulfilled'){items.push(...r.value.items);errors.push(...(r.value.warnings||[]));more ||= r.value.more}else errors.push(jobs[i][0]+': '+String(r.reason?.message||r.reason))});
 const unique=dedupe(items).map(x=>({...x,relevance:gtaRelevant(x)||x.origin?.includes('dazacode/gta6-mods-catalog')?'explicit':x.source==='GitHub'?'search_match':'unverified'}));
 unique.sort((a,b)=>sort==='stars'?(b.stars||0)-(a.stars||0):(Date.parse(b.updated)||0)-(Date.parse(a.updated)||0));
 const relevant=unique.filter(x=>x.relevance==='explicit'||x.id?.startsWith('saved:'));
 return {items:await enrichVersions(relevant,signal,fetcher),more,errors};
}


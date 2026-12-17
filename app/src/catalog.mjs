import {searchUrl,normalize,request} from './github.mjs';
import {dedupe} from './identity.mjs';
import {localItems} from './saved.mjs';
export function gtaRelevant(x){return /(?:\bgta[\s_-]*(?:vi|6)\b|\bgrand theft auto[\s_-]*(?:vi|6)\b|\bgtavi\b)/i.test([x.name,x.description,x.fullName,...(x.topics||[])].join(' '));}
export async function catalog(term,page,sort,source,signal,links=[]){
 const jobs=[];
 if(source==='all'||source==='github')jobs.push(['GitHub',async()=>{const d=await request(searchUrl(term,page,sort),signal);return {items:d.items.map(x=>({...normalize(x),id:'github:'+x.id,source:'GitHub'})),more:page*24<Math.min(d.total_count,1000)}}]);
 if(source==='all'||source==='gitlab')jobs.push(['GitLab',async()=>{const url='https://gitlab.com/api/v4/projects?'+new URLSearchParams({search:term||'GTA VI',simple:'true',visibility:'public',per_page:'24',page:String(page),order_by:sort==='stars'?'star_count':'last_activity_at',sort:'desc'});const d=await request(url,signal);return {items:d.map(x=>({id:'gitlab:'+x.id,name:x.name,owner:x.namespace?.full_path,description:x.description||'Brak opisu',stars:x.star_count,url:x.web_url,fullName:x.path_with_namespace,updated:x.last_activity_at,source:'GitLab'})),more:d.length===24}}]);
 if(source==='all'||source==='saved')jobs.push(['Zapisane',async()=>localItems(links,term,page)]);
 const results=await Promise.allSettled(jobs.map(j=>j[1]()));const errors=[],items=[];let more=false;
 results.forEach((r,i)=>{if(r.status==='fulfilled'){items.push(...r.value.items);more ||= r.value.more}else errors.push(jobs[i][0]+': '+r.reason.message)});
 const unique=dedupe(items).map(x=>({...x,relevance:gtaRelevant(x)?'explicit':x.source==='GitHub'?'search_match':'unverified'}));
 unique.sort((a,b)=>sort==='stars'?(b.stars||0)-(a.stars||0):(Date.parse(b.updated)||0)-(Date.parse(a.updated)||0));
 return {items:unique,more,errors};
}

export function searchUrl(query='',page=1,sort='updated') {
 const q=['GTA VI in:name,description,readme',query.trim().slice(0,120)||'mod'].join(' ');
 return `https://api.github.com/search/repositories?${new URLSearchParams({q,sort,order:'desc',per_page:'24',page:String(page)})}`;
}
export function normalize(r){return {id:r.id,name:r.name,owner:r.owner?.login,description:r.description||'Brak opisu',stars:r.stargazers_count,url:r.html_url,fullName:r.full_name,updated:r.updated_at,topics:Array.isArray(r.topics)?r.topics:[]};}
export function releaseUrl(fullName){return 'https://api.github.com/repos/'+fullName.split('/').map(encodeURIComponent).join('/')+'/releases?per_page=10';}
export async function request(url,signal){
 const host=new URL(url).hostname;
 const label=host==='api.github.com'?'GitHub':host==='git.gtahub.st'?'GTA HUB':'GitLab';
 const controller=new AbortController();
 const abort=()=>controller.abort();
 if(signal?.aborted)throw Error('Anulowano');
 signal?.addEventListener('abort',abort,{once:true});
 const timer=setTimeout(abort,15000);
 try{
  const r=await fetch(url,{signal:controller.signal,headers:{Accept:host==='api.github.com'?'application/vnd.github+json':'application/json'}});
  if(!r.ok)throw Error(r.status===403||r.status===429?label+': dostęp ograniczony lub limit API. Spróbuj później.':label+' HTTP '+r.status);
  return await r.json();
 }catch(e){if(controller.signal.aborted&&!signal?.aborted)throw Error(label+': przekroczono czas oczekiwania.');throw e;}
 finally{clearTimeout(timer);signal?.removeEventListener('abort',abort);}
}

// Search common spellings separately because GitHub treats repository search terms as AND.
export function searchVariants(query='',page=1,sort='updated'){
 const term=query.trim().slice(0,120).replace(/[^\p{L}\p{N} _.-]/gu,' ').trim();
 return ['"GTA VI"','"GTA 6"','GTAVI'].map(name=>{
  const q=name+' in:name,description,readme'+(term?' '+term:'');
  return 'https://api.github.com/search/repositories?'+new URLSearchParams({q,sort,order:'desc',per_page:'8',page:String(page)});
 });
}

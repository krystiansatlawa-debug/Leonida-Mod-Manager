export function searchUrl(query='',page=1,sort='updated') {
 const q=['GTA VI in:name,description,readme',query.trim().slice(0,120)||'mod'].join(' ');
 return `https://api.github.com/search/repositories?${new URLSearchParams({q,sort,order:'desc',per_page:'24',page:String(page)})}`;
}
export function normalize(r){return {id:r.id,name:r.name,owner:r.owner?.login,description:r.description||'Brak opisu',stars:r.stargazers_count,url:r.html_url,fullName:r.full_name,updated:r.updated_at,topics:Array.isArray(r.topics)?r.topics:[]};}
export function releaseUrl(fullName){return 'https://api.github.com/repos/'+fullName.split('/').map(encodeURIComponent).join('/')+'/releases?per_page=10';}
export async function request(url,signal){const github=new URL(url).hostname==='api.github.com';const label=github?'GitHub':new URL(url).hostname==='git.gtahub.st'?'GTA HUB':'GitLab';const r=await fetch(url,{signal,headers:{Accept:github?'application/vnd.github+json':'application/json'}});if(!r.ok)throw Error(r.status===403||r.status===429?label+': dostęp ograniczony lub limit API. Spróbuj później.':label+' HTTP '+r.status);return r.json();}


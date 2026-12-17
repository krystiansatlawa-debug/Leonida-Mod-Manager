export function searchUrl(query='',page=1,sort='updated') {
 const q=['GTA VI in:name,description,readme','mod',query.trim()].filter(Boolean).join(' ');
 return `https://api.github.com/search/repositories?${new URLSearchParams({q,sort,order:'desc',per_page:'24',page:String(page)})}`;
}
export function normalize(r){return {id:r.id,name:r.name,owner:r.owner?.login,description:r.description||'Brak opisu',stars:r.stargazers_count,url:r.html_url,fullName:r.full_name,updated:r.updated_at,topics:Array.isArray(r.topics)?r.topics:[]};}
export function releaseUrl(fullName){return 'https://api.github.com/repos/'+fullName.split('/').map(encodeURIComponent).join('/')+'/releases?per_page=10';}
export async function request(url,signal){const r=await fetch(url,{signal,headers:{Accept:'application/vnd.github+json'}});if(!r.ok)throw Error(r.status===403||r.status===429?'Limit GitHub API. Spróbuj później.':`GitHub HTTP ${r.status}`);return r.json();}

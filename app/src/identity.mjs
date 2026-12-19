export function githubIdentity(raw){
 try{const u=new URL(raw);if(u.protocol!=='https:'||u.hostname!=='github.com'||u.username||u.password||u.port)return null;const p=u.pathname.split('/').filter(Boolean);if(p.length<2||!p.slice(0,2).every(x=>/^[a-zA-Z0-9_.-]+$/.test(x)))return null;return (p[0]+'/'+p[1].replace(/\.git$/i,'')).toLowerCase();}catch{return null;}
}
export function dedupe(items){
 const map=new Map();
 for(const x of items){
  if(!x?.url)continue;
  const gh=githubIdentity(x.canonicalUrl||x.url);
  const key=gh?'github:'+gh:x.url.replace(/\/$/,'');
  const old=map.get(key),origins=[...new Set([...(old?.origins||[]),old?.origin,...(x.origins||[]),x.origin].filter(Boolean))];
  const winner=!old||old.id?.startsWith('saved:')&&!x.id?.startsWith('saved:')?x:old;
  map.set(key,{...winner,origin:origins[0]||'',origins,sources:[...new Set([...(old?.sources||[]),old?.source,x.source].filter(Boolean))]});
 }return [...map.values()];
}
export function originalAsset(raw,fullName){try{const u=new URL(raw);return u.protocol==='https:'&&u.hostname==='github.com'&&!u.username&&!u.password&&!u.port&&githubIdentity(raw)===fullName.toLowerCase()&&u.pathname.split('/').filter(Boolean).slice(2,4).join('/')==='releases/download'?u.href:null;}catch{return null;}}


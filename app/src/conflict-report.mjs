import {checkRequirements} from './compatibility.mjs';
const norm=s=>String(s||'').replaceAll('\\','/').toLowerCase();
export function buildConflictReport(records,recipes,{external=[],runtime=[],ownership=[],integrity=[],logs=[]}={}){
 const byId=new Map(records.map(r=>[r.id,r]));
 const findings=[];
 function add(kind,message,ids=[],paths=[]){
  findings.push({kind,message,ids:[...new Set(ids.filter(id=>byId.has(id)))],paths});
 }
 const owners=paths=>records.filter(r=>r.files.some(f=>paths.some(p=>norm(f.path)===norm(p)))).map(r=>r.id);
 for(const c of ownership)add('conflict','Kilka modów zgłasza ten sam plik.',c.installations,[c.path]);
 for(const c of runtime)if(c.code!=='identical_candidates')add('review',c.message,owners(c.paths),c.paths);
 for(const c of integrity){
  if(c.missing.length)add('warning','Brakujące pliki moda.',[c.id],c.missing);
  if(c.changed.length)add('review','Pliki moda zostały zmienione.',[c.id],c.changed);
 }
 const requirements=checkRequirements(records,recipes,external);
 for(const c of requirements.filter(x=>x.status==='warning')){
  const ids=records.filter(r=>(r.source?.repository?.split('/').at(-1)||r.id)===c.name).map(r=>r.id);
  add('warning',c.name+' · '+c.message,ids);
 }
 for(const log of logs)for(const f of log.findings||[]){
  if(!['crash','load','dependency','version'].includes(f.kind))continue;
  const line=norm(f.line);
  const ids=records.filter(r=>{const name=r.source?.repository?.split('/').at(-1);return name&&name.length>=4&&line.includes(norm(name));}).map(r=>r.id);
  add('review','Log '+log.file+' · '+f.suggestion,ids);
 }
 const candidates=[...new Set(findings.flatMap(x=>x.ids))];
 return {findings,candidates,unknownRequirements:requirements.filter(x=>x.status==='unknown').length};
}

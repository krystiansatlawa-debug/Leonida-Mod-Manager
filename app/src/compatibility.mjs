import {compareVersions} from './releases.mjs';
import {frameworks} from './recipes.mjs';
export function checkRequirements(records,recipes,external=[]){
 const installed=[...records,...external.map(x=>({source:{repository:x.repository,tag:x.version},luau:x.luau}))];
 return records.flatMap(record=>{
  const repository=record.source?.repository;
  const config=repository&&recipes[repository.toLowerCase()];
  const name=repository?.split('/').at(-1)||record.id;
  if(!config)return [{name,status:'unknown',message:'Brak zapisanego opisu wymagań.'}];
  if(!config.requires?.length)return [{name,status:'unknown',message:'Brak zadeklarowanych zależności. Zgodność z grą wymaga testu.'}];
  return config.requires.map(req=>{
   const framework=frameworks[req.framework];
   if(!framework)return {name,status:'unknown',message:'Nieznana zależność.'};
   const found=installed.find(x=>x.source?.repository?.toLowerCase()===framework.repository.toLowerCase());
   if(!found)return {name,status:'warning',message:'Brak '+framework.name+'.'};
   if(config.layout==='vise-script'&&req.framework==='vise'&&found.luau===false)return {name,status:'warning',message:'VISE bez modułu Luau.'};
   const comparison=compareVersions(found.source.tag,req.minimum);
   if(comparison===null)return {name,status:'unknown',message:'Nieznana wersja '+framework.name+'.'};
   return comparison<0?{name,status:'warning',message:'Wymagana nowsza wersja '+framework.name+' ('+req.minimum+').'}:{name,status:'ok',message:framework.name+' spełnia zapisane wymaganie.'};
  });
 });
}

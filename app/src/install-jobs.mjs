// A single queue runs dependencies before the mod. Existing backend operations
// provide the file registry, backups and conflict checks.
export async function runInstallPlan(plan,{invoke,onProgress=()=>{},records=[],updateId=null,onPreview=async()=>true}){
 const completed=[];
 for(const step of plan){
  onProgress('Pobieranie: '+step.name);
  const same=records.find(r=>r.source?.repository?.toLowerCase()===step.repository.toLowerCase());
  if(step.dependency&&!step.repairId&&same?.source.tag===step.tag){completed.push(step);continue;}
  const result=await invoke('download_asset',{url:step.asset.browser_download_url,expectedSize:step.asset.size});
  const match=String(result).match(/([0-9a-f]{8}-[0-9a-f-]{27,})\.download/i);
  if(!match)throw Error('Nie można rozpoznać pobranej paczki.');
  const staged=await invoke('stage_zip',{name:match[1]+'.download'});
  const prepared=await invoke('prepare_package',{stageId:staged.id,layout:step.layout,gamePath:step.root});
  onProgress('Sprawdzanie plików: '+step.name);
  if(step.repairId){
   await invoke('repair_install',{installId:step.repairId,stageId:prepared.id});
  }else if(updateId&&!step.dependency){
   await invoke('apply_update',{installId:updateId,stageId:prepared.id});
  }else if(same){
   throw Error('Ten projekt jest już zainstalowany. Użyj aktualizacji w „Moje mody”.');
  }else{
   const check=await invoke('preview_install',{stageId:prepared.id,gamePath:step.root});
   const conflicts=check.filter(x=>x.status!=='new_file');
   if(!await onPreview(step.name,check))throw Error('Anulowano instalację. Pobrana paczka została zachowana.');
   if(conflicts.length)throw Error('Konflikt plików: '+conflicts.slice(0,5).map(x=>x.path+' ('+x.status+')').join(', ')+'. Zachowano pobraną paczkę.');
   onProgress('Instalowanie: '+step.name);
   await invoke('install_new_files',{stageId:prepared.id,gamePath:step.root});
  }
  completed.push(step);
 }
 return completed;
}

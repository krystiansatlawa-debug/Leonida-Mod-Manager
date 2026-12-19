import {invoke as nativeInvoke} from '@tauri-apps/api/core';
// Record operation names and failures only. Arguments and results may contain private data.
const audited=new Set(['download_asset','stage_zip','stage_local_archive','prepare_package','install_new_files','apply_update','repair_install','disable_mod','enable_mod','uninstall_disabled','restore_version','write_mod_config','copy_migration','save_snapshot','restore_snapshot','rebuild_copy','apply_plugin_order','restore_plugin_order','launch_vodka']);
export function recordLog(level,message){
 if(typeof window==='undefined'||!window.__TAURI_INTERNALS__)return;
 nativeInvoke('log_event',{level,message:String(message).slice(0,2000)}).catch(()=>{});
}
export async function invoke(command,args,options){
 try{
  const result=await nativeInvoke(command,args,options);
  if(audited.has(command))recordLog('info',command+' — zakończono.');
  return result;
 }catch(error){
  if(command!=='log_event')recordLog('error',command+' — '+String(error));
  throw error;
 }
}
if(typeof window!=='undefined'){
 window.addEventListener('error',e=>recordLog('error','Błąd interfejsu — '+(e.message||'nieznany')));
 window.addEventListener('unhandledrejection',e=>recordLog('error','Nieobsłużona operacja — '+String(e.reason)));
}

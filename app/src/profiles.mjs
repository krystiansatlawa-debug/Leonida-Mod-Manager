export const profileKey=root=>'leonida.profiles.'+root.replaceAll('\\','/').replace(/\/$/,'').toLowerCase();
export function readProfiles(root){
 try{return JSON.parse(localStorage.getItem(profileKey(root)))||{profiles:[],backups:{}};}catch{return {profiles:[],backups:{}};}
}
export function writeProfiles(root,data){localStorage.setItem(profileKey(root),JSON.stringify(data));}
export function makeProfile(name,records){
 const clean=name.trim();
 if(!clean||clean.length>60)throw Error('Podaj nazwę do 60 znaków.');
 return {id:crypto.randomUUID(),name:clean,ids:records.map(r=>r.id),sources:Object.fromEntries(records.filter(r=>portableSource(r.source)).map(r=>[r.id,portableSource(r.source)]))};
}
// Each operation uses the same verified backups as the regular mod controls.
// Persist backup IDs immediately so an interrupted switch can be resumed.
export async function switchProfile(profile,{records,data,save,invoke}){
 const wanted=new Set(profile.ids), active=new Set(records.map(r=>r.id));
 const missing=[...wanted].filter(id=>!active.has(id)&&!data.backups[id]);
 if(missing.length)throw Error('Brakuje kopii części modów. Zapisz profil ponownie.');
 const changes=[];
 async function disable(id){
  const result=await invoke('disable_mod',{installId:id});
  const backup=String(result).match(/Kopia: ([0-9a-f-]{36})/i)?.[1];
  if(!backup)throw Error('Nie rozpoznano kopii zapasowej.');
  data.backups[id]=backup;save(data);active.delete(id);
 }
 async function enable(id){
  await invoke('enable_mod',{backupId:data.backups[id]});active.add(id);
 }
 try{
  for(const id of active)if(!wanted.has(id)){await disable(id);changes.push(['disable',id]);}
  for(const id of wanted)if(!active.has(id)){await enable(id);changes.push(['enable',id]);}
 }catch(error){
  const failures=[];
  for(const [action,id] of changes.reverse()){
   try{if(action==='disable')await enable(id);else await disable(id);}catch{failures.push(id);}
  }
  throw Error(String(error)+(failures.length?' Nie udało się cofnąć części zmian. Sprawdź kopie zapasowe.':' Zakończono próbę cofnięcia zmian.'));
 }
 data.active=profile.id;save(data);
}

// Portable profiles contain project references only, never executable files or local paths.
function portableSource(source){
 const repository=String(source?.repository||'').toLowerCase();
 const tag=String(source?.tag||'');
 if(!/^[a-z0-9][a-z0-9-]{0,38}\/[a-z0-9_.-]{1,100}$/.test(repository)||['.','..'].includes(repository.split('/')[1])||!tag||tag.length>120||/[\x00-\x1f]/.test(tag))return null;
 return {repository,tag};
}
export function exportProfile(profile,records){
 const byId=new Map(records.map(r=>[r.id,r]));
 const mods=profile.ids.map(id=>portableSource(byId.get(id)?.source||profile.sources?.[id]));
 if(mods.some(x=>!x))throw Error('Brakuje źródła lub wersji części modów. Włącz profil i zapisz go ponownie.');
 const data={format:'leonida-profile',schema:1,name:profile.name,mods};
 validatePortableProfile(data);
 return JSON.stringify(data,null,2);
}
export function validatePortableProfile(data){
 if(!data||data.format!=='leonida-profile'||data.schema!==1||typeof data.name!=='string'||!data.name.trim()||data.name.trim().length>60||!Array.isArray(data.mods)||data.mods.length>200)throw Error('Nieprawidłowy profil Leonida.');
 const seen=new Set(),mods=data.mods.map(item=>{
  const mod=portableSource(item);if(!mod||seen.has(mod.repository))throw Error('Nieprawidłowy lub powtórzony projekt w profilu.');
  seen.add(mod.repository);return mod;
 });
 return {name:data.name.trim(),mods};
}
export function importPreview(raw,records){
 if(typeof raw!=='string'||raw.length>65536)throw Error('Profil jest zbyt duży.');
 let data;try{data=JSON.parse(raw);}catch{throw Error('Nieprawidłowy JSON profilu.');}
 const profile=validatePortableProfile(data);
 const matches=[],missing=[];
 for(const mod of profile.mods){
  const found=records.find(r=>portableSource(r.source)?.repository===mod.repository);
  if(found&&String(found.source.tag)===mod.tag)matches.push(found);
  else missing.push({...mod,installedTag:found?.source?.tag||null});
 }
 return {...profile,matches,missing};
}

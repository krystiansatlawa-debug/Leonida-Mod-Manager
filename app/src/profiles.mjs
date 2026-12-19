export const profileKey=root=>'leonida.profiles.'+root.replaceAll('\\','/').replace(/\/$/,'').toLowerCase();
export function readProfiles(root){
 try{return JSON.parse(localStorage.getItem(profileKey(root)))||{profiles:[],backups:{}};}catch{return {profiles:[],backups:{}};}
}
export function writeProfiles(root,data){localStorage.setItem(profileKey(root),JSON.stringify(data));}
export function makeProfile(name,records){
 const clean=name.trim();
 if(!clean||clean.length>60)throw Error('Podaj nazwę do 60 znaków.');
 return {id:crypto.randomUUID(),name:clean,ids:records.map(r=>r.id)};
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

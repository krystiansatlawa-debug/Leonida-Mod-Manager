// Explicit, copy-only migration between user-selected corresponding folders.
use std::{fs,io::{Read,Write},path::{Path,PathBuf}};
use sha2::{Sha256,Digest};
use serde::Serialize;

fn plain(p:&Path,dir:bool)->bool{
 fs::symlink_metadata(p).map(|m|{
  let ok=(if dir{m.is_dir()}else{m.is_file()}) && !m.file_type().is_symlink();
  #[cfg(windows)] {use std::os::windows::fs::MetadataExt;return ok&&m.file_attributes()&0x400==0;}
  #[cfg(not(windows))] {ok}
 }).unwrap_or(false)
}
fn hash(p:&Path)->Result<String,String>{
 if !plain(p,false){return Err("Nieprawidłowy plik.".into())}
 let mut f=fs::File::open(p).map_err(|e|e.to_string())?;let mut h=Sha256::new();let mut b=[0u8;65536];
 loop{let n=f.read(&mut b).map_err(|e|e.to_string())?;if n==0{break}h.update(&b[..n]);}
 Ok(format!("{:x}",h.finalize()))
}
fn root(raw:&str,kind:&str)->Result<PathBuf,String>{
 let p=PathBuf::from(raw);
 let name_ok=p.file_name().and_then(|n|n.to_str()).is_some_and(|n|{
  if kind=="saves"{matches!(n.to_ascii_lowercase().as_str(),"saves"|"save"|"savegames"|"savegame"|"savedata"|"save_data")}else{n.eq_ignore_ascii_case(kind)}
 });
 if !p.is_absolute()||!plain(&p,true)||!name_ok{
  return Err(format!("Wybierz istniejący folder typu {kind}."))
 }
 p.canonicalize().map_err(|e|e.to_string())
}
fn accepted(rel:&Path,kind:&str)->bool{
 let s=rel.to_string_lossy().replace('\\',"/").to_ascii_lowercase();
 if s.split('/').any(|p|p.is_empty()||p=="."||p==".."||p.contains(':')){return false}
 let leaf=s.rsplit('/').next().unwrap_or("");
 if kind=="saves"{
  return !matches!(leaf.rsplit('.').next().unwrap_or(""),"exe"|"dll"|"asi"|"bat"|"cmd"|"ps1"|"com"|"scr"|"msi"|"lnk"|"lua"|"luau"|"vbs"|"js"|"jar"|"reg"|"cpl");
 }
 !matches!(leaf,"vise_core.dll"|"xinput1_4.dll"|"vicehook.dll"|"scripthookvi.dll"|"vise-bundle.json"|"vise.ini"|"vise-luau.asi"|"vise-menu.asi"|"vise-vfs.asi"|"vicehook.ini")
}
fn collect(root:&Path,dir:&Path,kind:&str,depth:u8,out:&mut Vec<PathBuf>,total:&mut u64)->Result<(),String>{
 if depth>12{return Err("Zbyt głęboka struktura folderów.".into())}
 for entry in fs::read_dir(dir).map_err(|e|e.to_string())?{
  let p=entry.map_err(|e|e.to_string())?.path();
  if plain(&p,true){collect(root,&p,kind,depth+1,out,total)?;}
  else if plain(&p,false){
   let rel=p.strip_prefix(root).map_err(|e|e.to_string())?;
   if !accepted(rel,kind){continue}
   *total=total.checked_add(fs::metadata(&p).map_err(|e|e.to_string())?.len()).ok_or("Przekroczono limit.")?;
   if *total>4*1024*1024*1024||out.len()>=10000{return Err("Limit migracji 4 GiB lub 10 000 plików.".into())}
   out.push(rel.to_path_buf());
  }else{return Err("Wykryto dowiązanie lub nieobsługiwany plik.".into())}
 }Ok(())
}
fn target(root:&Path,rel:&Path,create:bool)->Result<PathBuf,String>{
 let mut p=root.to_path_buf();
 let parts:Vec<_>=rel.components().collect();
 for (i,c) in parts.iter().enumerate(){
  if !matches!(c,std::path::Component::Normal(_)){return Err("Nieprawidłowa ścieżka.".into())}
  p.push(c.as_os_str());
  if i+1<parts.len(){
   if p.exists(){if !plain(&p,true){return Err("Niebezpieczny katalog docelowy.".into())}}
   else if create{fs::create_dir(&p).map_err(|e|e.to_string())?;}
  }
 }Ok(p)
}
#[derive(Serialize)]pub struct Item{path:String,status:String}
#[derive(Serialize)]pub struct Plan{items:Vec<Item>,token:String}
fn plan(source:&str,dest:&str,kind:&str)->Result<(Plan,PathBuf,PathBuf,Vec<(PathBuf,String)>),String>{
 if !matches!(kind,"mods"|"plugins"|"scripts"|"saves"){return Err("Nieobsługiwany rodzaj folderu.".into())}
 let src=root(source,kind)?;let dst=root(dest,kind)?;
 if src.starts_with(&dst)||dst.starts_with(&src){return Err("Foldery muszą być rozłączne.".into())}
 let mut files=vec![];collect(&src,&src,kind,0,&mut files,&mut 0)?;files.sort();
 let mut items=vec![];let mut copies=vec![];let mut digest=Sha256::new();
 digest.update(src.to_string_lossy().as_bytes());digest.update(dst.to_string_lossy().as_bytes());digest.update(kind.as_bytes());
 for rel in files{
  let sh=hash(&src.join(&rel))?;let to=target(&dst,&rel,false)?;
  let status=if !to.exists(){"new"}else if plain(&to,false)&&hash(&to)?==sh{"identical"}else{"conflict"};
  digest.update(rel.to_string_lossy().as_bytes());digest.update(sh.as_bytes());digest.update(status.as_bytes());if status=="conflict"&&plain(&to,false){digest.update(hash(&to)?.as_bytes());}
  if status=="new"{copies.push((rel.clone(),sh));}
  items.push(Item{path:rel.to_string_lossy().into_owned(),status:status.into()});
 }
 Ok((Plan{items,token:format!("{:x}",digest.finalize())},src,dst,copies))
}
#[tauri::command]
pub async fn preview_migration(source:String,dest:String,kind:String)->Result<Plan,String>{
 tauri::async_runtime::spawn_blocking(move||plan(&source,&dest,&kind).map(|x|x.0)).await.map_err(|e|e.to_string())?
}
#[tauri::command]
pub async fn copy_migration(source:String,dest:String,kind:String,token:String)->Result<usize,String>{
 crate::vodka::ensure_game_stopped()?;
 #[cfg(windows)] {
  let r=std::process::Command::new("tasklist.exe").args(["/FO","CSV","/NH"]).output().map_err(|e|e.to_string())?;
  if !r.status.success(){return Err("Nie można sprawdzić procesów gry.".into())}
  let list=String::from_utf8_lossy(&r.stdout).to_ascii_lowercase();
  if ["\"larp.exe\"","\"larp-launcher.exe\"","\"game_scarlett_master.exe\""].iter().any(|n|list.contains(n)){
   return Err("Zamknij grę i launchery przed kopiowaniem.".into())
  }
 }
 tauri::async_runtime::spawn_blocking(move||{
  let (p,src,dst,copies)=plan(&source,&dest,&kind)?;
  if p.token!=token{return Err("Foldery zmieniły się od podglądu. Sprawdź je ponownie.".into())}
  let mut created:Vec<(PathBuf,String)>=vec![];
  let result=(||->Result<(),String>{
   for (rel,expected) in &copies{
    let from=src.join(rel);if hash(&from)?!=*expected{return Err("Źródło zmieniło się.".into())}
    let to=target(&dst,rel,true)?;
    let mut out=fs::OpenOptions::new().create_new(true).write(true).open(&to).map_err(|e|e.to_string())?;
    created.push((to.clone(),expected.clone()));
    let mut input=fs::File::open(from).map_err(|e|e.to_string())?;
    std::io::copy(&mut input,&mut out).map_err(|e|e.to_string())?;out.sync_all().map_err(|e|e.to_string())?;drop(out);
    if hash(&to)?!=*expected{return Err("Niezgodna suma kopii.".into())}
   }Ok(())
  })();
  if let Err(e)=result{
   let mut left=vec![];
   for (p,h) in created{if hash(&p).ok().as_ref()==Some(&h){if fs::remove_file(&p).is_err(){left.push(p.display().to_string());}}else{left.push(p.display().to_string());}}
   return Err(format!("{e} Sprawdź niepełne kopie: {}",left.join(", ")))
  }
  Ok(copies.len())
 }).await.map_err(|e|e.to_string())?
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn filters(){assert!(!accepted(Path::new("ViceHook.dll"),"mods"));assert!(accepted(Path::new("example.asi"),"mods"));assert!(!accepted(Path::new("bad.exe"),"saves"));}
 #[test]fn preview_conflicts(){
  let root=std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
  let a=root.join("a/mods");let b=root.join("b/mods");fs::create_dir_all(&a).unwrap();fs::create_dir_all(&b).unwrap();
  fs::write(a.join("x.asi"),b"a").unwrap();fs::write(b.join("x.asi"),b"b").unwrap();
  let (p,_,_,copies)=plan(a.to_str().unwrap(),b.to_str().unwrap(),"mods").unwrap();
  assert_eq!(p.items[0].status,"conflict");assert!(copies.is_empty());fs::remove_dir_all(root).unwrap();
 }
}

#[derive(Serialize,serde::Deserialize,Clone)]
pub struct SaveSnapshot {id:String,name:String,created:u64}
fn snapshot_dir(app:&tauri::AppHandle)->Result<PathBuf,String>{
 use tauri::Manager;
 let p=app.path().app_local_data_dir().map_err(|e|e.to_string())?.join("save-snapshots");
 fs::create_dir_all(&p).map_err(|e|e.to_string())?;
 if !plain(&p,true){return Err("Niebezpieczny katalog kopii.".into())}Ok(p)
}
fn snapshot_source(base:&Path,id:&str)->Result<PathBuf,String>{
 let id=uuid::Uuid::parse_str(id).map_err(|e|e.to_string())?.to_string();
 let dir=base.join(id);if !plain(&dir,true){return Err("Brak kopii zapisów.".into())}
 let p=dir.join("saves");if !plain(&p,true){return Err("Nieprawidłowa kopia.".into())}Ok(p)
}
#[tauri::command]
pub async fn save_snapshot(app:tauri::AppHandle,source:String,name:String)->Result<SaveSnapshot,String>{
 let name=name.trim().chars().take(60).collect::<String>();if name.is_empty(){return Err("Podaj nazwę kopii.".into())}
 let base=snapshot_dir(&app)?;let id=uuid::Uuid::new_v4().to_string();let dir=base.join(&id);
 fs::create_dir(&dir).map_err(|e|e.to_string())?;let dest=dir.join("saves");
 fs::create_dir(&dest).map_err(|e|e.to_string())?;
 let result=async{
  let dest=dest.display().to_string();let preview=preview_migration(source.clone(),dest.clone(),"saves".into()).await?;
  copy_migration(source,dest,"saves".into(),preview.token).await?;
  let item=SaveSnapshot{id,name,created:std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_secs()};
  fs::write(dir.join("snapshot.json"),serde_json::to_vec_pretty(&item).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
  Ok(item)
 }.await;
 if result.is_err(){let _=fs::remove_dir_all(&dir);}result
}
#[tauri::command]
pub async fn list_snapshots(app:tauri::AppHandle)->Result<Vec<SaveSnapshot>,String>{
 let base=snapshot_dir(&app)?;
 tauri::async_runtime::spawn_blocking(move||{
  let mut out=vec![];for e in fs::read_dir(base).map_err(|e|e.to_string())?{
   let e=e.map_err(|e|e.to_string())?;let id=e.file_name().to_string_lossy().into_owned();
   if uuid::Uuid::parse_str(&id).is_err()||!plain(&e.path(),true){continue}
   let p=e.path().join("snapshot.json");if !plain(&p,false)||fs::metadata(&p).map(|m|m.len()>4096).unwrap_or(true){continue}
   if let Ok(item)=serde_json::from_slice::<SaveSnapshot>(&fs::read(p).map_err(|e|e.to_string())?){if item.id==id{out.push(item)}}
  }out.sort_by_key(|x|std::cmp::Reverse(x.created));Ok(out)
 }).await.map_err(|e|e.to_string())?
}
#[tauri::command]
pub async fn preview_snapshot(app:tauri::AppHandle,id:String,dest:String)->Result<Plan,String>{
 let src=snapshot_source(&snapshot_dir(&app)?,&id)?;
 preview_migration(src.display().to_string(),dest,"saves".into()).await
}
#[tauri::command]
pub async fn restore_snapshot(app:tauri::AppHandle,id:String,dest:String,token:String)->Result<String,String>{
 crate::vodka::ensure_game_stopped()?;
 let src=snapshot_source(&snapshot_dir(&app)?,&id)?;
 let initial=plan(src.to_str().ok_or("Nieprawidłowa ścieżka.")?,&dest,"saves")?;
 if initial.0.token!=token{return Err("Zapisy zmieniły się od podglądu.".into())}
 // Preserve the complete destination before changing any existing file.
 let backup=save_snapshot(app.clone(),dest.clone(),"Przed przywróceniem".into()).await?;
 let backup_src=snapshot_source(&snapshot_dir(&app)?,&backup.id)?;
 tauri::async_runtime::spawn_blocking(move||{
  let (p,src,dst,_)=plan(src.to_str().ok_or("Nieprawidłowa ścieżka.")?,&dest,"saves")?;
  if p.token!=token{return Err(format!("Zapisy zmieniły się. Kopia: {}",backup.id))}
  let mut changed:Vec<(PathBuf,Option<String>,String)>=vec![];
  let result=(||->Result<(),String>{
   for item in p.items{
    if item.status=="identical"{continue}
    let rel=Path::new(&item.path);let from=src.join(rel);let new=hash(&from)?;let to=target(&dst,rel,true)?;
    if item.status=="new"{
     let mut out=fs::OpenOptions::new().create_new(true).write(true).open(&to).map_err(|e|e.to_string())?;
     let mut input=fs::File::open(&from).map_err(|e|e.to_string())?;
     std::io::copy(&mut input,&mut out).map_err(|e|e.to_string())?;out.sync_all().map_err(|e|e.to_string())?;drop(out);
     changed.push((rel.to_path_buf(),None,new.clone()));
     if hash(&to)?!=new{return Err("Niezgodna suma zapisu.".into())}
    }else{
     let old=hash(&to)?;let bak=backup_src.join(rel);
     if hash(&bak)?!=old{return Err("Zapis zmienił się po wykonaniu kopii.".into())}
     crate::install_plan::replace_checked(&to,&from,&old)?;
     changed.push((rel.to_path_buf(),Some(old),new));
    }
   }Ok(())
  })();
  if let Err(e)=result{
   let mut failures=vec![];
   for (rel,old,new) in changed.iter().rev(){
    let to=dst.join(rel);
    let ok=if let Some(h)=old{crate::install_plan::replace_checked(&to,&backup_src.join(rel),new).is_ok()&&hash(&to).ok().as_ref()==Some(h)}
      else{hash(&to).ok().as_ref()==Some(new)&&fs::remove_file(&to).is_ok()};
    if !ok{failures.push(rel.display().to_string())}
   }
   return Err(format!("{e} Kopia {}. Sprawdź: {}",backup.id,failures.join(", ")))
  }
  Ok(format!("Przywrócono {} plików. Kopia poprzednich zapisów: {}",changed.len(),backup.id))
 }).await.map_err(|e|e.to_string())?
}

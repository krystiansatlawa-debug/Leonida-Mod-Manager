// VISE loads plugins by filename. Only unmanaged top-level third-party ASI files are renamed.
use std::{fs,path::{Path,PathBuf}};
use sha2::{Digest,Sha256};
use serde::{Serialize,Deserialize};
use tauri::Manager;
fn regular(p:&Path)->bool{
 fs::symlink_metadata(p).map(|m|{
  let ok=m.is_file()&&!m.file_type().is_symlink();
  #[cfg(windows)] {use std::os::windows::fs::MetadataExt;return ok&&m.file_attributes()&0x400==0;}
  #[cfg(not(windows))] {ok}
 }).unwrap_or(false)
}
fn dir(p:&Path)->bool{
 fs::symlink_metadata(p).map(|m|{
  let ok=m.is_dir()&&!m.file_type().is_symlink();
  #[cfg(windows)] {use std::os::windows::fs::MetadataExt;return ok&&m.file_attributes()&0x400==0;}
  #[cfg(not(windows))] {ok}
 }).unwrap_or(false)
}
fn hash(p:&Path)->Result<String,String>{if !regular(p){return Err("Nieprawidłowy plik.".into())}if fs::metadata(p).map_err(|e|e.to_string())?.len()>256*1024*1024{return Err("Wtyczka przekracza 256 MiB.".into())}Ok(format!("{:x}",Sha256::digest(fs::read(p).map_err(|e|e.to_string())?)))}
fn location(path:&str)->Result<(PathBuf,PathBuf),String>{
 let root=crate::vodka::resolved_root(path)?;
 let runtime=if crate::vodka::larp_runtime(path){root.join("bin")}else{root.clone()};
 if !regular(&runtime.join("vise_core.dll")){return Err("Nie wykryto VISE.".into())}
 let plugins=runtime.join("plugins");if !dir(&plugins){return Err("Brak folderu plugins.".into())}Ok((root,plugins))
}
fn name_ok(s:&str)->bool{
 !s.is_empty()&&!s.contains(['/', '\\', ':'])&&!s.starts_with('.')&&s.to_ascii_lowercase().ends_with(".asi")&&
 !s.to_ascii_lowercase().starts_with("vise-")&&!s.to_ascii_lowercase().starts_with("vise_")
}
#[derive(Serialize,Deserialize,Clone)]pub struct Move{from:String,to:String,hash:String}
#[derive(Serialize,Deserialize)]struct Journal{folder:String,moves:Vec<Move>}
fn journal(app:&tauri::AppHandle,root:&Path)->Result<PathBuf,String>{
 let base=app.path().app_local_data_dir().map_err(|e|e.to_string())?.join("plugin-order");
 fs::create_dir_all(&base).map_err(|e|e.to_string())?;if !dir(&base){return Err("Niebezpieczny katalog kopii.".into())}
 let key=format!("{:x}",Sha256::digest(root.to_string_lossy().to_lowercase().as_bytes()));Ok(base.join(format!("{key}.json")))
}
#[derive(Serialize)]pub struct OrderList{names:Vec<String>,can_restore:bool}
#[tauri::command]
pub async fn list_plugin_order(app:tauri::AppHandle,path:String)->Result<OrderList,String>{
 let (root,plugins)=location(&path)?;let j=journal(&app,&root)?;
 let records=crate::install_plan::installed_records(app).await?;
 let mut managed=std::collections::BTreeSet::new();
 for r in records{if PathBuf::from(r.root).canonicalize().ok()==root.canonicalize().ok(){for f in r.files{managed.insert(f.path.replace('\\',"/").to_ascii_lowercase());}}}
 let rel=plugins.strip_prefix(&root).map_err(|e|e.to_string())?.to_string_lossy().replace('\\',"/");
 let mut names=vec![];
 for e in fs::read_dir(plugins).map_err(|e|e.to_string())?{let e=e.map_err(|e|e.to_string())?;let n=e.file_name().to_string_lossy().into_owned();
  if name_ok(&n)&&regular(&e.path())&&!managed.contains(&format!("{rel}/{n}").to_ascii_lowercase()){names.push(n)}
 }
 names.sort_by_key(|s|s.to_ascii_lowercase());Ok(OrderList{names,can_restore:j.exists()})
}
#[tauri::command]
pub async fn apply_plugin_order(app:tauri::AppHandle,path:String,names:Vec<String>)->Result<String,String>{
 crate::vodka::ensure_game_stopped()?;
 let allowed=list_plugin_order(app.clone(),path.clone()).await?;
 if allowed.can_restore{return Err("Najpierw przywróć poprzednią kolejność.".into())}
 let mut a=allowed.names.clone();let mut b=names.clone();a.sort();b.sort();
 if a!=b||names.is_empty()||names.len()>9999{return Err("Lista wtyczek zmieniła się.".into())}
 let (root,folder)=location(&path)?;let j=journal(&app,&root)?;
 tauri::async_runtime::spawn_blocking(move||{
  let mut moves=vec![];
  for (i,n) in names.iter().enumerate(){if !name_ok(n){return Err("Nieprawidłowa nazwa.".into())}
   let to=format!("Leonida_{:04}_{}",i+1,n);
   if folder.join(&to).exists(){return Err("Nazwa docelowa już istnieje.".into())}
   moves.push(Move{from:n.clone(),to,hash:hash(&folder.join(n))?});
  }
  let data=serde_json::to_vec_pretty(&Journal{folder:folder.display().to_string(),moves:moves.clone()}).map_err(|e|e.to_string())?;
  use std::io::Write;
  let mut f=fs::OpenOptions::new().create_new(true).write(true).open(&j).map_err(|e|e.to_string())?;
  f.write_all(&data).map_err(|e|e.to_string())?;f.sync_all().map_err(|e|e.to_string())?;drop(f);
  let mut done=vec![];
  for m in &moves{
   let from=folder.join(&m.from);let to=folder.join(&m.to);
   let result=if hash(&from).ok().as_ref()!=Some(&m.hash)||to.exists(){Err("Plik zmienił się.".into())}else{fs::rename(&from,&to).map_err(|e|e.to_string())};
   if let Err(e)=result{for old in done.iter().rev(){let old:&Move=old;let _=fs::rename(folder.join(&old.to),folder.join(&old.from));}return Err(format!("{e} Zachowano dziennik przywracania."))}
   done.push(m.clone());
  }Ok("Zmieniono kolejność wtyczek VISE.".into())
 }).await.map_err(|e|e.to_string())?
}
#[tauri::command]
pub async fn restore_plugin_order(app:tauri::AppHandle,path:String)->Result<String,String>{
 crate::vodka::ensure_game_stopped()?;
 let (root,folder)=location(&path)?;let j=journal(&app,&root)?;
 tauri::async_runtime::spawn_blocking(move||{
  if !regular(&j)||fs::metadata(&j).map_err(|e|e.to_string())?.len()>4*1024*1024{return Err("Brak dziennika.".into())}
  let data:Journal=serde_json::from_slice(&fs::read(&j).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
  if PathBuf::from(data.folder)!=folder{return Err("Niezgodny folder.".into())}
  for m in &data.moves{
   if !name_ok(&m.from)||!name_ok(&m.to){return Err("Nieprawidłowy dziennik.".into())}
   let from=folder.join(&m.from);let to=folder.join(&m.to);
   let original=from.exists()&&hash(&from).ok().as_ref()==Some(&m.hash)&&!to.exists();
   let renamed=to.exists()&&hash(&to).ok().as_ref()==Some(&m.hash)&&!from.exists();
   if !original&&!renamed{return Err("Pliki zmieniły się. Zachowano dziennik.".into())}
  }
  for m in data.moves{let to=folder.join(m.to);if to.exists(){fs::rename(to,folder.join(m.from)).map_err(|e|e.to_string())?;}}
  fs::remove_file(j).map_err(|e|e.to_string())?;Ok("Przywrócono nazwy wtyczek.".into())
 }).await.map_err(|e|e.to_string())?
}
#[cfg(test)]mod tests{use super::*;#[test]fn names(){assert!(name_ok("test.asi"));assert!(!name_ok("../test.asi"));assert!(!name_ok("vise-menu.asi"));}}

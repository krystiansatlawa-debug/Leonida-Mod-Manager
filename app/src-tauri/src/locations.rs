// Read-only discovery of known runtime files and save directories.
use serde::Serialize;
use std::{collections::BTreeMap,fs,path::{Path,PathBuf}};

#[derive(Serialize)]
pub struct FrameworkLocation {
 name:String,
 expected:Vec<String>,
 found:Vec<String>,
 status:String,
 version:Option<String>,
}
#[derive(Serialize)]
pub struct SaveLocation { path:String, kind:String }
#[derive(Serialize)]
pub struct Locations {
 root:String,
 frameworks:Vec<FrameworkLocation>,
 saves:Vec<SaveLocation>,
 limited:bool,
}
fn plain(p:&Path)->bool {
 fs::symlink_metadata(p).map(|m|{
  let ok=!m.file_type().is_symlink();
  #[cfg(windows)] {use std::os::windows::fs::MetadataExt; return ok && m.file_attributes()&0x400==0;}
  #[cfg(not(windows))] {ok}
 }).unwrap_or(false)
}
fn framework(root:&Path,name:&str,files:&[&str])->FrameworkLocation{
 let expected=files.iter().map(|f|root.join(f).display().to_string()).collect();
 let found:Vec<String>=files.iter().map(|f|root.join(f)).filter(|p|{
  // Check each parent to avoid following junctions in mods or plugins.
  let rel=p.strip_prefix(root).unwrap_or(p);
  let mut cur=root.to_path_buf();
  for part in rel.components(){cur.push(part);if !plain(&cur){return false}}
  p.is_file()
 }).map(|p|p.display().to_string()).collect();
 let status=if found.len()==files.len(){"found"}else if found.is_empty(){"missing"}else{"partial"};
 let version=found.first().and_then(|p|crate::dependencies::binary_info(Path::new(p),p).version);
 FrameworkLocation{name:name.into(),expected,found,status:status.into(),version}
}
fn save_dir(name:&str)->bool{
 matches!(name.to_ascii_lowercase().as_str(),"saves"|"save"|"savegames"|"savegame"|"savedata"|"save_data")
}
fn scan(dir:&Path,kind:&str,depth:u8,budget:&mut usize,out:&mut BTreeMap<String,SaveLocation>,limited:&mut bool){
 if !plain(dir)||!dir.is_dir(){return}
 if depth>5||*budget==0||out.len()>=100{*limited=true;return}
 let Ok(entries)=fs::read_dir(dir) else{return};
 for entry in entries.flatten(){
  if *budget==0||out.len()>=100{*limited=true;break}
  *budget-=1;
  let p=entry.path();if !plain(&p){continue}
  let name=entry.file_name().to_string_lossy().to_string();
  if p.is_dir(){
   if save_dir(&name){
    let path=p.display().to_string();
    out.entry(path.to_ascii_lowercase()).or_insert(SaveLocation{path,kind:kind.into()});
   }else{scan(&p,kind,depth+1,budget,out,limited)}
  }else if p.is_file()&&p.extension().and_then(|x|x.to_str()).is_some_and(|x|x.eq_ignore_ascii_case("sav")){
   let path=dir.display().to_string();
   out.entry(path.to_ascii_lowercase()).or_insert(SaveLocation{path,kind:kind.into()});
  }
 }
}
fn inspect(path:&str)->Result<Locations,String>{
 let root=crate::vodka::resolved_root(path)?;
 let runtime=if crate::vodka::larp_runtime(path){root.join("bin")}else{root.clone()};
 let frameworks=vec![
  framework(&runtime,"VISE",&["vise_core.dll","xinput1_4.dll"]),
  framework(&runtime,"VISE Luau",&["plugins/vise-luau.asi"]),
  framework(&root,"ScriptHook VI",&["mods/ScriptHookVI.dll"]),
  framework(&root,"ViceHook",&["mods/ViceHook.dll"]),
 ];
 let mut out=BTreeMap::new();let mut limited=false;let mut budget=15000;
 let mut data=vec![root.join("data")];
 if let Some(parent)=root.parent(){data.push(parent.join("data"));}
 if let Some(app)=std::env::var_os("APPDATA"){data.push(PathBuf::from(app).join("app.skuza.vodka/data"));}
 if let Some(p)=std::env::var_os("LARP_DATA_DIR"){if Path::new(&p).is_absolute(){data.push(PathBuf::from(p));}}
 let mut seen=std::collections::BTreeSet::new();
 for p in data{if seen.insert(p.to_string_lossy().to_ascii_lowercase()){scan(&p,"Zapisy gry",0,&mut budget,&mut out,&mut limited);}}
 for folder in ["mods","plugins","scripts"]{
  let p=root.join(folder);if plain(&p){scan(&p,"Możliwe zapisy moda",0,&mut budget,&mut out,&mut limited);}
 }
 Ok(Locations{root:root.display().to_string(),frameworks,saves:out.into_values().collect(),limited})
}
#[tauri::command]
pub async fn inspect_locations(path:String)->Result<Locations,String>{
 tauri::async_runtime::spawn_blocking(move||inspect(&path)).await.map_err(|e|e.to_string())?
}
#[tauri::command]
pub async fn open_location(path:String,location:String)->Result<(),String>{
 tauri::async_runtime::spawn_blocking(move||{
  let info=inspect(&path)?;
  let candidate=PathBuf::from(&location);
  let canonical=candidate.canonicalize().map_err(|_|"Folder nie istnieje.")?;
  let mut allowed:Vec<PathBuf>=info.saves.iter().map(|s|PathBuf::from(&s.path)).collect();
  for f in info.frameworks{for file in f.found{if let Some(parent)=Path::new(&file).parent(){allowed.push(parent.to_path_buf());}}}
  if !allowed.iter().any(|p|p.canonicalize().ok().as_ref()==Some(&canonical)){return Err("Folder nie należy do wykrytych lokalizacji.".into())}
  #[cfg(windows)]{
   std::process::Command::new("explorer.exe").arg(&canonical).spawn().map_err(|e|e.to_string())?;Ok(())
  }
  #[cfg(not(windows))]{Err("Otwieranie folderów jest dostępne w Windows.".into())}
 }).await.map_err(|e|e.to_string())?
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn save_names(){assert!(save_dir("Saves"));assert!(!save_dir("scripts"));}
 #[test]fn framework_checks_all_files(){
  let root=std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
  fs::create_dir_all(&root).unwrap();fs::write(root.join("a.dll"),b"x").unwrap();
  assert_eq!(framework(&root,"test",&["a.dll","b.dll"]).status,"partial");
  fs::remove_dir_all(root).unwrap();
 }
 #[test]fn finds_saves_without_reading_contents(){
  let root=std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
  fs::create_dir_all(root.join("123/saves")).unwrap();let mut out=BTreeMap::new();
  scan(&root,"game",0,&mut 100,&mut out,&mut false);assert_eq!(out.len(),1);fs::remove_dir_all(root).unwrap();
 }
}

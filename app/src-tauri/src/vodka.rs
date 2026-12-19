use std::{fs,path::{Path,PathBuf}};
use serde::Serialize;
fn plain_dir(p:&Path)->bool{fs::symlink_metadata(p).map(|m|{let ok=m.is_dir()&&!m.file_type().is_symlink();#[cfg(windows)]{use std::os::windows::fs::MetadataExt;return ok&&m.file_attributes()&0x400==0;}#[cfg(not(windows))]{ok}}).unwrap_or(false)}
fn plain_file(p:&Path)->bool{fs::symlink_metadata(p).map(|m|{let ok=m.is_file()&&!m.file_type().is_symlink();#[cfg(windows)]{use std::os::windows::fs::MetadataExt;return ok&&m.file_attributes()&0x400==0;}#[cfg(not(windows))]{ok}}).unwrap_or(false)}
#[derive(Serialize)]pub struct Layout{root:String,mods:String,plugins:String,scripts:String,warning:Option<String>,launcher:String}
fn resolve(path:&Path)->Result<Layout,String>{
 if !path.is_absolute()||!plain_dir(path){return Err("Wybierz istniejący folder VODKA.".into())}
 let candidates=[path.to_path_buf(),path.join("bin")];
 let vodka=candidates.iter().find(|p|plain_dir(p)&&plain_file(&p.join("vodka.exe"))).cloned();
 let larp=||->Option<PathBuf>{
  if plain_dir(&path.join("bin"))&&plain_file(&path.join("bin/larp.exe")){return Some(path.to_path_buf())}
  if path.file_name().and_then(|s|s.to_str()).is_some_and(|s|s.eq_ignore_ascii_case("bin"))&&plain_file(&path.join("larp.exe")){return path.parent().map(Path::to_path_buf)}
  if plain_file(&path.join("larp.exe")){return Some(path.to_path_buf())}
  None
 };
 let (root,launcher)=if let Some(p)=vodka{(p,"VODKA")}else if let Some(p)=larp(){(p,"LARP")}else{return Err("Nie znaleziono vodka.exe ani larp.exe w folderze programu lub bin.".into())};
 let root=root.canonicalize().map_err(|e|e.to_string())?;
 for sub in ["mods","plugins","scripts"]{let p=root.join(sub);if p.exists()&&!plain_dir(&p){return Err(format!("Niebezpieczna lub nieprawidłowa ścieżka {sub}"))}}
 let warning=std::env::var("LARP_MODS_DIR").ok().filter(|v|!v.is_empty()).map(|_|"Ustawiono dodatkowy LARP_MODS_DIR. Instalacja używa folderu mods wybranego launchera; sprawdź, czy dodatkowy folder nie zawiera drugiej kopii moda.".into());
 Ok(Layout{launcher:launcher.into(),mods:root.join("mods").display().to_string(),plugins:root.join("plugins").display().to_string(),scripts:root.join("scripts").display().to_string(),root:root.display().to_string(),warning})
}
pub(crate) fn resolved_root(path:&str)->Result<PathBuf,String>{Ok(PathBuf::from(resolve(Path::new(path))?.root))}
pub(crate) fn larp_runtime(path:&str)->bool{
 let p=Path::new(path);
 resolve(p).map(|l|l.launcher=="LARP"&&plain_dir(&PathBuf::from(&l.root).join("bin"))&&plain_file(&PathBuf::from(&l.root).join("bin/larp.exe"))).unwrap_or(false)
}

#[tauri::command]pub fn vodka_layout(path:String)->Result<Layout,String>{resolve(&PathBuf::from(path))}
#[cfg(test)]mod tests{use super::*;#[test]fn detects_bin(){let root=std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());fs::create_dir_all(root.join("bin")).unwrap();fs::write(root.join("bin/vodka.exe"),b"test").unwrap();assert_eq!(PathBuf::from(resolve(&root).unwrap().root),root.join("bin").canonicalize().unwrap());fs::remove_dir_all(root).unwrap();}}
#[derive(Serialize)]pub struct ExternalMod{name:String,path:String,files:Vec<String>,kind:String}
fn scan_files(root:&Path,dir:&Path,depth:u8,out:&mut Vec<String>)->Result<(),String>{
 if depth>8{return Err("Limit głębokości folderów modów".into())}
 if !plain_dir(dir){return Ok(())}
 for e in fs::read_dir(dir).map_err(|e|e.to_string())?{
  let p=e.map_err(|e|e.to_string())?.path();
  if plain_dir(&p){scan_files(root,&p,depth+1,out)?}
  else if plain_file(&p){out.push(p.strip_prefix(root).map_err(|e|e.to_string())?.to_string_lossy().replace('\\',"/"));if out.len()>20000{return Err("Limit 20 000 plików".into())}}
 }Ok(())
}
#[tauri::command]pub async fn scan_existing_mods(app:tauri::AppHandle,path:String)->Result<Vec<ExternalMod>,String>{
 let layout=resolve(&PathBuf::from(path))?;
 let records=crate::install_plan::installed_records(app).await?;
 let owned:std::collections::BTreeSet<_>=records.iter().filter(|r|Path::new(&r.root).canonicalize().ok()==Path::new(&layout.root).canonicalize().ok()).flat_map(|r|r.files.iter().map(|f|f.path.replace('\\',"/").to_ascii_lowercase())).collect();
 tauri::async_runtime::spawn_blocking(move||{
  let root=PathBuf::from(layout.root);let mut files=vec![];
  for folder in ["mods","plugins","scripts"]{scan_files(&root,&root.join(folder),0,&mut files)?}
  if plain_dir(&root.join("bin"))&&plain_file(&root.join("bin/larp.exe")){
   for folder in ["mods","plugins","scripts"]{scan_files(&root,&root.join("bin").join(folder),0,&mut files)?}
  }
  let mut groups=std::collections::BTreeMap::<String,ExternalMod>::new();
  for file in files{
   if owned.contains(&file.to_ascii_lowercase()){continue}
   let p:Vec<_>=file.split('/').collect();let name=p.last().copied().unwrap_or("");
   if name.starts_with('.')||name.ends_with(".log")||name.ends_with(".disabled")||p.iter().any(|s|*s=="disabled"||*s==".disabled"){continue}
   let binary=name.to_ascii_lowercase();
   if p.len()==2&&!binary.ends_with(".dll")&&!binary.ends_with(".asi")&&!binary.ends_with(".luau")&&!binary.ends_with(".lua"){continue}
   let offset=if p.first()==Some(&"bin"){1}else{0};
   let key=if p.len()>offset+2{p[..offset+2].join("/")}else{file.clone()};
   let display=if p.len()>offset+2{p[offset+1].to_owned()}else{name.rsplit_once('.').map(|x|x.0).unwrap_or(name).into()};
   let section=if p[0]=="bin"&&p.len()>1{p[1]}else{p[0]};
   let kind=match section{"plugins"=>"Wtyczka VISE","scripts"=>"Skrypt",_=>"Mod natywny"};
   groups.entry(key.clone()).or_insert_with(||ExternalMod{name:display,path:key,files:vec![],kind:kind.into()}).files.push(file);
  }Ok(groups.into_values().collect())
 }).await.map_err(|e|e.to_string())?
}
#[derive(Serialize)]pub struct ExternalFramework{repository:String,version:Option<String>,luau:bool}
#[tauri::command]pub fn existing_frameworks(path:String)->Result<Vec<ExternalFramework>,String>{
 let layout=resolve(&PathBuf::from(path))?;let root=PathBuf::from(layout.root);let mut out=vec![];
 let manifest=if plain_dir(&root.join("bin"))&&plain_file(&root.join("bin/larp.exe")){root.join("bin/vise-bundle.json")}else{root.join("vise-bundle.json")};
 let runtime=if plain_dir(&root.join("bin"))&&plain_file(&root.join("bin/larp.exe")){root.join("bin")}else{root.clone()};
 if plain_file(&runtime.join("vise_core.dll"))&&plain_file(&runtime.join("xinput1_4.dll")){
  let version=if plain_file(&manifest)&&fs::metadata(&manifest).map(|m|m.len()<16384).unwrap_or(false){
   fs::read(&manifest).ok().and_then(|b|serde_json::from_slice::<serde_json::Value>(&b).ok()).filter(|v|v.get("schema").and_then(|x|x.as_str())==Some("vise.bundle_manifest.v1")).and_then(|v|v.get("version").and_then(|x|x.as_str()).map(str::to_owned))
  }else{None};
  let luau=plain_dir(&runtime.join("plugins"))&&plain_file(&runtime.join("plugins/vise-luau.asi"));
  out.push(ExternalFramework{repository:"letilav0/VISE".into(),version,luau});
 }
 for (repository,file) in [("modpapi/scripthook-vi","ScriptHookVI.dll"),("0x000NULL/vicehook","ViceHook.dll")]{
  let p=root.join("mods").join(file);if plain_dir(&root.join("mods"))&&plain_file(&p){
   out.push(ExternalFramework{repository:repository.into(),version:crate::dependencies::binary_info(&p,file).version,luau:false});
  }
 }Ok(out)
}
pub fn ensure_game_stopped()->Result<(),String>{
 #[cfg(windows)]{
  use std::os::windows::process::CommandExt;
  let output=std::process::Command::new("tasklist.exe").args(["/FI","IMAGENAME eq vodka.exe","/FO","CSV","/NH"]).creation_flags(0x08000000).output().map_err(|_|"Nie można sprawdzić, czy gra jest zamknięta.")?;
  if !output.status.success(){return Err("Nie można sprawdzić uruchomionych procesów.".into())}
  let list=String::from_utf8_lossy(&output.stdout).to_ascii_lowercase();
  // Check all processes separately; the filtered query above only checks VODKA.
  if list.contains("\"vodka.exe\""){return Err("Zamknij VODKA przed zmianą plików modów.".into())}
  let all=std::process::Command::new("tasklist.exe").args(["/FO","CSV","/NH"]).creation_flags(0x08000000).output().map_err(|_|"Nie można sprawdzić procesów.")?;
  if !all.status.success(){return Err("Nie można sprawdzić procesów.".into())}
  let list=String::from_utf8_lossy(&all.stdout).to_ascii_lowercase();
  if ["\"larp.exe\"","\"larp launcher.exe\"","\"game_scarlett_master.exe\""].iter().any(|s|list.contains(s)){return Err("Zamknij grę i LARP przed zmianą plików modów.".into())}

 }Ok(())
}

#[tauri::command]
pub async fn detect_vodka() -> Result<Vec<String>, String> {
 tauri::async_runtime::spawn_blocking(|| {
  let mut candidates = Vec::<PathBuf>::new();
  for key in ["VODKA_HOME", "VODKA_PATH", "LARP_MODS_DIR"] {
   if let Some(value) = std::env::var_os(key) {
    let path = PathBuf::from(value);
    candidates.push(path.clone());
    if key == "LARP_MODS_DIR" { if let Some(parent) = path.parent() { candidates.push(parent.to_path_buf()); } }
   }
  }
  #[cfg(windows)]
  {
   for key in ["LOCALAPPDATA", "APPDATA", "ProgramFiles", "ProgramFiles(x86)", "USERPROFILE"] {
    if let Some(value) = std::env::var_os(key) {
     let base = PathBuf::from(value);
     for name in ["VODKA", "Vodka", "Programs/VODKA", "Desktop/VODKA", "Downloads/VODKA", "Games/VODKA"] {
      candidates.push(base.join(name));
     }
    }
   }
   for drive in b'C'..=b'Z' {
    let base = PathBuf::from(format!("{}:\\", drive as char));
    for name in ["VODKA", "Games/VODKA", "Gry/VODKA", "GTA VI/VODKA"] {
     candidates.push(base.join(name));
    }
   }
  }
  let mut found = std::collections::BTreeSet::new();
  for candidate in candidates {
   if let Ok(layout) = resolve(&candidate) { found.insert(layout.root); }
  }
  Ok(found.into_iter().collect())
 }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn launch_vodka(path:String)->Result<(),String>{
 let layout=resolve(Path::new(&path))?;
 ensure_game_stopped()?;
 #[cfg(windows)] {
  let root=PathBuf::from(layout.root);
  let exe=if layout.launcher=="LARP"{
   [root.join("LARP Launcher.exe"),root.join("bin/larp.exe"),root.join("larp.exe")].into_iter().find(|p|plain_file(p)).ok_or("Brak launchera LARP.")?
  }else{root.join("vodka.exe")};
  let cwd=exe.parent().unwrap_or(&root).to_path_buf();
  std::process::Command::new(exe).current_dir(cwd).spawn().map_err(|e|e.to_string())?;
  Ok(())
 }
 #[cfg(not(windows))] {let _=layout;Err("VODKA można uruchomić w Windows.".into())}
}

#[derive(Serialize)]
pub struct DiskUsage {name:String,bytes:u64,complete:bool}
fn measure(dir:&Path,depth:u8,count:&mut usize)->(u64,bool){
 if depth>16 || *count>=100000{return (0,false)}
 if !plain_dir(dir){return (0,!dir.exists())}
 let Ok(entries)=fs::read_dir(dir) else{return (0,false)};
 let mut bytes=0u64;let mut complete=true;
 for entry in entries{
  *count+=1;if *count>=100000{return (bytes,false)}
  let Ok(entry)=entry else{complete=false;continue};let path=entry.path();
  if plain_dir(&path){let (size,ok)=measure(&path,depth+1,count);bytes=bytes.saturating_add(size);complete &= ok;}
  else if plain_file(&path){match fs::metadata(path){Ok(m)=>bytes=bytes.saturating_add(m.len()),Err(_)=>complete=false}}
  else{complete=false;}
 }
 (bytes,complete)
}
#[tauri::command]
pub async fn disk_usage(app:tauri::AppHandle,path:String)->Result<Vec<DiskUsage>,String>{
 use tauri::Manager;
 let layout=resolve(Path::new(&path))?;
 let local=app.path().app_local_data_dir().map_err(|e|e.to_string())?;
 tauri::async_runtime::spawn_blocking(move||{
  let root=PathBuf::from(layout.root);
  let mut out=Vec::new();
  for (name,dir) in [("Mody",root.join("mods")),("Wtyczki",root.join("plugins")),("Skrypty",root.join("scripts")),("Kopie zapasowe",local.join("backups")),("Pobrane paczki",local.join("downloads")),("Pliki robocze",local.join("staging"))]{
   let (bytes,complete)=measure(&dir,0,&mut 0);out.push(DiskUsage{name:name.into(),bytes,complete});
  }Ok(out)
 }).await.map_err(|e|e.to_string())?
}

#[derive(Serialize)]
pub struct DuplicateGroup {hash:String,bytes:u64,paths:Vec<String>}
#[tauri::command]
pub async fn scan_duplicates(path:String)->Result<Vec<DuplicateGroup>,String>{
 let layout=resolve(Path::new(&path))?;
 tauri::async_runtime::spawn_blocking(move||{
  use std::collections::BTreeMap;
  use std::io::Read;
  use sha2::{Sha256,Digest};
  let root=PathBuf::from(layout.root);let mut files=Vec::new();
  for folder in ["mods","plugins","scripts"]{scan_files(&root,&root.join(folder),0,&mut files)?;}
  let mut sizes=BTreeMap::<u64,Vec<String>>::new();
  for file in files{
   let p=root.join(&file);
   if let Ok(meta)=fs::metadata(&p){if meta.len()>0&&meta.len()<=512*1024*1024{sizes.entry(meta.len()).or_default().push(file);}}
  }
  let mut groups=Vec::new();
  for (size,paths) in sizes.into_iter().filter(|(_,p)|p.len()>1){
   let mut hashes=BTreeMap::<String,Vec<String>>::new();
   for path in paths{
    let p=root.join(&path);if !plain_file(&p){continue}
    let mut f=fs::File::open(p).map_err(|e|e.to_string())?;
    let mut hash=Sha256::new();let mut buf=[0u8;65536];let mut read=0u64;
    loop{let n=f.read(&mut buf).map_err(|e|e.to_string())?;if n==0{break}read+=n as u64;if read>size{return Err("Plik zmienił się podczas skanowania.".into())}hash.update(&buf[..n]);}
    if read==size{hashes.entry(format!("{:x}",hash.finalize())).or_default().push(path);}
   }
   for (hash,paths) in hashes.into_iter().filter(|(_,p)|p.len()>1){groups.push(DuplicateGroup{hash,bytes:size,paths});}
  }
  Ok(groups)
 }).await.map_err(|e|e.to_string())?
}

//! Normalize documented VODKA/VISE/SHVI archive layouts, without executing installers.
use std::{fs,path::{Path,PathBuf}};
use tauri::Manager;
use serde::Serialize;
#[derive(Serialize)]pub struct Prepared{pub id:String,pub files:Vec<String>}
fn plain(p:&Path)->bool{
 fs::symlink_metadata(p).map(|m|{let ok=!m.file_type().is_symlink();
 #[cfg(windows)]{use std::os::windows::fs::MetadataExt;return ok&&m.file_attributes()&0x400==0;}
 #[cfg(not(windows))]{ok}}).unwrap_or(false)
}
fn walk(root:&Path,dir:&Path,out:&mut Vec<String>)->Result<(),String>{
 if !plain(dir){return Err("Niebezpieczny katalog paczki".into())}
 for e in fs::read_dir(dir).map_err(|e|e.to_string())?{
  let e=e.map_err(|e|e.to_string())?;let p=e.path();if !plain(&p){return Err("Dowiązanie w paczce".into())}
  if p.is_dir(){walk(root,&p,out)?}else if p.is_file(){out.push(p.strip_prefix(root).map_err(|e|e.to_string())?.to_string_lossy().replace('\\',"/"));if out.len()>10000{return Err("Za dużo plików".into())}}else{return Err("Nieprawidłowy typ pliku".into())}
 }Ok(())
}
fn documented(name:&str)->bool{
 let n=name.to_ascii_lowercase();let leaf=n.rsplit('/').next().unwrap_or(&n);
 leaf.starts_with("readme")||leaf.starts_with("license")||leaf.starts_with("changelog")||leaf=="sha256sums.txt"||leaf.ends_with(".md")||leaf.ends_with(".cmd")||leaf.ends_with(".bat")||leaf.ends_with(".ps1")||leaf.ends_with(".sh")
}
fn prefix(files:&[String])->String{
 let mut common=String::new();
 for _ in 0..4{
  let rest:Vec<_>=files.iter().filter_map(|s|s.strip_prefix(&common)).collect();
  let Some(first)=rest.first().and_then(|s|s.split_once('/')).map(|x|x.0)else{break};
  if ["mods","plugins","scripts","profiles","shvi"].contains(&first.to_ascii_lowercase().as_str())||!rest.iter().all(|s|s.starts_with(&(first.to_owned()+"/"))){break}
  common.push_str(first);common.push('/');
 }common
}
fn map_name(name:&str,layout:&str)->Result<String,String>{
 let first=name.split('/').next().unwrap_or("");
 if name.split('/').any(|p|p.is_empty()||p=="."||p==".."||p.contains(':')||p.contains('\\')){return Err("Nieprawidłowa ścieżka".into())}
 if matches!(layout,"native"|"vicehook-plugin"|"framework-shvi")&&matches!(first,"plugins"|"scripts"){return Err(format!("Układ {layout} nie pasuje do folderu {first}. Wybierz właściwy loader."))}
 let mapped=match layout{
  "archive"=>{if !["mods","plugins","scripts"].contains(&first){return Err(format!("Nieznany układ paczki: {name}. Wybierz loader."))}name.into()},
  "native"|"vicehook-plugin"|"framework-shvi"=>if first=="mods"{name.into()}else{format!("mods/{name}")},
  "framework-vicehook"=>{let payload=name.strip_prefix("bin/").unwrap_or(name);if !["ViceHook.dll","ViceMenu.asi","ViceLua.asi"].contains(&payload){return Err(format!("Nieznany składnik ViceHook: {name}"))}format!("mods/{payload}")},
  "vise-plugin"=>if ["plugins","scripts","mods"].contains(&first){name.into()}else{format!("plugins/{name}")},
  "vise-script"=>if ["scripts","plugins","mods"].contains(&first){name.into()}else{format!("scripts/{name}")},
  "shvi-plugin"=>if name.starts_with("mods/shvi/"){name.into()}else if first=="shvi"{format!("mods/{name}")}else if first=="plugins"{format!("mods/shvi/{name}")}else{format!("mods/shvi/plugins/{name}")},
  "framework-vise"=>{if !["plugins","scripts","mods","profiles"].contains(&first)&&!["xinput1_4.dll","vise_core.dll","vicehook.dll","vise.ini","vise-bundle.json"].contains(&name.to_ascii_lowercase().as_str()){return Err(format!("Nieznany składnik VISE: {name}"))}name.into()},
  _=>return Err("Nieznany typ instalacji".into())
 };Ok(mapped)
}
fn trusted(meta:&serde_json::Value,layout:&str)->bool{
 let Some(url)=meta.get("url").and_then(|x|x.as_str()).and_then(|x|reqwest::Url::parse(x).ok())else{return false};
 if url.scheme()!="https"||url.host_str()!=Some("github.com")||!url.username().is_empty()||url.password().is_some()||url.port().is_some(){return false}
 let parts:Vec<_>=url.path().split('/').filter(|s|!s.is_empty()).collect();if parts.len()!=6||parts[2]!="releases"||parts[3]!="download"{return false}
 let repo=format!("{}/{}",parts[0],parts[1]).to_ascii_lowercase();let asset=parts[5].to_ascii_lowercase();
 match layout{
  "framework-vise"=>repo=="letilav0/vise"&&asset.starts_with("vise-runner-bundle-")&&asset.ends_with("-windows-x64.zip"),
  "framework-shvi"=>repo=="modpapi/scripthook-vi"&&asset.ends_with("mods-folder.zip"),
  "framework-vicehook"=>repo=="0x000null/vicehook"&&asset.starts_with("vicehook-")&&!asset.contains("loader")&&(asset.ends_with("-windows-x64.zip")||asset.ends_with("-x64.zip")),
  _=>false
 }
}
pub fn framework_stage(base:&Path)->bool{
 let Ok(bytes)=fs::read(base.with_extension("json"))else{return false};
 let Ok(meta)=serde_json::from_slice::<serde_json::Value>(&bytes)else{return false};
 meta.get("leonida_layout").and_then(|v|v.as_str()).is_some_and(|layout|trusted(&meta,layout))
}
#[tauri::command]
pub async fn prepare_package(app:tauri::AppHandle,stage_id:String,layout:String,game_path:Option<String>)->Result<Prepared,String>{
 let id=uuid::Uuid::parse_str(&stage_id).map_err(|e|e.to_string())?;
 let stages=app.path().app_local_data_dir().map_err(|e|e.to_string())?.join("staging");
 tauri::async_runtime::spawn_blocking(move||prepare(&stages,&id.to_string(),&layout,game_path.as_deref().is_some_and(crate::vodka::larp_runtime))).await.map_err(|e|e.to_string())?
}
fn prepare(stages:&Path,id:&str,layout:&str,larp:bool)->Result<Prepared,String>{
 let base=stages.join(id);if !plain(stages)||!plain(&base){return Err("Brak paczki".into())}
 let mut meta:serde_json::Value=serde_json::from_slice(&fs::read(base.with_extension("json")).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 if layout.starts_with("framework-")&&!trusted(&meta,layout){return Err("Niepotwierdzone źródło zależności".into())}
 let mut files=vec![];walk(&base,&base,&mut files)?;
 // Strip a release wrapper, not folders belonging to the mod itself.
 let pre=prefix(&files);let new_id=uuid::Uuid::new_v4().to_string();let target=stages.join(&new_id);fs::create_dir(&target).map_err(|e|e.to_string())?;
 let result=(||{
  let mut mapped=vec![];let mut seen=std::collections::BTreeSet::new();
  for file in files{
   let name=file.strip_prefix(&pre).ok_or("Nieprawidłowy prefiks")?;
   if documented(name){continue}
   if layout=="framework-vicehook"&&!matches!(name.strip_prefix("bin/").unwrap_or(name),"ViceHook.dll"|"ViceMenu.asi"|"ViceLua.asi"){continue}
   if layout=="framework-vise"&&(name.starts_with("docs/")||name.starts_with("sdk/")||name.starts_with("tools/")||name.starts_with("licenses/")||name.starts_with("scripts/examples/")||name.starts_with("plugins/.disabled/")){continue}
   let mapped_name=map_name(name,layout)?;
   // VISE is installed beside the runner executable in LARP/bin.
   let dest=if larp&&matches!(layout,"framework-vise"|"vise-plugin"|"vise-script"){format!("bin/{mapped_name}")}else{mapped_name};
   if !seen.insert(dest.to_lowercase()){return Err("Powtórzona ścieżka docelowa".into())}
   let path=target.join(&dest);if let Some(parent)=path.parent(){fs::create_dir_all(parent).map_err(|e|e.to_string())?}
   fs::copy(base.join(&file),path).map_err(|e|e.to_string())?;mapped.push(dest);
  }
  if mapped.is_empty(){return Err("Brak plików moda w paczce".into())}
  meta["leonida_layout"]=serde_json::Value::String(layout.into());
  fs::write(target.with_extension("json"),serde_json::to_vec(&meta).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
  Ok(Prepared{id:new_id.clone(),files:mapped})
 })();if result.is_err(){let _=fs::remove_dir_all(&target);let _=fs::remove_file(target.with_extension("json"));}result
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn layout_rules(){
  assert_eq!(map_name("test.dll","native").unwrap(),"mods/test.dll");
  assert_eq!(map_name("ViceHook.dll","framework-vise").unwrap(),"ViceHook.dll");
  assert_eq!(map_name("bin/ViceHook.dll","framework-vicehook").unwrap(),"mods/ViceHook.dll");
  assert_eq!(map_name("test.asi","vise-plugin").unwrap(),"plugins/test.asi");
  assert_eq!(map_name("test.luau","vise-script").unwrap(),"scripts/test.luau");
  assert_eq!(map_name("test.asi","shvi-plugin").unwrap(),"mods/shvi/plugins/test.asi");
  assert_eq!(map_name("mods/a.dll","native").unwrap(),"mods/a.dll");
  assert!(map_name("plugins/a.asi","native").is_err());assert!(map_name("scripts/a.luau","vicehook-plugin").is_err());
  assert!(map_name("../a","native").is_err());assert!(map_name("a.dll","archive").is_err());
 }
 #[test]fn wrapper(){assert_eq!(prefix(&["Release/plugins/a.asi".into(),"Release/scripts/a.luau".into()]),"Release/");assert_eq!(prefix(&["mods/a.dll".into()]),"");}
 #[test]fn runtime_source(){assert!(trusted(&serde_json::json!({"url":"https://github.com/letilav0/VISE/releases/download/v1/VISE-Runner-Bundle-1-windows-x64.zip"}),"framework-vise"));assert!(!trusted(&serde_json::json!({"url":"https://github.com/attacker/VISE/releases/download/v1/VISE-Runner-Bundle-1-windows-x64.zip"}),"framework-vise"));}
}

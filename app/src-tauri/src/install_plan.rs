use std::{fs,path::{Path,PathBuf}};
use serde::Serialize;
use tauri::Manager;
#[derive(Serialize)]pub struct Entry{path:String,status:String}
fn plain_dir(p:&Path)->bool{fs::symlink_metadata(p).map(|m|{let ok=m.file_type().is_dir()&&!m.file_type().is_symlink();#[cfg(windows)]{use std::os::windows::fs::MetadataExt;return ok&&m.file_attributes()&0x400==0;}#[cfg(not(windows))]{ok}}).unwrap_or(false)}
fn inspect(root:&Path,rel:&Path)->String{
 let parts:Vec<_>=rel.components().collect();
 if parts.len()<2||!matches!(parts[0].as_os_str().to_str(),Some("mods"|"scripts"|"plugins")){return "manual_mapping".into()}
 let mut p=root.to_path_buf();
 for (i,c) in parts.iter().enumerate(){if !matches!(c,std::path::Component::Normal(_)){return "unsafe_path".into()}p.push(c.as_os_str());match fs::symlink_metadata(&p){Ok(_m)=>{if i==parts.len()-1{return "conflict".into()}if !plain_dir(&p){return "unsafe_parent".into()}},Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{},Err(_)=>return "unreadable".into()}}
 "new_file".into()
}
fn walk(base:&Path,dir:&Path,root:&Path,out:&mut Vec<Entry>)->Result<(),String>{
 for e in fs::read_dir(dir).map_err(|e|e.to_string())?{let e=e.map_err(|e|e.to_string())?;let p=e.path();let t=e.file_type().map_err(|e|e.to_string())?;if plain_dir(&p){walk(base,&p,root,out)?;}else if t.is_file(){let rel=p.strip_prefix(base).map_err(|e|e.to_string())?;let name=rel.to_string_lossy().replace('\\',"/");let lower=name.to_ascii_lowercase();let status=if lower.contains("vicehook")||lower.contains("vise")||lower.contains("nmvi")||lower.contains("scripthook"){"runtime_review".into()}else{inspect(root,rel)};out.push(Entry{path:name,status});if out.len()>10000{return Err("Za dużo plików".into())}}else{return Err("Nieobsługiwany typ pliku".into())}}
 Ok(())
}
#[tauri::command]pub async fn preview_install(app:tauri::AppHandle,stage_id:String,game_path:String)->Result<Vec<Entry>,String>{
 let id=uuid::Uuid::parse_str(&stage_id).map_err(|e|e.to_string())?;
 let base=app.path().app_local_data_dir().map_err(|e|e.to_string())?.join("staging").join(id.to_string());
 let root=PathBuf::from(game_path);if !root.is_absolute()||!plain_dir(&root)||!plain_dir(&base){return Err("Nieprawidłowy katalog gry lub archiwum".into())}
 tauri::async_runtime::spawn_blocking(move||{let mut out=vec![];walk(&base,&base,&root,&mut out)?;out.sort_by(|a,b|a.path.cmp(&b.path));Ok(out)}).await.map_err(|e|e.to_string())?
}

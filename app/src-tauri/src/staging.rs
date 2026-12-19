use std::{fs,io::{Read,Write},path::PathBuf};
use tauri::Manager;
use sha2::{Digest,Sha256};
fn plain(p:&std::path::Path)->bool{fs::symlink_metadata(p).map(|m|{let ok=!m.file_type().is_symlink();#[cfg(windows)]{use std::os::windows::fs::MetadataExt;return ok&&m.file_attributes()&0x400==0;}#[cfg(not(windows))]{ok}}).unwrap_or(false)}
const MAX:u64=4*1024*1024*1024;
pub(crate) fn safe_name(s:&str)->bool{
 !s.is_empty() && s.trim_end_matches('/').split('/').all(|x|{
 let stem=x.split('.').next().unwrap_or("").to_ascii_uppercase();
 !x.is_empty()&&x!="."&&x!=".."&&!x.ends_with('.')&&!x.ends_with(' ')&&!x.chars().any(|c|c.is_control()||"\\:<>|\"?*".contains(c))&&!matches!(stem.as_str(),"CON"|"PRN"|"AUX"|"NUL"|"COM1"|"COM2"|"COM3"|"COM4"|"COM5"|"COM6"|"COM7"|"COM8"|"COM9"|"LPT1"|"LPT2"|"LPT3"|"LPT4"|"LPT5"|"LPT6"|"LPT7"|"LPT8"|"LPT9")
 })&&!s.starts_with('/')
}
#[tauri::command]
pub async fn list_downloads(app:tauri::AppHandle)->Result<Vec<String>,String>{
 let dir=app.path().app_local_data_dir().map_err(|e|e.to_string())?.join("downloads");
 if !dir.exists(){return Ok(vec![])}
 let mut out=vec![];for e in fs::read_dir(dir).map_err(|e|e.to_string())?{let e=e.map_err(|e|e.to_string())?;if e.file_type().map_err(|e|e.to_string())?.is_file(){let n=e.file_name().to_string_lossy().into_owned();if n.strip_suffix(".download").is_some_and(|id|uuid::Uuid::parse_str(id).is_ok()){out.push(n)}}}out.sort();Ok(out)
}
#[tauri::command]
pub async fn stage_zip(app:tauri::AppHandle,name:String)->Result<StageResult,String>{
 let id=name.strip_suffix(".download").ok_or("Nieprawidłowy plik")?;let id=uuid::Uuid::parse_str(id).map_err(|e|e.to_string())?;
 let base=app.path().app_local_data_dir().map_err(|e|e.to_string())?;
 tauri::async_runtime::spawn_blocking(move||extract(base,id)).await.map_err(|e|e.to_string())?
}
#[derive(serde::Serialize)] pub struct StageResult { pub id:String, pub files:Vec<String> }
pub(crate) fn extract(base:PathBuf,id:uuid::Uuid)->Result<StageResult,String>{
 let input=base.join("downloads").join(format!("{id}.download"));if !fs::symlink_metadata(&input).map_err(|e|e.to_string())?.file_type().is_file(){return Err("Nieprawidłowy plik".into())}
 if !plain(&input)||!plain(&base.join("downloads")){return Err("Niebezpieczna ścieżka pobrania".into())}let mut file=fs::File::open(&input).map_err(|e|e.to_string())?;let meta=base.join("downloads").join(format!("{id}.json"));if meta.exists(){if !plain(&meta)||fs::metadata(&meta).map_err(|e|e.to_string())?.len()>16384{return Err("Nieprawidłowe metadane".into())}let v:serde_json::Value=serde_json::from_slice(&fs::read(&meta).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;let expected=v.get("sha256").and_then(|v|v.as_str()).ok_or("Brak sumy kontrolnej")?;let mut h=Sha256::new();let mut buf=[0u8;65536];let mut total=0u64;loop{let n=file.read(&mut buf).map_err(|e|e.to_string())?;if n==0{break}total+=n as u64;if total>2*1024*1024*1024{return Err("Limit archiwum".into())}h.update(&buf[..n]);}if format!("{:x}",h.finalize())!=expected{return Err("Archiwum zmienione od pobrania".into())}use std::io::Seek;file.rewind().map_err(|e|e.to_string())?;}let mut zip=zip::ZipArchive::new(file).map_err(|e|format!("Obsługiwane są tylko ZIP: {e}"))?;
 if zip.len()>10000{return Err("Za dużo wpisów".into())}
 let root=base.join("staging");fs::create_dir_all(&root).map_err(|e|e.to_string())?;if !plain(&root){return Err("Niebezpieczny katalog staging".into())}let stage_id=uuid::Uuid::new_v4().to_string();let dest=root.join(&stage_id);fs::create_dir(&dest).map_err(|e|e.to_string())?;
 let result=(||{let mut total=0u64;let mut names=vec![];let mut seen=std::collections::HashSet::new();
 for i in 0..zip.len(){let mut entry=zip.by_index(i).map_err(|e|e.to_string())?;let name=entry.name().to_owned();if !safe_name(&name)||entry.enclosed_name().is_none()||entry.unix_mode().is_some_and(|m|m&0o170000==0o120000){return Err("Niebezpieczna ścieżka lub dowiązanie".into())}
 if !seen.insert(name.trim_end_matches('/').to_lowercase()){return Err("Powtórzona ścieżka".into())}
 let target=dest.join(&name);if entry.is_dir(){fs::create_dir_all(target).map_err(|e|e.to_string())?;continue}
 if entry.size()>MAX-total{return Err("Limit rozpakowania 4 GiB".into())}
 if let Some(p)=target.parent(){fs::create_dir_all(p).map_err(|e|e.to_string())?}
 let mut output=fs::OpenOptions::new().create_new(true).write(true).open(target).map_err(|e|e.to_string())?;let mut buf=[0u8;65536];loop{let n=entry.read(&mut buf).map_err(|e|e.to_string())?;if n==0{break}total+=n as u64;if total>MAX{return Err("Limit rozpakowania".into())}output.write_all(&buf[..n]).map_err(|e|e.to_string())?;}names.push(name);
 }let meta=base.join("downloads").join(format!("{id}.json"));if meta.is_file(){let data=fs::read(meta).map_err(|e|e.to_string())?;fs::write(root.join(format!("{stage_id}.json")),data).map_err(|e|e.to_string())?;}Ok(StageResult{id:stage_id,files:names})})();if result.is_err(){let _=fs::remove_dir_all(dest);}result
}
#[cfg(test)]mod tests{use super::*;#[test]fn paths(){assert!(safe_name("mods/a.dll"));for x in ["../a","C:/a","/a","mods/CON.txt","mods/a:stream","mods/a.","mods//a"]{assert!(!safe_name(x),"{x}");}}}


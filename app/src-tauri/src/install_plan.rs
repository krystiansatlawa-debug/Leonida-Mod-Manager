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

use std::io::{Read,Write};
use sha2::{Sha256,Digest};
use serde::Deserialize;
static INSTALL_LOCK:std::sync::Mutex<()>=std::sync::Mutex::new(());
#[derive(Serialize,Deserialize)]pub struct Installed{ id:String,root:String,files:Vec<InstalledFile>,#[serde(default)] source:Option<ReleaseSource> }
#[derive(Serialize,Deserialize)]struct ReleaseSource{repository:String,tag:String,asset:String,archive_sha256:String}
fn release_source(path:&Path)->Option<ReleaseSource>{let data:serde_json::Value=serde_json::from_slice(&fs::read(path).ok()?).ok()?;let u=reqwest::Url::parse(data.get("url")?.as_str()?).ok()?;if u.scheme()!="https"||u.host_str()!=Some("github.com")||!u.username().is_empty()||u.password().is_some()||u.port().is_some(){return None}let p:Vec<_>=u.path_segments()?.collect();if p.len()!=6||p[2]!="releases"||p[3]!="download"||p.iter().any(|s|s.is_empty()){return None}let hash=data.get("sha256")?.as_str()?;if hash.len()!=64||!hash.bytes().all(|b|b.is_ascii_hexdigit()){return None}Some(ReleaseSource{repository:format!("{}/{}",p[0],p[1]).to_ascii_lowercase(),tag:p[4].into(),asset:p[5].into(),archive_sha256:hash.into()})}
#[derive(Serialize,Deserialize)]struct InstalledFile{path:String,sha256:String}
fn digest(p:&Path)->Result<String,String>{let mut f=fs::File::open(p).map_err(|e|e.to_string())?;let mut h=Sha256::new();let mut b=[0u8;65536];loop{let n=f.read(&mut b).map_err(|e|e.to_string())?;if n==0{break}h.update(&b[..n]);}Ok(format!("{:x}",h.finalize()))}
fn registry(app:&tauri::AppHandle)->Result<PathBuf,String>{let p=app.path().app_local_data_dir().map_err(|e|e.to_string())?.join("installed");fs::create_dir_all(&p).map_err(|e|e.to_string())?;Ok(p)}
fn ensure_parents(root:&Path,rel:&Path)->Result<(),String>{let mut p=root.to_path_buf();for c in rel.parent().ok_or("Brak katalogu")?.components(){if !matches!(c,std::path::Component::Normal(_)){return Err("Nieprawidłowa ścieżka".into())}p.push(c);match fs::create_dir(&p){Ok(())=>{},Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists&&plain_dir(&p)=>{},Err(e)=>return Err(e.to_string())}}Ok(())}
#[tauri::command]pub async fn install_new_files(app:tauri::AppHandle,stage_id:String,game_path:String)->Result<String,String>{
 let id=uuid::Uuid::parse_str(&stage_id).map_err(|e|e.to_string())?;
 let base=app.path().app_local_data_dir().map_err(|e|e.to_string())?.join("staging").join(id.to_string());let reg=registry(&app)?;
 tauri::async_runtime::spawn_blocking(move||{
 let _lock=INSTALL_LOCK.lock().map_err(|_|"Lock error")?;
 let root=PathBuf::from(game_path);if !root.is_absolute()||!plain_dir(&root)||!plain_dir(&base){return Err("Nieprawidłowy katalog".into())}
 let root=root.canonicalize().map_err(|e|e.to_string())?;let mut entries=vec![];walk(&base,&base,&root,&mut entries)?;
 if entries.is_empty()||entries.iter().any(|e|e.status!="new_file"){return Err("Instalacja zablokowana: konflikt, loader lub nieznana struktura.".into())}
 let install_id=uuid::Uuid::new_v4().to_string();let journal=reg.join(format!("{install_id}.json"));let mut record=Installed{id:install_id,root:root.to_string_lossy().into_owned(),files:vec![],source:release_source(&base.with_extension("json"))};
 let mut created:Vec<PathBuf>=vec![];
 let result=(||->Result<(),String>{for e in entries{let rel=Path::new(&e.path);if inspect(&root,rel)!="new_file"{return Err("Nowy konflikt".into())}ensure_parents(&root,rel)?;let src=base.join(rel);let hash=digest(&src)?;let dst=root.join(rel);let mut input=fs::File::open(src).map_err(|e|e.to_string())?;let mut output=fs::OpenOptions::new().write(true).create_new(true).open(&dst).map_err(|e|e.to_string())?;created.push(dst.clone());std::io::copy(&mut input,&mut output).map_err(|e|e.to_string())?;output.sync_all().map_err(|e|e.to_string())?;drop(output);if digest(&dst)?!=hash{return Err("Niezgodna suma pliku".into())}record.files.push(InstalledFile{path:e.path,sha256:hash});}
 let data=serde_json::to_vec_pretty(&record).map_err(|e|e.to_string())?;let mut j=fs::OpenOptions::new().write(true).create_new(true).open(&journal).map_err(|e|e.to_string())?;j.write_all(&data).map_err(|e|e.to_string())?;j.sync_all().map_err(|e|e.to_string())?;Ok(())})();
 if let Err(e)=result{let mut failures=vec![];for p in created.iter().rev(){if fs::remove_file(p).is_err(){failures.push(p.display().to_string())}}let _=fs::remove_file(journal);return Err(format!("{e}; nieusunięte pliki: {}",failures.join(", ")))}
 Ok(format!("Zainstalowano {} nowych plików. ID: {}",record.files.len(),record.id))
 }).await.map_err(|e|e.to_string())?
}
#[tauri::command]pub async fn installed_records(app:tauri::AppHandle)->Result<Vec<Installed>,String>{let mut out=vec![];for e in fs::read_dir(registry(&app)?).map_err(|e|e.to_string())?{let e=e.map_err(|e|e.to_string())?;if e.path().extension().and_then(|x|x.to_str())==Some("json")&&e.file_type().map_err(|e|e.to_string())?.is_file(){let r=serde_json::from_slice(&fs::read(e.path()).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;out.push(r)}}Ok(out)}

fn regular(p:&Path)->bool{fs::symlink_metadata(p).map(|m|{let ok=m.file_type().is_file()&&!m.file_type().is_symlink();#[cfg(windows)]{use std::os::windows::fs::MetadataExt;return ok&&m.file_attributes()&0x400==0;}#[cfg(not(windows))]{ok}}).unwrap_or(false)}
fn owned_path(root:&Path,rel:&Path)->Result<PathBuf,String>{if !plain_dir(root){return Err("Nieprawidłowy katalog".into())}let parts:Vec<_>=rel.components().collect();if parts.len()<2||!matches!(parts[0].as_os_str().to_str(),Some("mods"|"scripts"|"plugins")){return Err("Niedozwolona ścieżka".into())}let mut p=root.to_path_buf();for (i,c) in parts.iter().enumerate(){if !matches!(c,std::path::Component::Normal(_)){return Err("Niedozwolona ścieżka".into())}p.push(c.as_os_str());if i+1<parts.len()&&!plain_dir(&p){return Err("Niebezpieczny katalog".into())}}if !regular(&p){return Err("Brak zwykłego pliku".into())}Ok(p)}
#[tauri::command]pub async fn backup_mod(app:tauri::AppHandle,install_id:String)->Result<String,String>{
 let id=uuid::Uuid::parse_str(&install_id).map_err(|e|e.to_string())?.to_string();let reg=registry(&app)?;let backups=app.path().app_local_data_dir().map_err(|e|e.to_string())?.join("backups");
 tauri::async_runtime::spawn_blocking(move||{let _lock=INSTALL_LOCK.lock().map_err(|_|"Lock error")?;let manifest=reg.join(format!("{id}.json"));if !regular(&manifest){return Err("Brak rejestru".into())}let record:Installed=serde_json::from_slice(&fs::read(&manifest).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;if record.id!=id||record.files.is_empty()||record.files.len()>10000{return Err("Nieprawidłowy rejestr".into())}let root=PathBuf::from(&record.root);if !root.is_absolute(){return Err("Nieprawidłowy katalog gry".into())}
 fs::create_dir_all(&backups).map_err(|e|e.to_string())?;if !plain_dir(&backups){return Err("Nieprawidłowy katalog kopii".into())}let bid=uuid::Uuid::new_v4().to_string();let dest=backups.join(&bid);fs::create_dir(&dest).map_err(|e|e.to_string())?;
 let result=(||->Result<(),String>{let mut hashes=vec![];for entry in &record.files{let rel=Path::new(&entry.path);let src=owned_path(&root,rel)?;let hash=digest(&src)?;ensure_parents(&dest,rel)?;let dst=dest.join(rel);let mut input=fs::File::open(src).map_err(|e|e.to_string())?;let mut output=fs::OpenOptions::new().write(true).create_new(true).open(&dst).map_err(|e|e.to_string())?;std::io::copy(&mut input,&mut output).map_err(|e|e.to_string())?;output.sync_all().map_err(|e|e.to_string())?;if digest(&dst)?!=hash{return Err("Plik zmienił się podczas kopiowania".into())}hashes.push(serde_json::json!({"path":entry.path,"sha256":hash,"modified":hash!=entry.sha256}));}let data=serde_json::json!({"id":bid,"installation":record,"files":hashes});let mut j=fs::OpenOptions::new().write(true).create_new(true).open(dest.join("backup.json")).map_err(|e|e.to_string())?;j.write_all(&serde_json::to_vec_pretty(&data).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;j.sync_all().map_err(|e|e.to_string())?;Ok(())})();if let Err(e)=result{let _=fs::remove_dir_all(&dest);return Err(e)}Ok(format!("Kopia zapasowa: {bid}"))}).await.map_err(|e|e.to_string())?
}

#[tauri::command]pub async fn list_backups(app:tauri::AppHandle)->Result<Vec<String>,String>{let dir=app.path().app_local_data_dir().map_err(|e|e.to_string())?.join("backups");if !dir.exists(){return Ok(vec![])}if !plain_dir(&dir){return Err("Nieprawidłowy katalog kopii".into())}let mut out=vec![];for e in fs::read_dir(dir).map_err(|e|e.to_string())?{let e=e.map_err(|e|e.to_string())?;let n=e.file_name().to_string_lossy().into_owned();if uuid::Uuid::parse_str(&n).is_ok()&&plain_dir(&e.path())&&regular(&e.path().join("backup.json")){out.push(n)}}out.sort();Ok(out)}
#[derive(Deserialize)]struct BackupManifest{ id:String,installation:Installed,files:Vec<BackupFile> }
#[derive(Deserialize)]struct BackupFile{path:String,sha256:String}
#[tauri::command]pub async fn verify_backup(app:tauri::AppHandle,backup_id:String)->Result<String,String>{let id=uuid::Uuid::parse_str(&backup_id).map_err(|e|e.to_string())?.to_string();let dir=app.path().app_local_data_dir().map_err(|e|e.to_string())?.join("backups").join(&id);tauri::async_runtime::spawn_blocking(move||{let _lock=INSTALL_LOCK.lock().map_err(|_|"Lock error")?;if !plain_dir(&dir)||!regular(&dir.join("backup.json")){return Err("Brak kopii".into())}let b:BackupManifest=serde_json::from_slice(&fs::read(dir.join("backup.json")).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;if b.id!=id||b.files.is_empty()||b.files.len()>10000||b.files.len()!=b.installation.files.len(){return Err("Nieprawidłowy manifest".into())}let mut seen=std::collections::BTreeSet::new();for entry in &b.files{if !seen.insert(entry.path.to_ascii_lowercase())||!b.installation.files.iter().any(|f|f.path==entry.path){return Err("Niezgodny manifest".into())}if digest(&owned_path(&dir,Path::new(&entry.path))?)?!=entry.sha256{return Err(format!("Uszkodzona kopia: {}",entry.path))}}Ok(format!("Zweryfikowano {} plików. Nie zmieniono gry.",b.files.len()))}).await.map_err(|e|e.to_string())?}

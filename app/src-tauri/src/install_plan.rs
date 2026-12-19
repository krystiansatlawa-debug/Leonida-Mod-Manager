use std::{fs,path::{Path,PathBuf}};
use serde::Serialize;
use tauri::Manager;
#[derive(Serialize)]pub struct Entry{path:String,status:String}
fn plain_dir(p:&Path)->bool{fs::symlink_metadata(p).map(|m|{let ok=m.file_type().is_dir()&&!m.file_type().is_symlink();#[cfg(windows)]{use std::os::windows::fs::MetadataExt;return ok&&m.file_attributes()&0x400==0;}#[cfg(not(windows))]{ok}}).unwrap_or(false)}
fn allowed_rel(rel:&Path)->bool{
 let parts:Vec<_>=rel.components().collect();
 if parts.iter().any(|c|!matches!(c,std::path::Component::Normal(_))){return false}
 if parts.len()>=2&&matches!(parts[0].as_os_str().to_str(),Some("mods"|"scripts"|"plugins"|"profiles")){return true}
 if parts.len()>=3&&parts[0].as_os_str()=="bin"&&matches!(parts[1].as_os_str().to_str(),Some("mods"|"scripts"|"plugins"|"profiles")){return true}
 if parts.len()==2&&parts[0].as_os_str()=="bin"&&matches!(parts[1].as_os_str().to_str(),Some("xinput1_4.dll"|"vise_core.dll"|"ViceHook.dll"|"vise.ini"|"vise-bundle.json")){return true}
 parts.len()==1&&matches!(parts[0].as_os_str().to_str(),Some("xinput1_4.dll"|"vise_core.dll"|"ViceHook.dll"|"vise.ini"|"vise-bundle.json"))
}
fn inspect(root:&Path,rel:&Path)->String{
 let parts:Vec<_>=rel.components().collect();
 if !allowed_rel(rel){return "manual_mapping".into()}
 let mut p=root.to_path_buf();
 for (i,c) in parts.iter().enumerate(){if !matches!(c,std::path::Component::Normal(_)){return "unsafe_path".into()}p.push(c.as_os_str());match fs::symlink_metadata(&p){Ok(_m)=>{if i==parts.len()-1{return "conflict".into()}if !plain_dir(&p){return "unsafe_parent".into()}},Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{},Err(_)=>return "unreadable".into()}}
 "new_file".into()
}
fn walk(base:&Path,dir:&Path,root:&Path,out:&mut Vec<Entry>)->Result<(),String>{
 for e in fs::read_dir(dir).map_err(|e|e.to_string())?{let e=e.map_err(|e|e.to_string())?;let p=e.path();let t=e.file_type().map_err(|e|e.to_string())?;if plain_dir(&p){walk(base,&p,root,out)?;}else if t.is_file(){let rel=p.strip_prefix(base).map_err(|e|e.to_string())?;let name=rel.to_string_lossy().replace('\\',"/");let lower=name.to_ascii_lowercase();let leaf=lower.rsplit('/').next().unwrap_or(&lower);let runtime=matches!(leaf,"vicehook.dll"|"vise_core.dll"|"xinput1_4.dll"|"vise-bundle.json"|"vise.ini"|"vise-luau.asi"|"vise-menu.asi"|"vise-vfs.asi"|"vise-mnk.asi"|"scripthookvi.dll"|"nmvi.dll")||lower.starts_with("profiles/");let status=if runtime&&!crate::packages::framework_stage(base){"runtime_review".into()}else{inspect(root,rel)};out.push(Entry{path:name,status});if out.len()>10000{return Err("Za dużo plików".into())}}else{return Err("Nieobsługiwany typ pliku".into())}}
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
#[derive(Serialize,Deserialize)]pub struct Installed{ pub(crate) id:String,pub(crate) root:String,pub(crate) files:Vec<InstalledFile>,#[serde(default)] source:Option<ReleaseSource>,#[serde(default)] label:Option<String> }
#[derive(Serialize,Deserialize)]struct ReleaseSource{repository:String,tag:String,asset:String,archive_sha256:String,#[serde(default)]layout:Option<String>}
fn release_source(path:&Path)->Option<ReleaseSource>{let data:serde_json::Value=serde_json::from_slice(&fs::read(path).ok()?).ok()?;let u=reqwest::Url::parse(data.get("url")?.as_str()?).ok()?;if u.scheme()!="https"||u.host_str()!=Some("github.com")||!u.username().is_empty()||u.password().is_some()||u.port().is_some(){return None}let p:Vec<_>=u.path_segments()?.collect();if p.len()!=6||p[2]!="releases"||p[3]!="download"||p.iter().any(|s|s.is_empty()){return None}let hash=data.get("sha256")?.as_str()?;if hash.len()!=64||!hash.bytes().all(|b|b.is_ascii_hexdigit()){return None}Some(ReleaseSource{repository:format!("{}/{}",p[0],p[1]).to_ascii_lowercase(),tag:p[4].into(),asset:p[5].into(),archive_sha256:hash.into(),layout:data.get("leonida_layout").and_then(|v|v.as_str()).map(str::to_owned)})}
#[derive(Serialize,Deserialize)]pub(crate) struct InstalledFile{pub(crate) path:String,sha256:String,#[serde(default)]preserve:bool}
fn digest(p:&Path)->Result<String,String>{let mut f=fs::File::open(p).map_err(|e|e.to_string())?;let mut h=Sha256::new();let mut b=[0u8;65536];loop{let n=f.read(&mut b).map_err(|e|e.to_string())?;if n==0{break}h.update(&b[..n]);}Ok(format!("{:x}",h.finalize()))}
fn registry(app:&tauri::AppHandle)->Result<PathBuf,String>{let p=app.path().app_local_data_dir().map_err(|e|e.to_string())?.join("installed");fs::create_dir_all(&p).map_err(|e|e.to_string())?;Ok(p)}
fn ensure_parents(root:&Path,rel:&Path)->Result<(),String>{let mut p=root.to_path_buf();for c in rel.parent().ok_or("Brak katalogu")?.components(){if !matches!(c,std::path::Component::Normal(_)){return Err("Nieprawidłowa ścieżka".into())}p.push(c);match fs::create_dir(&p){Ok(())=>{},Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists&&plain_dir(&p)=>{},Err(e)=>return Err(e.to_string())}}Ok(())}
#[tauri::command]pub async fn install_new_files(app:tauri::AppHandle,stage_id:String,game_path:String)->Result<String,String>{
 crate::vodka::ensure_game_stopped()?;
 let id=uuid::Uuid::parse_str(&stage_id).map_err(|e|e.to_string())?;
 let base=app.path().app_local_data_dir().map_err(|e|e.to_string())?.join("staging").join(id.to_string());let reg=registry(&app)?;
 tauri::async_runtime::spawn_blocking(move||{
 let _lock=INSTALL_LOCK.lock().map_err(|_|"Lock error")?;
 let root=PathBuf::from(game_path);if !root.is_absolute()||!plain_dir(&root)||!plain_dir(&base){return Err("Nieprawidłowy katalog".into())}
 let root=root.canonicalize().map_err(|e|e.to_string())?;let mut entries=vec![];walk(&base,&base,&root,&mut entries)?;
 if entries.is_empty()||entries.iter().any(|e|e.status!="new_file"){return Err("Instalacja zablokowana: konflikt, loader lub nieznana struktura.".into())}
 let install_id=uuid::Uuid::new_v4().to_string();let journal=reg.join(format!("{install_id}.json"));let mut record=Installed{id:install_id,root:root.to_string_lossy().into_owned(),files:vec![],source:release_source(&base.with_extension("json")),label:fs::read(base.with_extension("json")).ok().and_then(|b|serde_json::from_slice::<serde_json::Value>(&b).ok()).and_then(|v|v.get("local_label").and_then(|x|x.as_str()).map(str::to_owned))};
 let mut created:Vec<PathBuf>=vec![];
 let result=(||->Result<(),String>{for e in entries{let rel=Path::new(&e.path);if inspect(&root,rel)!="new_file"{return Err("Nowy konflikt".into())}ensure_parents(&root,rel)?;let src=base.join(rel);let hash=digest(&src)?;let dst=root.join(rel);let mut input=fs::File::open(src).map_err(|e|e.to_string())?;let mut output=fs::OpenOptions::new().write(true).create_new(true).open(&dst).map_err(|e|e.to_string())?;created.push(dst.clone());std::io::copy(&mut input,&mut output).map_err(|e|e.to_string())?;output.sync_all().map_err(|e|e.to_string())?;drop(output);if digest(&dst)?!=hash{return Err("Niezgodna suma pliku".into())}record.files.push(InstalledFile{path:e.path,sha256:hash,preserve:false});}
 let data=serde_json::to_vec_pretty(&record).map_err(|e|e.to_string())?;let mut j=fs::OpenOptions::new().write(true).create_new(true).open(&journal).map_err(|e|e.to_string())?;j.write_all(&data).map_err(|e|e.to_string())?;j.sync_all().map_err(|e|e.to_string())?;Ok(())})();
 if let Err(e)=result{let mut failures=vec![];for p in created.iter().rev(){if fs::remove_file(p).is_err(){failures.push(p.display().to_string())}}let _=fs::remove_file(journal);return Err(format!("{e}; nieusunięte pliki: {}",failures.join(", ")))}
 Ok(format!("Zainstalowano {} nowych plików. ID: {}",record.files.len(),record.id))
 }).await.map_err(|e|e.to_string())?
}
#[tauri::command]pub async fn installed_records(app:tauri::AppHandle)->Result<Vec<Installed>,String>{let mut out=vec![];for e in fs::read_dir(registry(&app)?).map_err(|e|e.to_string())?{let e=e.map_err(|e|e.to_string())?;if e.path().extension().and_then(|x|x.to_str())==Some("json")&&e.file_type().map_err(|e|e.to_string())?.is_file(){let r=serde_json::from_slice(&fs::read(e.path()).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;out.push(r)}}Ok(out)}

fn regular(p:&Path)->bool{fs::symlink_metadata(p).map(|m|{let ok=m.file_type().is_file()&&!m.file_type().is_symlink();#[cfg(windows)]{use std::os::windows::fs::MetadataExt;return ok&&m.file_attributes()&0x400==0;}#[cfg(not(windows))]{ok}}).unwrap_or(false)}
fn owned_path(root:&Path,rel:&Path)->Result<PathBuf,String>{if !plain_dir(root){return Err("Nieprawidłowy katalog".into())}let parts:Vec<_>=rel.components().collect();if !allowed_rel(rel){return Err("Niedozwolona ścieżka".into())}let mut p=root.to_path_buf();for (i,c) in parts.iter().enumerate(){if !matches!(c,std::path::Component::Normal(_)){return Err("Niedozwolona ścieżka".into())}p.push(c.as_os_str());if i+1<parts.len()&&!plain_dir(&p){return Err("Niebezpieczny katalog".into())}}if !regular(&p){return Err("Brak zwykłego pliku".into())}Ok(p)}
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

pub(crate) fn replace_checked(dst:&Path,src:&Path,expected:&str)->Result<(),String>{
 if !regular(dst)||!regular(src)||digest(dst)?!=expected{return Err("Plik zmieniony lub niebezpieczny".into())}
 let tmp=dst.with_file_name(format!(".vice-{}.tmp",uuid::Uuid::new_v4()));let result=(||->Result<(),String>{let mut a=fs::File::open(src).map_err(|e|e.to_string())?;let mut b=fs::OpenOptions::new().create_new(true).write(true).open(&tmp).map_err(|e|e.to_string())?;std::io::copy(&mut a,&mut b).map_err(|e|e.to_string())?;b.sync_all().map_err(|e|e.to_string())?;drop(b);if digest(&tmp)?!=digest(src)?||digest(dst)?!=expected{return Err("Niezgodna suma".into())}fs::rename(&tmp,dst).map_err(|e|e.to_string())?;Ok(())})();if result.is_err(){let _=fs::remove_file(tmp);}result
}
#[tauri::command]pub async fn apply_update(app:tauri::AppHandle,install_id:String,stage_id:String)->Result<String,String>{
 crate::vodka::ensure_game_stopped()?;
 let id=uuid::Uuid::parse_str(&install_id).map_err(|e|e.to_string())?.to_string();let sid=uuid::Uuid::parse_str(&stage_id).map_err(|e|e.to_string())?.to_string();let reg=registry(&app)?;let local=app.path().app_local_data_dir().map_err(|e|e.to_string())?;let base=local.join("staging").join(sid);
 // Backup command acquires the same lock separately; recheck all hashes below.
 let backup=backup_mod(app.clone(),id.clone()).await?;let bid=backup.strip_prefix("Kopia zapasowa: ").ok_or("Brak identyfikatora kopii")?.to_owned();
 tauri::async_runtime::spawn_blocking(move||{let _lock=INSTALL_LOCK.lock().map_err(|_|"Lock error")?;let journal=reg.join(format!("{id}.json"));if !regular(&journal)||!plain_dir(&base){return Err("Brak instalacji lub archiwum".into())}let mut record:Installed=serde_json::from_slice(&fs::read(&journal).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;let old=record.source.as_ref().ok_or("Nieznane źródło instalacji")?;let new=release_source(&base.with_extension("json")).ok_or("Nieznane źródło aktualizacji")?;if old.repository!=new.repository||old.tag==new.tag{return Err("Niezgodne repozytorium lub ta sama wersja".into())}let root=PathBuf::from(&record.root);if !root.is_absolute()||!plain_dir(&root){return Err("Nieprawidłowy katalog gry".into())}
 let mut entries=vec![];walk(&base,&base,&root,&mut entries)?;if entries.len()!=record.files.len()||entries.iter().any(|e|e.status!="conflict"||!record.files.iter().any(|f|f.path==e.path)){return Err("Aktualizacja zmienia zestaw plików lub loader; wymagana ręczna analiza".into())}
 let backup_dir=local.join("backups").join(&bid);let mut work=vec![];for f in &record.files{let rel=Path::new(&f.path);let dst=owned_path(&root,rel)?;let src=owned_path(&base,rel)?;let bak=owned_path(&backup_dir,rel)?;if digest(&dst)?!=f.sha256||digest(&bak)?!=f.sha256{return Err(format!("Zmieniony plik: {}",f.path))}work.push((dst,src,bak,f.sha256.clone()));}
 let mut changed=Vec::new();let result=(||->Result<(),String>{for (i,(dst,src,_,old_hash)) in work.iter().enumerate(){if record.files[i].preserve{continue}let new_hash=digest(src)?;replace_checked(dst,src,old_hash)?;changed.push((i,new_hash.clone()));record.files[i].sha256=new_hash;}record.source=Some(new);let tmp=reg.join(format!("{id}.{}.tmp",uuid::Uuid::new_v4()));let data=serde_json::to_vec_pretty(&record).map_err(|e|e.to_string())?;let mut j=fs::OpenOptions::new().create_new(true).write(true).open(&tmp).map_err(|e|e.to_string())?;j.write_all(&data).map_err(|e|e.to_string())?;j.sync_all().map_err(|e|e.to_string())?;drop(j);fs::rename(tmp,&journal).map_err(|e|e.to_string())?;Ok(())})();if let Err(e)=result{let mut failures=vec![];for (i,h) in changed.iter().rev(){let (dst,_,bak,_)=&work[*i];if replace_checked(dst,bak,h).is_err(){failures.push(dst.display().to_string())}}return Err(format!("{e}; kopia {bid}; nieprzywrócone: {}",failures.join(", ")))}Ok(format!("Zaktualizowano {} plików; kopia {bid}",work.len()))}).await.map_err(|e|e.to_string())?
}

#[tauri::command]pub async fn disable_mod(app:tauri::AppHandle,install_id:String)->Result<String,String>{
 crate::vodka::ensure_game_stopped()?;
 let id=uuid::Uuid::parse_str(&install_id).map_err(|e|e.to_string())?.to_string();let reg=registry(&app)?;let local=app.path().app_local_data_dir().map_err(|e|e.to_string())?;let backup=backup_mod(app.clone(),id.clone()).await?;let bid=backup.strip_prefix("Kopia zapasowa: ").ok_or("Brak kopii")?.to_owned();
 tauri::async_runtime::spawn_blocking(move||{let _lock=INSTALL_LOCK.lock().map_err(|_|"Lock error")?;let manifest=reg.join(format!("{id}.json"));let record:Installed=serde_json::from_slice(&fs::read(&manifest).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;let root=PathBuf::from(&record.root);let dir=local.join("backups").join(&bid);let mut work=vec![];for f in &record.files{let rel=Path::new(&f.path);let dst=owned_path(&root,rel)?;let src=owned_path(&dir,rel)?;if digest(&dst)?!=f.sha256||digest(&src)?!=f.sha256{return Err("Zmienione pliki; operacja zablokowana".into())}work.push((dst,src,f.sha256.clone()));}
 let disabled=reg.join(format!("{id}.disabled"));if disabled.exists(){return Err("Mod już wyłączony".into())}let mut removed=vec![];let result=(||->Result<(),String>{for (i,(dst,_,hash)) in work.iter().enumerate(){if digest(dst)?!=*hash{return Err("Plik zmieniony".into())}fs::remove_file(dst).map_err(|e|e.to_string())?;removed.push(i);}fs::rename(&manifest,&disabled).map_err(|e|e.to_string())?;Ok(())})();if let Err(e)=result{let mut failures=vec![];for i in removed{let (dst,src,_)=&work[i];if copy_new(src,dst).is_err(){failures.push(dst.display().to_string())}}return Err(format!("{e}; kopia {bid}; nieprzywrócone: {}",failures.join(", ")))}Ok(format!("Wyłączono mod. Kopia: {bid}"))}).await.map_err(|e|e.to_string())?
}
fn copy_new(src:&Path,dst:&Path)->Result<(),String>{if !regular(src){return Err("Nieprawidłowe źródło".into())}let hash=digest(src)?;let mut a=fs::File::open(src).map_err(|e|e.to_string())?;let mut b=fs::OpenOptions::new().create_new(true).write(true).open(dst).map_err(|e|e.to_string())?;let result=(||->Result<(),String>{std::io::copy(&mut a,&mut b).map_err(|e|e.to_string())?;b.sync_all().map_err(|e|e.to_string())?;if digest(dst)?!=hash{return Err("Niezgodna suma".into())}Ok(())})();drop(b);if result.is_err(){let _=fs::remove_file(dst);}result}
#[tauri::command]pub async fn enable_mod(app:tauri::AppHandle,backup_id:String)->Result<String,String>{
 crate::vodka::ensure_game_stopped()?;
 let bid=uuid::Uuid::parse_str(&backup_id).map_err(|e|e.to_string())?.to_string();let reg=registry(&app)?;let dir=app.path().app_local_data_dir().map_err(|e|e.to_string())?.join("backups").join(&bid);
 tauri::async_runtime::spawn_blocking(move||{let _lock=INSTALL_LOCK.lock().map_err(|_|"Lock error")?;let b:BackupManifest=serde_json::from_slice(&fs::read(dir.join("backup.json")).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;let id=uuid::Uuid::parse_str(&b.installation.id).map_err(|e|e.to_string())?.to_string();let disabled=reg.join(format!("{id}.disabled"));let active=reg.join(format!("{id}.json"));if b.id!=bid||!regular(&disabled)||active.exists(){return Err("Brak wyłączonej instalacji".into())}let old:Installed=serde_json::from_slice(&fs::read(&disabled).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;if serde_json::to_value(&old).map_err(|e|e.to_string())?!=serde_json::to_value(&b.installation).map_err(|e|e.to_string())?{return Err("Kopia nie odpowiada wyłączonej instalacji".into())}let root=PathBuf::from(&old.root);if !root.is_absolute()||!plain_dir(&root){return Err("Nieprawidłowy katalog".into())}let mut work=vec![];for f in &old.files{let rel=Path::new(&f.path);let src=owned_path(&dir,rel)?;if digest(&src)?!=f.sha256||inspect(&root,rel)!="new_file"{return Err("Konflikt lub uszkodzona kopia".into())}work.push((rel.to_path_buf(),src));}let mut created=vec![];let result=(||->Result<(),String>{for (rel,src) in work{ensure_parents(&root,&rel)?;let dst=root.join(rel);copy_new(&src,&dst)?;created.push(dst);}fs::rename(&disabled,&active).map_err(|e|e.to_string())?;Ok(())})();if let Err(e)=result{let mut failures=vec![];for dst in created{if fs::remove_file(&dst).is_err(){failures.push(dst.display().to_string())}}return Err(format!("{e}; nieusunięte: {}",failures.join(", ")))}Ok("Włączono mod".into())}).await.map_err(|e|e.to_string())?
}
#[tauri::command]pub async fn uninstall_disabled(app:tauri::AppHandle,install_id:String)->Result<String,String>{let id=uuid::Uuid::parse_str(&install_id).map_err(|e|e.to_string())?.to_string();let reg=registry(&app)?;let _lock=INSTALL_LOCK.lock().map_err(|_|"Lock error")?;let p=reg.join(format!("{id}.disabled"));if !regular(&p){return Err("Najpierw wyłącz mod".into())}fs::remove_file(p).map_err(|e|e.to_string())?;Ok("Usunięto rejestr wyłączonego moda. Kopie zachowano.".into())}

#[tauri::command]pub async fn restore_version(app:tauri::AppHandle,backup_id:String)->Result<String,String>{
 crate::vodka::ensure_game_stopped()?;
 let bid=uuid::Uuid::parse_str(&backup_id).map_err(|e|e.to_string())?.to_string();let local=app.path().app_local_data_dir().map_err(|e|e.to_string())?;let dir=local.join("backups").join(&bid);let reg=registry(&app)?;
 verify_backup(app.clone(),bid.clone()).await?;
 let b:BackupManifest=serde_json::from_slice(&fs::read(dir.join("backup.json")).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 let id=uuid::Uuid::parse_str(&b.installation.id).map_err(|e|e.to_string())?.to_string();let safety=backup_mod(app.clone(),id.clone()).await?;let safety_id=safety.strip_prefix("Kopia zapasowa: ").ok_or("Brak kopii")?.to_owned();
 tauri::async_runtime::spawn_blocking(move||{let _lock=INSTALL_LOCK.lock().map_err(|_|"Lock error")?;let journal=reg.join(format!("{id}.json"));if !regular(&journal){return Err("Brak aktywnej instalacji".into())}let current:Installed=serde_json::from_slice(&fs::read(&journal).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;let mut target=b.installation;if current.id!=id||target.id!=id||current.root!=target.root||current.files.len()!=target.files.len()||current.files.is_empty(){return Err("Niezgodna instalacja".into())}if current.source.as_ref().map(|s|&s.repository)!=target.source.as_ref().map(|s|&s.repository){return Err("Niezgodne źródło".into())}
 let root=PathBuf::from(&current.root);if !root.is_absolute()||!plain_dir(&root){return Err("Nieprawidłowy katalog".into())}let mut work=vec![];let mut seen=std::collections::BTreeSet::new();for f in &mut target.files{if !seen.insert(f.path.to_ascii_lowercase()){return Err("Powtórzona ścieżka".into())}let prev=current.files.iter().find(|x|x.path==f.path).ok_or("Inny zestaw plików")?;let saved=b.files.iter().find(|x|x.path==f.path).ok_or("Brak pliku kopii")?;let rel=Path::new(&f.path);let dst=owned_path(&root,rel)?;let src=owned_path(&dir,rel)?;let safe=owned_path(&local.join("backups").join(&safety_id),rel)?;if digest(&dst)?!=prev.sha256||digest(&safe)?!=prev.sha256||digest(&src)?!=saved.sha256{return Err("Zmienione pliki lub uszkodzona kopia".into())}f.sha256=saved.sha256.clone();work.push((dst,src,safe,prev.sha256.clone(),saved.sha256.clone()));}
 let mut changed=vec![];let result=(||->Result<(),String>{for (i,(dst,src,_,old,new)) in work.iter().enumerate(){replace_checked(dst,src,old)?;changed.push((i,new.clone()));}let tmp=reg.join(format!("{id}.{}.tmp",uuid::Uuid::new_v4()));let mut j=fs::OpenOptions::new().create_new(true).write(true).open(&tmp).map_err(|e|e.to_string())?;j.write_all(&serde_json::to_vec_pretty(&target).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;j.sync_all().map_err(|e|e.to_string())?;drop(j);fs::rename(tmp,&journal).map_err(|e|e.to_string())?;Ok(())})();if let Err(e)=result{let mut failures=vec![];for (i,h) in changed.iter().rev(){let (dst,_,safe,_,_)=&work[*i];if replace_checked(dst,safe,h).is_err(){failures.push(dst.display().to_string())}}return Err(format!("{e}; kopia bezpieczeństwa {safety_id}; nieprzywrócone: {}",failures.join(", ")))}Ok(format!("Przywrócono {} plików; kopia bieżącej wersji: {safety_id}",work.len()))}).await.map_err(|e|e.to_string())?
}

#[derive(Serialize)]pub struct OwnershipConflict{path:String,installations:Vec<String>}
#[tauri::command]pub async fn scan_ownership_conflicts(app:tauri::AppHandle,game_path:String)->Result<Vec<OwnershipConflict>,String>{let root=PathBuf::from(game_path).canonicalize().map_err(|e|e.to_string())?;let records=installed_records(app).await?;let mut paths=std::collections::BTreeMap::<String,std::collections::BTreeSet<String>>::new();for r in records{if PathBuf::from(&r.root).canonicalize().ok().as_ref()!=Some(&root){continue}for f in r.files{paths.entry(f.path.replace('\\',"/").to_ascii_lowercase()).or_default().insert(r.id.clone());}}Ok(paths.into_iter().filter(|(_,ids)|ids.len()>1).map(|(path,ids)|OwnershipConflict{path,installations:ids.into_iter().collect()}).collect())}

#[derive(Serialize)]pub struct IntegrityReport{id:String,missing:Vec<String>,changed:Vec<String>}
#[tauri::command]pub async fn verify_installations(app:tauri::AppHandle,game_path:String)->Result<Vec<IntegrityReport>,String>{
 let records=installed_records(app).await?;let root=PathBuf::from(game_path).canonicalize().map_err(|e|e.to_string())?;
 tauri::async_runtime::spawn_blocking(move||{
  let _lock=INSTALL_LOCK.lock().map_err(|_|"Lock error")?;let mut reports=vec![];
  for record in records{
   if PathBuf::from(&record.root).canonicalize().ok().as_ref()!=Some(&root){continue}
   let mut report=IntegrityReport{id:record.id,missing:vec![],changed:vec![]};
   for file in record.files{let rel=Path::new(&file.path);if !allowed_rel(rel){return Err("Nieprawidłowy rejestr instalacji".into())}let p=root.join(rel);
    if inspect(&root,rel)=="new_file"{report.missing.push(file.path)}
    else if owned_path(&root,rel).and_then(|p|digest(&p)).ok().as_deref()!=Some(file.sha256.as_str()){report.changed.push(file.path)}
   }reports.push(report);
  }Ok(reports)
 }).await.map_err(|e|e.to_string())?
}
/// Restore absent files only from the same registered release, with exact hashes.
/// Modified user files are left untouched.
#[tauri::command]pub async fn repair_install(app:tauri::AppHandle,install_id:String,stage_id:String)->Result<String,String>{
 crate::vodka::ensure_game_stopped()?;
 let id=uuid::Uuid::parse_str(&install_id).map_err(|e|e.to_string())?.to_string();let sid=uuid::Uuid::parse_str(&stage_id).map_err(|e|e.to_string())?.to_string();let reg=registry(&app)?;
 let base=app.path().app_local_data_dir().map_err(|e|e.to_string())?.join("staging").join(sid);
 tauri::async_runtime::spawn_blocking(move||{
  let _lock=INSTALL_LOCK.lock().map_err(|_|"Lock error")?;
  let record:Installed=serde_json::from_slice(&fs::read(reg.join(format!("{id}.json"))).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
  let old=record.source.as_ref().ok_or("Nieznane źródło moda")?;let source=release_source(&base.with_extension("json")).ok_or("Nieznane źródło paczki")?;
  if old.repository!=source.repository||old.tag!=source.tag||old.archive_sha256!=source.archive_sha256{return Err("Paczka nie odpowiada zainstalowanej wersji".into())}
  let root=PathBuf::from(&record.root);if !root.is_absolute()||!plain_dir(&root)||!plain_dir(&base){return Err("Nieprawidłowy folder".into())}
  let mut work=vec![];
  for file in &record.files{
   let rel=Path::new(&file.path);if inspect(&root,rel)!="new_file"{continue}
   let src=owned_path(&base,rel)?;if digest(&src)?!=file.sha256{return Err(format!("Niezgodna kopia pliku {}",file.path))}
   work.push((rel.to_path_buf(),src));
  }
  let mut created=vec![];
  let result=(||->Result<(),String>{for (rel,src) in work{if inspect(&root,&rel)!="new_file"{return Err("Plik pojawił się podczas naprawy".into())}ensure_parents(&root,&rel)?;let dst=root.join(&rel);copy_new(&src,&dst)?;created.push(dst);}Ok(())})();
  if let Err(e)=result{let mut failures=vec![];for p in created.iter().rev(){if fs::remove_file(p).is_err(){failures.push(p.display().to_string())}}return Err(format!("{e}; nieusunięte pliki: {}",failures.join(", ")))}
  Ok(format!("Przywrócono {} brakujących plików. Zachowano pozostałe pliki.",created.len()))
 }).await.map_err(|e|e.to_string())?
}


// Configuration edits are limited to registered text files and backed up before writing.
fn config_file(path:&str)->bool{
 matches!(Path::new(path).extension().and_then(|s|s.to_str()).map(|s|s.to_ascii_lowercase()).as_deref(),Some("ini"|"cfg"|"json"|"toml"|"xml"|"meta"))
}
#[derive(Serialize)]pub struct ConfigText{text:String,hash:String}
#[tauri::command]
pub async fn read_mod_config(app:tauri::AppHandle,install_id:String,path:String)->Result<ConfigText,String>{
 let id=uuid::Uuid::parse_str(&install_id).map_err(|e|e.to_string())?.to_string();
 let reg=registry(&app)?;
 tauri::async_runtime::spawn_blocking(move||{
  let _lock=INSTALL_LOCK.lock().map_err(|_|"Lock error")?;
  let manifest=reg.join(format!("{id}.json"));if !regular(&manifest)||!config_file(&path){return Err("Niedozwolony plik konfiguracji.".into())}
  let record:Installed=serde_json::from_slice(&fs::read(manifest).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
  let file=record.files.iter().find(|f|f.path==path).ok_or("Plik nie należy do moda.")?;
  let p=owned_path(Path::new(&record.root),Path::new(&path))?;
  if fs::metadata(&p).map_err(|e|e.to_string())?.len()>262144{return Err("Plik jest zbyt duży do edycji.".into())}
  let bytes=fs::read(&p).map_err(|e|e.to_string())?;
  let hash=digest(&p)?;if hash!=file.sha256{return Err("Plik zmieniono poza Leonidą. Sprawdź jego stan.".into())}
  let text=String::from_utf8(bytes).map_err(|_|"Obsługiwane są pliki UTF-8.")?;
  Ok(ConfigText{text,hash})
 }).await.map_err(|e|e.to_string())?
}
#[tauri::command]
pub async fn write_mod_config(app:tauri::AppHandle,install_id:String,path:String,text:String,expected:String)->Result<(),String>{
 crate::vodka::ensure_game_stopped()?;
 if text.len()>262144||!config_file(&path){return Err("Nieprawidłowa konfiguracja.".into())}
 let id=uuid::Uuid::parse_str(&install_id).map_err(|e|e.to_string())?.to_string();
 let reg=registry(&app)?;let local=app.path().app_local_data_dir().map_err(|e|e.to_string())?;
 let backup=backup_mod(app.clone(),id.clone()).await?;
 let bid=backup.strip_prefix("Kopia zapasowa: ").ok_or("Brak kopii.")?.to_owned();
 tauri::async_runtime::spawn_blocking(move||{
  let _lock=INSTALL_LOCK.lock().map_err(|_|"Lock error")?;
  let journal=reg.join(format!("{id}.json"));if !regular(&journal){return Err("Brak instalacji.".into())}
  let mut record:Installed=serde_json::from_slice(&fs::read(&journal).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
  let i=record.files.iter().position(|f|f.path==path).ok_or("Plik nie należy do moda.")?;
  let dst=owned_path(Path::new(&record.root),Path::new(&path))?;
  let safe=owned_path(&local.join("backups").join(&bid),Path::new(&path))?;
  if record.files[i].sha256!=expected||digest(&dst)?!=expected||digest(&safe)?!=expected{return Err("Konflikt wersji pliku.".into())}
  let tmp=dst.with_file_name(format!(".leonida-{}.tmp",uuid::Uuid::new_v4()));
  let result=(||->Result<(),String>{
   let mut f=fs::OpenOptions::new().create_new(true).write(true).open(&tmp).map_err(|e|e.to_string())?;
   f.write_all(text.as_bytes()).map_err(|e|e.to_string())?;f.sync_all().map_err(|e|e.to_string())?;drop(f);
   let hash=digest(&tmp)?;replace_checked(&dst,&tmp,&expected)?;
   record.files[i].sha256=hash.clone();record.files[i].preserve=true;
   let jtmp=reg.join(format!("{id}.{}.tmp",uuid::Uuid::new_v4()));
   let save=(||->Result<(),String>{
    let mut j=fs::OpenOptions::new().create_new(true).write(true).open(&jtmp).map_err(|e|e.to_string())?;
    j.write_all(&serde_json::to_vec_pretty(&record).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    j.sync_all().map_err(|e|e.to_string())?;drop(j);fs::rename(&jtmp,&journal).map_err(|e|e.to_string())
   })();
   if let Err(e)=save{let _=fs::remove_file(&jtmp);replace_checked(&dst,&safe,&hash).map_err(|r|format!("{e}; cofnięcie: {r}; kopia {bid}"))?;return Err(e)}
   Ok(())
  })();let _=fs::remove_file(tmp);result
 }).await.map_err(|e|e.to_string())?
}

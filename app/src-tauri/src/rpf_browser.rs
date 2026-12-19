// Read-only RPF9 browsing via the MIT-licensed vicerpf-core crate.
// Original game archives are never modified.
use serde::Serialize;
use std::{path::{Path,PathBuf},fs,io::Write};
use vicerpf_core::{exe::Exe,rpf::Archive};

fn regular(p:&Path)->bool{
 fs::symlink_metadata(p).map(|m|{
  let ok=m.is_file()&&!m.file_type().is_symlink();
  #[cfg(windows)] {use std::os::windows::fs::MetadataExt;return ok&&m.file_attributes()&0x400==0;}
  #[cfg(not(windows))] {ok}
 }).unwrap_or(false)
}
#[tauri::command]
pub async fn pick_file(kind:String)->Result<Option<String>,String>{
 #[cfg(windows)] {
  let filter=match kind.as_str(){
   "exe"=>"Game executable|game_scarlett_master.exe",
   "rpf"=>"RPF archives|*.rpf",
   "mod"=>"Archiwa modów|*.zip;*.7z;*.rar",
   "replacement"=>"Pliki|*.*",
   "media"=>"Modele i dźwięki|*.glb;*.wav;*.ogg;*.mp3;*.flac",
   _=>return Err("Nieznany typ pliku.".into()),
  };
  tauri::async_runtime::spawn_blocking(move||{
   // The script is fixed; no user-controlled text is interpolated.
   let script=format!("Add-Type -AssemblyName System.Windows.Forms; $d=New-Object System.Windows.Forms.OpenFileDialog; $d.Filter='{}'; $d.CheckFileExists=$true; if ($d.ShowDialog() -eq 'OK') {{ [Console]::OutputEncoding=[Text.Encoding]::UTF8; [Console]::Write($d.FileName) }}",filter);
   let result=std::process::Command::new("powershell.exe").args(["-NoProfile","-STA","-Command",&script]).output().map_err(|e|e.to_string())?;
   if !result.status.success(){return Err("Nie można otworzyć wyboru pliku.".into())}
   let path=String::from_utf8_lossy(&result.stdout).trim().to_owned();
   Ok(if path.is_empty(){None}else{Some(path)})
  }).await.map_err(|e|e.to_string())?
 }
 #[cfg(not(windows))] {let _=kind;Err("Wybór pliku jest dostępny w Windows.".into())}
}

#[tauri::command]
pub async fn pick_folder()->Result<Option<String>,String>{
 #[cfg(windows)] {
  tauri::async_runtime::spawn_blocking(move||{
   let script="Add-Type -AssemblyName System.Windows.Forms; $d=New-Object System.Windows.Forms.FolderBrowserDialog; if ($d.ShowDialog() -eq 'OK') { [Console]::OutputEncoding=[Text.Encoding]::UTF8; [Console]::Write($d.SelectedPath) }";
   let r=std::process::Command::new("powershell.exe").args(["-NoProfile","-STA","-Command",script]).output().map_err(|e|e.to_string())?;
   if !r.status.success(){return Err("Nie można wybrać folderu.".into())}
   let p=String::from_utf8_lossy(&r.stdout).trim().to_owned();Ok(if p.is_empty(){None}else{Some(p)})
  }).await.map_err(|e|e.to_string())?
 }
 #[cfg(not(windows))] {Err("Wybór folderu jest dostępny w Windows.".into())}
}
fn open(exe:&str,archive:&str,nested:&[usize])->Result<(Exe,Archive),String>{
 let exe_path=PathBuf::from(exe);let archive_path=PathBuf::from(archive);
 if !exe_path.is_absolute()||!archive_path.is_absolute()||!regular(&exe_path)||!regular(&archive_path)||
 !exe_path.file_name().and_then(|s|s.to_str()).is_some_and(|s|s.eq_ignore_ascii_case("game_scarlett_master.exe"))||
 !archive_path.extension().and_then(|s|s.to_str()).is_some_and(|s|s.eq_ignore_ascii_case("rpf"))||nested.len()>8{
  return Err("Wskaż plik gry game_scarlett_master.exe i archiwum RPF.".into())
 }
 let game=Exe::load(&exe_path).map_err(|e|format!("Nie można odczytać pliku gry: {e}"))?;
 let mut a=Archive::open(&game,&archive_path).map_err(|e|format!("Nie można otworzyć RPF: {e}"))?;
 for &index in nested{
  let e=a.entries.get(index).ok_or("Nieprawidłowy wpis archiwum.")?;
  a=a.nested(&game,e,&format!("{:016x}",e.name)).map_err(|e|format!("Nie można otworzyć archiwum wewnętrznego: {e}"))?;
 }
 Ok((game,a))
}
#[derive(Serialize)]pub struct Row{index:usize,name:String,extension:String,bytes:u64}
#[derive(Serialize)]pub struct Listing{entries:Vec<Row>,total:usize}
#[tauri::command]
pub async fn list_entries(exe:String,archive:String,nested:Vec<usize>,query:String,offset:usize)->Result<Listing,String>{
 tauri::async_runtime::spawn_blocking(move||{
  let (game,a)=open(&exe,&archive,&nested)?;
  let q=query.to_ascii_lowercase();
  let mut entries=Vec::new();let mut total=0usize;
  for (index,e) in a.entries.iter().enumerate(){
   let name=format!("{:016x}",e.name);
   let ext=e.ty.and_then(|t|game.ext(t)).unwrap_or("").to_string();
   if !q.is_empty()&&!name.contains(&q)&&!ext.to_ascii_lowercase().contains(&q){continue}
   if total>=offset&&entries.len()<300{entries.push(Row{index,name,extension:ext,bytes:e.size});}
   total+=1;
  }
  Ok(Listing{entries,total})
 }).await.map_err(|e|e.to_string())?
}
fn bytes_for(exe:&str,archive:&str,nested:&[usize],index:usize)->Result<(Vec<u8>,String),String>{
 let (game,a)=open(exe,archive,nested)?;
 let entry=a.entries.get(index).ok_or("Brak wpisu.")?;
 if entry.size>64*1024*1024||entry.stored>64*1024*1024{return Err("Wpis przekracza limit podglądu i eksportu 64 MiB.".into())}
 let ext=entry.ty.and_then(|t|game.ext(t)).unwrap_or("bin").trim_start_matches('.').to_ascii_lowercase();
 let ext=if !ext.is_empty()&&ext.len()<=12&&ext.bytes().all(|b|b.is_ascii_alphanumeric()){ext}else{"bin".into()};
 let bytes=a.read(&game,entry).map_err(|e|format!("Błąd odczytu: {e}"))?;
 Ok((bytes,format!("{:016x}.{ext}",entry.name)))
}
#[derive(Serialize)]pub struct Preview{size:usize,text:Option<String>}
#[tauri::command]
pub async fn read_entry(exe:String,archive:String,nested:Vec<usize>,index:usize)->Result<Preview,String>{
 tauri::async_runtime::spawn_blocking(move||{
  let (bytes,_)=bytes_for(&exe,&archive,&nested,index)?;
  let text=if bytes.len()<=128*1024&&!bytes.contains(&0){String::from_utf8(bytes.clone()).ok()}else{None};
  Ok(Preview{size:bytes.len(),text})
 }).await.map_err(|e|e.to_string())?
}
#[tauri::command]
pub async fn export_entry(app:tauri::AppHandle,exe:String,archive:String,nested:Vec<usize>,index:usize)->Result<String,String>{
 use tauri::Manager;
 let downloads=app.path().download_dir().map_err(|e|e.to_string())?;
 tauri::async_runtime::spawn_blocking(move||{
  let (bytes,name)=bytes_for(&exe,&archive,&nested,index)?;
  if !downloads.is_dir(){return Err("Brak folderu pobierania.".into())}
  let path=downloads.join(format!("Leonida-{}-{}",uuid::Uuid::new_v4(),name));
  let mut f=fs::OpenOptions::new().write(true).create_new(true).open(&path).map_err(|e|e.to_string())?;
  f.write_all(&bytes).map_err(|e|e.to_string())?;f.sync_all().map_err(|e|e.to_string())?;
  Ok(path.display().to_string())
 }).await.map_err(|e|e.to_string())?
}

// Rebuild a separate top-level archive. Game files are never overwritten.
#[tauri::command]
pub async fn rebuild_copy(app:tauri::AppHandle,exe:String,archive:String,index:usize,replacement:String)->Result<String,String>{
 use tauri::Manager;
 let downloads=app.path().download_dir().map_err(|e|e.to_string())?;
 tauri::async_runtime::spawn_blocking(move||{
  let src=PathBuf::from(replacement);
  if !src.is_absolute()||!regular(&src)||fs::metadata(&src).map_err(|e|e.to_string())?.len()>64*1024*1024{return Err("Wybierz zwykły plik do 64 MiB.".into())}
  let (game,a)=open(&exe,&archive,&[])?;
  let entry=a.entries.get(index).ok_or("Brak wpisu.")?;
  let bytes=fs::read(src).map_err(|e|e.to_string())?;
  let changes=vec![vicerpf_core::write::Change{name:entry.name,hash32:None,ty:entry.ty,bytes:bytes.clone(),raw:false,virt:None}];
  let out=downloads.join(format!("Leonida-{}.rpf",uuid::Uuid::new_v4()));
  let mut f=fs::OpenOptions::new().create_new(true).write(true).open(&out).map_err(|e|e.to_string())?;
  let result=(||->Result<(),String>{
   vicerpf_core::write::rebuild(&game,&a,&changes,&mut f).map_err(|e|format!("Nie można przebudować RPF: {e}"))?;
   f.sync_all().map_err(|e|e.to_string())?;drop(f);
   let check=Archive::open(&game,&out).map_err(|e|e.to_string())?;
   let found=check.entries.iter().find(|e|e.name==entry.name&&e.ty==entry.ty).ok_or("Brak zmienionego wpisu w kopii.")?;
   if check.read(&game,found).map_err(|e|e.to_string())?!=bytes{return Err("Weryfikacja kopii nie powiodła się.".into())}Ok(())
  })();
  if result.is_err(){let _=fs::remove_file(&out);}result?;Ok(out.display().to_string())
 }).await.map_err(|e|e.to_string())?
}

#[tauri::command]
pub async fn read_media_file(path:String)->Result<tauri::ipc::Response,String>{
 tauri::async_runtime::spawn_blocking(move||{
  let p=PathBuf::from(path);
  let ext=p.extension().and_then(|x|x.to_str()).unwrap_or("").to_ascii_lowercase();
  if !p.is_absolute()||!regular(&p)||!matches!(ext.as_str(),"glb"|"wav"|"ogg"|"mp3"|"flac"){return Err("Nieobsługiwany plik podglądu.".into())}
  if fs::metadata(&p).map_err(|e|e.to_string())?.len()>32*1024*1024{return Err("Limit podglądu wynosi 32 MiB.".into())}
  let bytes=fs::read(p).map_err(|e|e.to_string())?;
  Ok(tauri::ipc::Response::new(bytes))
 }).await.map_err(|e|e.to_string())?
}

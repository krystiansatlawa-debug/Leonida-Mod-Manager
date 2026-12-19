// Local, bounded diagnostic log. No command arguments or file contents are recorded.
use std::{fs,io::{Read,Seek,SeekFrom,Write},path::{Path,PathBuf},sync::{Mutex,OnceLock},time::{SystemTime,UNIX_EPOCH,Duration}};
use tauri::Manager;
static DIR:OnceLock<PathBuf>=OnceLock::new();
static LOCK:Mutex<()>=Mutex::new(());
const LIMIT:u64=1024*1024;
const KEEP:u64=14*24*60*60;
fn now()->String{
 let seconds=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
 let z=(seconds/86400) as i64+719468;
 let era=z/146097;let doe=z-era*146097;
 let yoe=(doe-doe/1460+doe/36524-doe/146096)/365;
 let mut year=yoe+era*400;let doy=doe-(365*yoe+yoe/4-yoe/100);
 let mp=(5*doy+2)/153;let day=doy-(153*mp+2)/5+1;
 let month=mp+if mp<10{3}else{-9};if month<=2{year+=1}
 format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",seconds/3600%24,seconds/60%60,seconds%60)
}
fn regular(p:&Path)->bool{
 fs::symlink_metadata(p).map(|m|{
  let ok=m.is_file()&&!m.file_type().is_symlink();
  #[cfg(windows)] {use std::os::windows::fs::MetadataExt;return ok&&m.file_attributes()&0x400==0;}
  #[cfg(not(windows))] {ok}
 }).unwrap_or(false)
}
fn safe_dir(p:&Path)->bool{
 fs::symlink_metadata(p).map(|m|{
  let ok=m.is_dir()&&!m.file_type().is_symlink();
  #[cfg(windows)] {use std::os::windows::fs::MetadataExt;return ok&&m.file_attributes()&0x400==0;}
  #[cfg(not(windows))] {ok}
 }).unwrap_or(false)
}
fn scrub(raw:&str)->String{
 let mut s=raw.chars().take(2000).map(|c|if c.is_control(){' '}else{c}).collect::<String>();
 for key in ["USERPROFILE","HOME"]{if let Ok(v)=std::env::var(key){if v.len()>3{s=s.replace(&v,"<profil użytkownika>");}}}
 let mut hide_next=false;
 s.split_whitespace().map(|word|{
  let lower=word.to_ascii_lowercase();
  let hide=hide_next||["ghp_","gho_","ghu_","ghs_","ghr_","github_pat_","bearer ","token=","password=","apikey=","api_key=","authorization:"].iter().any(|p|lower.contains(p));
  hide_next=lower=="bearer"||lower=="authorization:";
  if hide||lower.starts_with("https://")||lower.starts_with("http://"){"[ukryto]".to_owned()}else{word.to_owned()}
 }).collect::<Vec<_>>().join(" ")
}
fn file(dir:&Path,n:usize)->PathBuf{if n==0{dir.join("leonida.log")}else{dir.join(format!("leonida.{n}.log"))}}
fn prune(dir:&Path){
 for n in 0..=4{let p=file(dir,n);if regular(&p){
  let expired=fs::metadata(&p).and_then(|m|m.modified()).ok().and_then(|t|t.elapsed().ok()).is_some_and(|age|age>Duration::from_secs(KEEP));
  if expired{let _=fs::remove_file(p);}
 }}
}
fn append(level:&str,message:&str)->Result<(),String>{
 let _guard=LOCK.try_lock().map_err(|_|"Dziennik zajęty.")?;
 let dir=DIR.get().ok_or("Brak katalogu dziennika.")?;
 if !safe_dir(dir){return Err("Nieprawidłowy katalog dziennika.".into())}
 let current=file(dir,0);
 if fs::symlink_metadata(&current).is_ok()&&!regular(&current){return Err("Nieprawidłowy plik dziennika.".into())}
 if fs::metadata(&current).map(|m|m.len()>=LIMIT).unwrap_or(false){
  let oldest=file(dir,4);if regular(&oldest){fs::remove_file(oldest).map_err(|e|e.to_string())?;}
  for n in (0..4).rev(){let from=file(dir,n);let to=file(dir,n+1);
   if from.exists(){if !regular(&from)||to.exists(){return Err("Nie można obrócić dziennika.".into())}fs::rename(from,to).map_err(|e|e.to_string())?;}
  }
 }
 let level=match level{"error"=>"ERROR","warn"=>"WARN",_=>"INFO"};
 let mut f=fs::OpenOptions::new().create(true).append(true).open(current).map_err(|e|e.to_string())?;
 writeln!(f,"{} {level} {}",now(),scrub(message)).map_err(|e|e.to_string())
}
pub fn init(app:&tauri::AppHandle){
 if let Ok(base)=app.path().app_local_data_dir(){
  let dir=base.join("logs");if fs::create_dir_all(&dir).is_ok()&&safe_dir(&dir){
   prune(&dir);let _=DIR.set(dir);let _=append("info",concat!("Leonida ",env!("CARGO_PKG_VERSION")," uruchomiona."));
  }
 }
 let previous=std::panic::take_hook();
 std::panic::set_hook(Box::new(move|info|{let _=append("error",&format!("Błąd krytyczny: {info}"));previous(info);}));
}
#[tauri::command]
pub fn log_event(level:String,message:String){let _=append(&level,&message);}
#[derive(serde::Serialize)]
pub struct LogView{path:String,text:String,truncated:bool}
#[tauri::command]
pub fn read_app_log()->Result<LogView,String>{
 let _guard=LOCK.lock().map_err(|_|"Dziennik zajęty.")?;
 let dir=DIR.get().ok_or("Dziennik jest niedostępny.")?;
 if !safe_dir(dir){return Err("Nieprawidłowy katalog.".into())}
 let p=file(dir,0);if fs::symlink_metadata(&p).is_err(){return Ok(LogView{path:p.display().to_string(),text:String::new(),truncated:false})}
 if !regular(&p){return Err("Nieprawidłowy plik.".into())}
 let mut f=fs::File::open(&p).map_err(|e|e.to_string())?;let len=f.metadata().map_err(|e|e.to_string())?.len();
 let start=len.saturating_sub(256*1024);f.seek(SeekFrom::Start(start)).map_err(|e|e.to_string())?;
 let mut bytes=vec![];f.take(256*1024).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
 Ok(LogView{path:p.display().to_string(),text:String::from_utf8_lossy(&bytes).into_owned(),truncated:start>0})
}
#[tauri::command]
pub fn open_app_logs()->Result<(),String>{
 let dir=DIR.get().ok_or("Dziennik jest niedostępny.")?;if !safe_dir(dir){return Err("Nieprawidłowy katalog.".into())}
 #[cfg(windows)] {std::process::Command::new("explorer.exe").arg(dir).spawn().map_err(|e|e.to_string())?;Ok(())}
 #[cfg(not(windows))] {Err("Otwieranie folderu jest dostępne w Windows.".into())}
}
#[tauri::command]
pub fn export_app_report(app:tauri::AppHandle)->Result<String,String>{
 let view=read_app_log()?;let dir=app.path().download_dir().map_err(|e|e.to_string())?;
 let p=dir.join(format!("Leonida-raport-{}.txt",uuid::Uuid::new_v4()));
 let mut f=fs::OpenOptions::new().create_new(true).write(true).open(&p).map_err(|e|e.to_string())?;
 writeln!(f,"Leonida {}\nSystem: {}\n\n{}",env!("CARGO_PKG_VERSION"),std::env::consts::OS,view.text).map_err(|e|e.to_string())?;
 f.sync_all().map_err(|e|e.to_string())?;Ok(p.display().to_string())
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn secrets_are_hidden(){let s=scrub("failed ghp_secret https://example.com/?token=abc token=abc Bearer secret");assert!(!s.contains("secret"));assert!(!s.contains("token=abc"));assert!(!s.contains("example.com"));}
 #[test]fn control_characters_are_removed(){assert!(!scrub("a\nb\rc").contains('\n'));}
}

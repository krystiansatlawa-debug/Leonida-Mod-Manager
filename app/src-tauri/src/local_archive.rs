// Local archives are staged before the standard install preview. Never run their contents.
use std::{fs,io::Write,path::{Path,PathBuf}};
#[cfg(windows)] use std::io::Read;
use tauri::Manager;

fn plain_file(p:&Path)->bool{
 fs::symlink_metadata(p).map(|m|{
  let ok=m.is_file()&&!m.file_type().is_symlink();
  #[cfg(windows)] {use std::os::windows::fs::MetadataExt;return ok&&m.file_attributes()&0x400==0;}
  #[cfg(not(windows))] {ok}
 }).unwrap_or(false)
}
#[cfg(windows)]
fn seven_zip()->Result<PathBuf,String>{
 for key in ["ProgramFiles","ProgramFiles(x86)"]{
  if let Some(base)=std::env::var_os(key){let p=PathBuf::from(base).join("7-Zip").join("7z.exe");if plain_file(&p){return Ok(p)}}
 }
 Err("Do archiwów 7z i RAR potrzebny jest zainstalowany 7-Zip w standardowym folderze Program Files.".into())
}
#[cfg(windows)]
fn extract_seven(base:&Path,archive:&Path)->Result<crate::staging::StageResult,String>{
 use std::process::{Command,Stdio};
 let exe=seven_zip()?;
 let listing=Command::new(&exe).args(["l","-slt","-ba","-sccUTF-8","-p-","--"]).arg(archive).stdin(Stdio::null()).output().map_err(|e|e.to_string())?;
 if !listing.status.success()||listing.stdout.len()>16*1024*1024{return Err("Nie można odczytać archiwum lub jest zaszyfrowane.".into())}
 let text=String::from_utf8_lossy(&listing.stdout);
 let mut rows=vec![];let mut seen=std::collections::BTreeSet::new();let mut total=0u64;
 for block in text.split("\r\n\r\n").flat_map(|x|x.split("\n\n")){
  let fields:std::collections::BTreeMap<_,_>=block.lines().filter_map(|l|l.split_once(" = ")).collect();
  let Some(&name)=fields.get("Path")else{continue};
  if fields.contains_key("Symbolic Link")||fields.contains_key("Hard Link")||fields.get("Encrypted")==Some(&"+"){return Err("Dowiązania i zaszyfrowane archiwa nie są obsługiwane.".into())}
  let attr=fields.get("Attributes").copied().unwrap_or("");
  if fields.get("Folder")==Some(&"+")||attr.starts_with('D')||attr.starts_with('d'){continue}
  let safe=name.replace('\\',"/");
  if !crate::staging::safe_name(&safe)||!seen.insert(safe.to_lowercase()){return Err("Niebezpieczna lub powtórzona ścieżka w archiwum.".into())}
  let size=fields.get("Size").and_then(|v|v.parse::<u64>().ok()).ok_or("Brak rozmiaru wpisu.")?;
  total=total.checked_add(size).ok_or("Za duże archiwum.")?;
  if total>4*1024*1024*1024||rows.len()>=10000{return Err("Przekroczono limit rozpakowania.".into())}
  rows.push((name.to_owned(),safe,size));
 }
 if rows.is_empty(){return Err("Archiwum nie zawiera obsługiwanych plików.".into())}
 let id=uuid::Uuid::new_v4().to_string();let stages=base.join("staging");fs::create_dir_all(&stages).map_err(|e|e.to_string())?;
 let dest=stages.join(&id);fs::create_dir(&dest).map_err(|e|e.to_string())?;
 let result=(||->Result<crate::staging::StageResult,String>{
  let mut files=vec![];
  for (name,safe,size) in rows{
   let path=dest.join(&safe);if let Some(p)=path.parent(){fs::create_dir_all(p).map_err(|e|e.to_string())?}
   let mut child=Command::new(&exe).args(["x","-so","-spd","-y","-p-","--"]).arg(archive).arg(&name).stdin(Stdio::null()).stderr(Stdio::null()).stdout(Stdio::piped()).spawn().map_err(|e|e.to_string())?;
   let write=(||->Result<(),String>{
    let mut output=fs::OpenOptions::new().create_new(true).write(true).open(&path).map_err(|e|e.to_string())?;
    let stdout=child.stdout.take().ok_or("Brak wyjścia 7-Zip.")?;
    let n=std::io::copy(&mut stdout.take(size.saturating_add(1)),&mut output).map_err(|e|e.to_string())?;
    if n!=size{return Err("Niezgodny rozmiar wypakowanego pliku.".into())}Ok(())
   })();
   if write.is_err(){let _=child.kill();}let status=child.wait().map_err(|e|e.to_string())?;write?;
   if !status.success(){return Err("7-Zip nie wypakował wpisu.".into())}files.push(safe);
  }
  fs::write(dest.with_extension("json"),b"{}").map_err(|e|e.to_string())?;
  Ok(crate::staging::StageResult{id:id.clone(),files})
 })();
 if result.is_err(){let _=fs::remove_dir_all(&dest);let _=fs::remove_file(dest.with_extension("json"));}result
}
#[tauri::command]
pub async fn stage_local_archive(app:tauri::AppHandle,path:String)->Result<crate::staging::StageResult,String>{
 let base=app.path().app_local_data_dir().map_err(|e|e.to_string())?;
 tauri::async_runtime::spawn_blocking(move||{
  let archive=PathBuf::from(path);
  if !archive.is_absolute()||!plain_file(&archive)||fs::metadata(&archive).map_err(|e|e.to_string())?.len()>2*1024*1024*1024{return Err("Nieprawidłowe archiwum lub przekroczono limit 2 GiB.".into())}
  let label=archive.file_stem().and_then(|s|s.to_str()).unwrap_or("Mod lokalny").chars().filter(|c|!c.is_control()).take(100).collect::<String>();
  let staged=match archive.extension().and_then(|x|x.to_str()).unwrap_or("").to_ascii_lowercase().as_str(){
   "zip"=>{
    let dir=base.join("downloads");fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
    let id=uuid::Uuid::new_v4();let tmp=dir.join(format!("{id}.download"));
    let mut input=fs::File::open(&archive).map_err(|e|e.to_string())?;
    let mut out=fs::OpenOptions::new().create_new(true).write(true).open(&tmp).map_err(|e|e.to_string())?;
    let result=(||{std::io::copy(&mut input,&mut out).map_err(|e|e.to_string())?;out.sync_all().map_err(|e|e.to_string())?;drop(out);
     let staged=crate::staging::extract(base.clone(),id)?;
     let meta=base.join("staging").join(&staged.id).with_extension("json");fs::write(meta,b"{}").map_err(|e|e.to_string())?;Ok(staged)
    })();let _=fs::remove_file(tmp);result
   }
   "7z"|"rar"=>{
    #[cfg(windows)] {extract_seven(&base,&archive)}
    #[cfg(not(windows))] {Err("7-Zip jest obsługiwany w Windows.".into())}
   }
   _=>Err("Wybierz ZIP, 7z lub RAR.".into())
  }?;
  let meta=base.join("staging").join(&staged.id).with_extension("json");
  fs::write(meta,serde_json::to_vec(&serde_json::json!({"local_label":label})).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
  Ok(staged)
 }).await.map_err(|e|e.to_string())?
}

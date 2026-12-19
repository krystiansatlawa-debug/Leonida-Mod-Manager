// Explicit, copy-only migration between user-selected corresponding folders.
use std::{fs,io::{Read,Write},path::{Path,PathBuf}};
use sha2::{Sha256,Digest};
use serde::Serialize;

fn plain(p:&Path,dir:bool)->bool{
 fs::symlink_metadata(p).map(|m|{
  let ok=(if dir{m.is_dir()}else{m.is_file()}) && !m.file_type().is_symlink();
  #[cfg(windows)] {use std::os::windows::fs::MetadataExt;return ok&&m.file_attributes()&0x400==0;}
  #[cfg(not(windows))] {ok}
 }).unwrap_or(false)
}
fn hash(p:&Path)->Result<String,String>{
 if !plain(p,false){return Err("Nieprawidłowy plik.".into())}
 let mut f=fs::File::open(p).map_err(|e|e.to_string())?;let mut h=Sha256::new();let mut b=[0u8;65536];
 loop{let n=f.read(&mut b).map_err(|e|e.to_string())?;if n==0{break}h.update(&b[..n]);}
 Ok(format!("{:x}",h.finalize()))
}
fn root(raw:&str,kind:&str)->Result<PathBuf,String>{
 let p=PathBuf::from(raw);
 let name_ok=p.file_name().and_then(|n|n.to_str()).is_some_and(|n|{
  if kind=="saves"{matches!(n.to_ascii_lowercase().as_str(),"saves"|"save"|"savegames"|"savegame"|"savedata"|"save_data")}else{n.eq_ignore_ascii_case(kind)}
 });
 if !p.is_absolute()||!plain(&p,true)||!name_ok{
  return Err(format!("Wybierz istniejący folder typu {kind}."))
 }
 p.canonicalize().map_err(|e|e.to_string())
}
fn accepted(rel:&Path,kind:&str)->bool{
 let s=rel.to_string_lossy().replace('\\',"/").to_ascii_lowercase();
 if s.split('/').any(|p|p.is_empty()||p=="."||p==".."||p.contains(':')){return false}
 let leaf=s.rsplit('/').next().unwrap_or("");
 if kind=="saves"{
  return !matches!(leaf.rsplit('.').next().unwrap_or(""),"exe"|"dll"|"asi"|"bat"|"cmd"|"ps1"|"com"|"scr"|"msi"|"lnk"|"lua"|"luau"|"vbs"|"js"|"jar"|"reg"|"cpl");
 }
 !matches!(leaf,"vise_core.dll"|"xinput1_4.dll"|"vicehook.dll"|"scripthookvi.dll"|"vise-bundle.json"|"vise.ini"|"vise-luau.asi"|"vise-menu.asi"|"vise-vfs.asi"|"vicehook.ini")
}
fn collect(root:&Path,dir:&Path,kind:&str,depth:u8,out:&mut Vec<PathBuf>,total:&mut u64)->Result<(),String>{
 if depth>12{return Err("Zbyt głęboka struktura folderów.".into())}
 for entry in fs::read_dir(dir).map_err(|e|e.to_string())?{
  let p=entry.map_err(|e|e.to_string())?.path();
  if plain(&p,true){collect(root,&p,kind,depth+1,out,total)?;}
  else if plain(&p,false){
   let rel=p.strip_prefix(root).map_err(|e|e.to_string())?;
   if !accepted(rel,kind){continue}
   *total=total.checked_add(fs::metadata(&p).map_err(|e|e.to_string())?.len()).ok_or("Przekroczono limit.")?;
   if *total>4*1024*1024*1024||out.len()>=10000{return Err("Limit migracji 4 GiB lub 10 000 plików.".into())}
   out.push(rel.to_path_buf());
  }else{return Err("Wykryto dowiązanie lub nieobsługiwany plik.".into())}
 }Ok(())
}
fn target(root:&Path,rel:&Path,create:bool)->Result<PathBuf,String>{
 let mut p=root.to_path_buf();
 let parts:Vec<_>=rel.components().collect();
 for (i,c) in parts.iter().enumerate(){
  if !matches!(c,std::path::Component::Normal(_)){return Err("Nieprawidłowa ścieżka.".into())}
  p.push(c.as_os_str());
  if i+1<parts.len(){
   if p.exists(){if !plain(&p,true){return Err("Niebezpieczny katalog docelowy.".into())}}
   else if create{fs::create_dir(&p).map_err(|e|e.to_string())?;}
  }
 }Ok(p)
}
#[derive(Serialize)]pub struct Item{path:String,status:String}
#[derive(Serialize)]pub struct Plan{items:Vec<Item>,token:String}
fn plan(source:&str,dest:&str,kind:&str)->Result<(Plan,PathBuf,PathBuf,Vec<(PathBuf,String)>),String>{
 if !matches!(kind,"mods"|"plugins"|"scripts"|"saves"){return Err("Nieobsługiwany rodzaj folderu.".into())}
 let src=root(source,kind)?;let dst=root(dest,kind)?;
 if src.starts_with(&dst)||dst.starts_with(&src){return Err("Foldery muszą być rozłączne.".into())}
 let mut files=vec![];collect(&src,&src,kind,0,&mut files,&mut 0)?;files.sort();
 let mut items=vec![];let mut copies=vec![];let mut digest=Sha256::new();
 digest.update(src.to_string_lossy().as_bytes());digest.update(dst.to_string_lossy().as_bytes());digest.update(kind.as_bytes());
 for rel in files{
  let sh=hash(&src.join(&rel))?;let to=target(&dst,&rel,false)?;
  let status=if !to.exists(){"new"}else if plain(&to,false)&&hash(&to)?==sh{"identical"}else{"conflict"};
  digest.update(rel.to_string_lossy().as_bytes());digest.update(sh.as_bytes());digest.update(status.as_bytes());
  if status=="new"{copies.push((rel.clone(),sh));}
  items.push(Item{path:rel.to_string_lossy().into_owned(),status:status.into()});
 }
 Ok((Plan{items,token:format!("{:x}",digest.finalize())},src,dst,copies))
}
#[tauri::command]
pub async fn preview_migration(source:String,dest:String,kind:String)->Result<Plan,String>{
 tauri::async_runtime::spawn_blocking(move||plan(&source,&dest,&kind).map(|x|x.0)).await.map_err(|e|e.to_string())?
}
#[tauri::command]
pub async fn copy_migration(source:String,dest:String,kind:String,token:String)->Result<usize,String>{
 crate::vodka::ensure_game_stopped()?;
 #[cfg(windows)] {
  let r=std::process::Command::new("tasklist.exe").args(["/FO","CSV","/NH"]).output().map_err(|e|e.to_string())?;
  if !r.status.success(){return Err("Nie można sprawdzić procesów gry.".into())}
  let list=String::from_utf8_lossy(&r.stdout).to_ascii_lowercase();
  if ["\"larp.exe\"","\"larp-launcher.exe\"","\"game_scarlett_master.exe\""].iter().any(|n|list.contains(n)){
   return Err("Zamknij grę i launchery przed kopiowaniem.".into())
  }
 }
 tauri::async_runtime::spawn_blocking(move||{
  let (p,src,dst,copies)=plan(&source,&dest,&kind)?;
  if p.token!=token{return Err("Foldery zmieniły się od podglądu. Sprawdź je ponownie.".into())}
  let mut created:Vec<(PathBuf,String)>=vec![];
  let result=(||->Result<(),String>{
   for (rel,expected) in &copies{
    let from=src.join(rel);if hash(&from)?!=*expected{return Err("Źródło zmieniło się.".into())}
    let to=target(&dst,rel,true)?;
    let mut out=fs::OpenOptions::new().create_new(true).write(true).open(&to).map_err(|e|e.to_string())?;
    created.push((to.clone(),expected.clone()));
    let mut input=fs::File::open(from).map_err(|e|e.to_string())?;
    std::io::copy(&mut input,&mut out).map_err(|e|e.to_string())?;out.sync_all().map_err(|e|e.to_string())?;drop(out);
    if hash(&to)?!=*expected{return Err("Niezgodna suma kopii.".into())}
   }Ok(())
  })();
  if let Err(e)=result{
   let mut left=vec![];
   for (p,h) in created{if hash(&p).ok().as_ref()==Some(&h){if fs::remove_file(&p).is_err(){left.push(p.display().to_string());}}else{left.push(p.display().to_string());}}
   return Err(format!("{e} Sprawdź niepełne kopie: {}",left.join(", ")))
  }
  Ok(copies.len())
 }).await.map_err(|e|e.to_string())?
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn filters(){assert!(!accepted(Path::new("ViceHook.dll"),"mods"));assert!(accepted(Path::new("example.asi"),"mods"));assert!(!accepted(Path::new("bad.exe"),"saves"));}
 #[test]fn preview_conflicts(){
  let root=std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
  let a=root.join("a/mods");let b=root.join("b/mods");fs::create_dir_all(&a).unwrap();fs::create_dir_all(&b).unwrap();
  fs::write(a.join("x.asi"),b"a").unwrap();fs::write(b.join("x.asi"),b"b").unwrap();
  let (p,_,_,copies)=plan(a.to_str().unwrap(),b.to_str().unwrap(),"mods").unwrap();
  assert_eq!(p.items[0].status,"conflict");assert!(copies.is_empty());fs::remove_dir_all(root).unwrap();
 }
}

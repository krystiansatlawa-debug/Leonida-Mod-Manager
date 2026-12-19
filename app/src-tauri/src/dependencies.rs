use std::{fs,path::Path};
use serde::Serialize;
#[derive(Serialize)]pub struct Dependency{ name:String,status:String,files:Vec<String>,details:Vec<BinaryInfo> }
fn plain(p:&Path)->bool{fs::symlink_metadata(p).map(|m|{let ok=!m.file_type().is_symlink();#[cfg(windows)]{use std::os::windows::fs::MetadataExt;return ok&&m.file_attributes()&0x400==0;}#[cfg(not(windows))]{ok}}).unwrap_or(false)}
fn scan(root:&Path,dir:&Path,depth:u8,count:&mut usize,out:&mut [Dependency])->Result<(),String>{if depth>5{return Ok(())}for e in fs::read_dir(dir).map_err(|e|e.to_string())?{let e=e.map_err(|e|e.to_string())?;*count+=1;if *count>20000{return Err("Limit skanowania 20000 wpisów".into())}let p=e.path();if !plain(&p){continue}let t=e.file_type().map_err(|e|e.to_string())?;let n=e.file_name().to_string_lossy().to_ascii_lowercase();if t.is_dir(){if depth>0||["mods","scripts","plugins","profiles","vise","nmvi"].contains(&n.as_str()){scan(root,&p,depth+1,count,out)?;}}else if t.is_file(){let stem=n.rsplit_once('.').map(|x|x.0).unwrap_or(&n);if !matches!(p.extension().and_then(|x|x.to_str()).map(|x|x.to_ascii_lowercase()).as_deref(),Some("dll"|"asi"|"exe")){continue}for d in out.iter_mut(){let key=d.name.to_ascii_lowercase();if stem==key||stem.starts_with(&(key.clone()+"."))||stem.starts_with(&(key.clone()+"_"))||stem.starts_with(&(key+"-")){d.files.push(p.strip_prefix(root).unwrap_or(&p).to_string_lossy().into_owned());}}}}Ok(())}
#[tauri::command]pub async fn scan_dependencies(game_path:String)->Result<Vec<Dependency>,String>{tauri::async_runtime::spawn_blocking(move||{let root=std::path::PathBuf::from(game_path);if !root.is_absolute()||!root.is_dir()||!plain(&root){return Err("Nieprawidłowy katalog gry".into())}let mut out:Vec<_>=["VISE","NMVI","ViceHook","ScriptHook"].iter().map(|n|Dependency{name:n.to_string(),status:"not_detected".into(),files:vec![],details:vec![]}).collect();scan(&root,&root,0,&mut 0,&mut out)?;for d in &mut out{d.files.sort();d.details=d.files.iter().map(|f|binary_info(&root.join(f),f)).collect();d.status=if d.files.is_empty(){"not_detected"}else if d.files.len()>1{"multiple_candidates"}else{"candidate_detected"}.into();}Ok(out)}).await.map_err(|e|e.to_string())?}

#[derive(Serialize)]pub(crate) struct BinaryInfo{path:String,pub(crate) version:Option<String>,sha256:Option<String>,architecture:Option<String>}
pub(crate) fn binary_info(p:&Path,rel:&str)->BinaryInfo{
 use std::io::{Read,Seek,SeekFrom};use sha2::{Sha256,Digest};
 let mut info=BinaryInfo{path:rel.into(),version:None,sha256:None,architecture:None};
 if !plain(p){return info}let Ok(mut f)=fs::File::open(p)else{return info};let Ok(meta)=f.metadata()else{return info};if meta.len()>256*1024*1024{return info}
 let mut dos=[0u8;64];if f.read_exact(&mut dos).is_ok()&&&dos[..2]==b"MZ"{let off=u32::from_le_bytes([dos[60],dos[61],dos[62],dos[63]]) as u64;let mut pe=[0u8;6];if off+6<=meta.len()&&f.seek(SeekFrom::Start(off)).is_ok()&&f.read_exact(&mut pe).is_ok()&&&pe[..4]==b"PE\0\0"{info.architecture=Some(match u16::from_le_bytes([pe[4],pe[5]]){0x8664=>"x64",0x14c=>"x86",0xaa64=>"ARM64",_=>"unknown"}.into());}}
 if f.seek(SeekFrom::Start(0)).is_ok(){let mut h=Sha256::new();let mut buf=[0u8;65536];let mut total=0u64;loop{match f.read(&mut buf){Ok(0)=>{info.sha256=Some(format!("{:x}",h.finalize()));break},Ok(n)=>{total+=n as u64;if total>256*1024*1024{break}h.update(&buf[..n]);},Err(_)=>break}}}
 #[cfg(windows)]{info.version=windows_version(p);}
 info
}
#[cfg(windows)]fn windows_version(p:&Path)->Option<String>{
 use std::os::windows::ffi::OsStrExt;use std::ffi::c_void;
 #[link(name="version")]extern "system"{fn GetFileVersionInfoSizeW(name:*const u16,handle:*mut u32)->u32;fn GetFileVersionInfoW(name:*const u16,handle:u32,len:u32,data:*mut c_void)->i32;fn VerQueryValueW(data:*const c_void,sub:*const u16,out:*mut *mut c_void,len:*mut u32)->i32;}
 let name:Vec<u16>=p.as_os_str().encode_wide().chain(Some(0)).collect();let mut handle=0;unsafe{let size=GetFileVersionInfoSizeW(name.as_ptr(),&mut handle);if size==0||size>4*1024*1024{return None}let mut data=vec![0u32;(size as usize+3)/4];if GetFileVersionInfoW(name.as_ptr(),0,size,data.as_mut_ptr().cast())==0{return None}let sub=[92u16,0];let mut ptr=std::ptr::null_mut();let mut len=0;if VerQueryValueW(data.as_ptr().cast(),sub.as_ptr(),&mut ptr,&mut len)==0||ptr.is_null()||len<52{return None}let start=data.as_ptr() as usize;let addr=ptr as usize;if addr<start||addr.checked_add(52)?>start+size as usize{return None}let q=ptr.cast::<u32>();if q.read_unaligned()!=0xFEEF04BD{return None}let ms=q.add(2).read_unaligned();let ls=q.add(3).read_unaligned();Some(format!("{}.{}.{}.{}",ms>>16,ms&65535,ls>>16,ls&65535))}
}

#[derive(Serialize)]pub struct Finding{code:String,message:String,paths:Vec<String>}
#[tauri::command]pub async fn scan_runtime_conflicts(game_path:String)->Result<Vec<Finding>,String>{
 let deps=scan_dependencies(game_path).await?;let mut out=vec![];
 for d in deps{for f in &d.details{if matches!(f.architecture.as_deref(),Some("x86"|"ARM64")){out.push(Finding{code:"architecture_review".into(),message:format!("{}: architektura inna niż x64; sprawdź przeznaczenie pliku",d.name),paths:vec![f.path.clone()]});}}
 if d.details.len()>1{let hashes:std::collections::BTreeSet<_>=d.details.iter().filter_map(|f|f.sha256.as_ref()).collect();let versions:std::collections::BTreeSet<_>=d.details.iter().filter_map(|f|f.version.as_ref()).collect();let code=if hashes.len()>1{"different_binaries"}else if hashes.len()==1&&d.details.iter().all(|f|f.sha256.is_some()){"identical_candidates"}else{"multiple_candidates"};out.push(Finding{code:code.into(),message:format!("{}: {} kandydatów, {} rozpoznanych wersji; wymaga sprawdzenia kolejności ładowania",d.name,d.details.len(),versions.len()),paths:d.files});}}
 Ok(out)
}


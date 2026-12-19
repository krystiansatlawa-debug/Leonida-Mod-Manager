use std::{sync::{Mutex,atomic::{AtomicBool,Ordering}},time::Duration};
use tauri::{Manager,Emitter};
use tokio::io::AsyncWriteExt;
use sha2::{Sha256,Digest};
use serde::Serialize;
const LIMIT:u64=2*1024*1024*1024;
#[derive(Default)]
pub struct DownloadState { busy:Mutex<bool>, cancel:AtomicBool }
#[derive(Clone,Serialize)]
struct Progress { received:u64,total:Option<u64> }
fn valid_url(u:&reqwest::Url,initial:bool)->bool {
 u.scheme()=="https" && u.username().is_empty() && u.password().is_none() && u.port().is_none() && match u.host_str(){Some("github.com")=>!initial||{let p:Vec<_>=u.path().split('/').filter(|x|!x.is_empty()).collect();p.len()>=6&&p[2]=="releases"&&p[3]=="download"},Some("release-assets.githubusercontent.com"|"objects.githubusercontent.com"|"github-releases.githubusercontent.com")=>!initial,_=>false}
}
#[tauri::command]
pub fn cancel_download(state:tauri::State<'_,DownloadState>){state.cancel.store(true,Ordering::SeqCst);}
#[tauri::command]
pub async fn download_asset(app:tauri::AppHandle,state:tauri::State<'_,DownloadState>,url:String,expected_size:u64)->Result<String,String>{
 {let mut busy=state.busy.lock().map_err(|_|"Lock error")?;if *busy{return Err("Pobieranie już trwa.".into())}state.cancel.store(false,Ordering::SeqCst);*busy=true;}
 let result=run(&app,&state,&url,expected_size).await;
 if let Ok(mut busy)=state.busy.lock(){*busy=false;}
 result
}
async fn run(app:&tauri::AppHandle,state:&DownloadState,url:&str,expected:u64)->Result<String,String>{
 let u=reqwest::Url::parse(url).map_err(|e|e.to_string())?;
 if !valid_url(&u,true)||expected>LIMIT{return Err("Niedozwolony adres lub rozmiar.".into())}
 let client=reqwest::Client::builder().connect_timeout(Duration::from_secs(15)).timeout(Duration::from_secs(1800)).redirect(reqwest::redirect::Policy::custom(|a|{if a.previous().len()<8&&valid_url(a.url(),false){a.follow()}else{a.error("Niedozwolone przekierowanie")}})).build().map_err(|e|e.to_string())?;
 let mut response=client.get(u.clone()).send().await.map_err(|e|e.to_string())?.error_for_status().map_err(|e|e.to_string())?;
 let etag=response.headers().get(reqwest::header::ETAG).and_then(|v|v.to_str().ok()).filter(|v|v.starts_with('"')&&!v.starts_with("W/")).map(str::to_owned);
 let total=response.content_length().or(if expected>0{Some(expected)}else{None});
 if total.unwrap_or(0)>LIMIT{return Err("Plik przekracza limit 2 GiB.".into())}
 let dir=app.path().app_local_data_dir().map_err(|e|e.to_string())?.join("downloads");tokio::fs::create_dir_all(&dir).await.map_err(|e|e.to_string())?;
 let id=uuid::Uuid::new_v4().to_string();let temp=dir.join(format!("{id}.part"));let final_path=dir.join(format!("{id}.download"));
 let outcome:Result<String,String>=async{
 let mut file=tokio::fs::OpenOptions::new().write(true).create_new(true).open(&temp).await.map_err(|e|e.to_string())?;
 let mut hash=Sha256::new();let mut received=0u64;
 let mut retries=0;
 loop {
  if state.cancel.load(Ordering::SeqCst){return Err("Anulowano.".into())}
  let chunk=match tokio::time::timeout(Duration::from_secs(20),response.chunk()).await {
   Ok(Ok(chunk))=>chunk,
   _=>{
    if retries>=2 || received==0 || etag.is_none(){return Err("Połączenie przerwane. Pobierz paczkę ponownie.".into())}
    retries+=1;
    let resumed=client.get(u.clone()).header(reqwest::header::RANGE,format!("bytes={received}-"))
      .header(reqwest::header::IF_RANGE,etag.as_ref().unwrap()).send().await.map_err(|e|e.to_string())?;
    let range=resumed.headers().get(reqwest::header::CONTENT_RANGE).and_then(|v|v.to_str().ok()).unwrap_or("");
    let expected_prefix=format!("bytes {received}-");
    let same_etag=resumed.headers().get(reqwest::header::ETAG).and_then(|v|v.to_str().ok())==etag.as_deref();
    if resumed.status()!=reqwest::StatusCode::PARTIAL_CONTENT || !range.starts_with(&expected_prefix) || !same_etag {
     return Err("Serwer nie pozwala bezpiecznie wznowić pobierania.".into())
    }
    response=resumed;continue
   }
  };
  let Some(chunk)=chunk else{break};
  received+=chunk.len() as u64;if received>LIMIT || total.is_some_and(|n|received>n){return Err("Przekroczono limit.".into())}
  file.write_all(&chunk).await.map_err(|e|e.to_string())?;hash.update(&chunk);let _=app.emit("download-progress",Progress{received,total});
 }
 if state.cancel.load(Ordering::SeqCst){return Err("Anulowano.".into())}
 if total.is_some_and(|n|n!=received)||(expected>0&&expected!=received){return Err("Niezgodny rozmiar.".into())}
 file.sync_all().await.map_err(|e|e.to_string())?;drop(file);tokio::fs::rename(&temp,&final_path).await.map_err(|e|e.to_string())?;
 let digest=format!("{:x}",hash.finalize());let meta=serde_json::json!({"url":url,"sha256":digest});let sidecar=dir.join(format!("{id}.json"));if let Err(e)=tokio::fs::write(&sidecar,serde_json::to_vec(&meta).map_err(|e|e.to_string())?).await{let _=tokio::fs::remove_file(&final_path).await;let _=tokio::fs::remove_file(&sidecar).await;return Err(e.to_string())}Ok(format!("Zapisano: {} | SHA-256: {}",final_path.display(),digest))
 }.await;if outcome.is_err(){let _=tokio::fs::remove_file(&temp).await;}outcome
}


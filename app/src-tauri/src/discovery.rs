use serde::Serialize;
use std::time::Duration;
const HOSTS:&[&str]=&["gta6-mods.fr","www.gta6-mods.fr","viper-mods.com","www.viper-mods.com","gtavimods.org","www.gtavimods.org","vicemods.net","www.vicemods.net"];
fn allowed(u:&reqwest::Url)->bool{u.scheme()=="https"&&u.username().is_empty()&&u.password().is_none()&&u.port().is_none()&&u.host_str().is_some_and(|h|HOSTS.contains(&h))}
#[derive(Serialize)]pub struct Found{url:String,origin:String}
#[tauri::command]pub async fn discover_portal(url:String)->Result<Vec<Found>,String>{
 let u=reqwest::Url::parse(&url).map_err(|e|e.to_string())?;if !allowed(&u){return Err("Nieobsługiwany portal HTTPS.".into())}
 let client=reqwest::Client::builder().user_agent("VICE-Mod-Manager/0.7.4").timeout(Duration::from_secs(20)).redirect(reqwest::redirect::Policy::custom(|a|{if a.previous().len()<4&&allowed(a.url()){a.follow()}else{a.error("Niedozwolone przekierowanie")}})).build().map_err(|e|e.to_string())?;
 let mut r=client.get(u).send().await.map_err(|e|e.to_string())?.error_for_status().map_err(|e|e.to_string())?;
 let origin=r.url().to_string();let mut bytes=Vec::new();while let Some(chunk)=r.chunk().await.map_err(|e|e.to_string())?{if bytes.len()+chunk.len()>2*1024*1024{return Err("Strona przekracza 2 MiB".into())}bytes.extend_from_slice(&chunk);}
 Ok(extract(&String::from_utf8_lossy(&bytes),&origin))
}
fn extract(html:&str,origin:&str)->Vec<Found>{
 let doc=scraper::Html::parse_document(html);let selector=scraper::Selector::parse("a[href]").expect("static selector");let mut seen=std::collections::BTreeSet::new();
 for a in doc.select(&selector){let Some(h)=a.value().attr("href")else{continue};let Ok(u)=reqwest::Url::parse(h)else{continue};if u.scheme()!="https"||u.host_str()!=Some("github.com")||!u.username().is_empty()||u.password().is_some()||u.port().is_some(){continue}
 let p:Vec<_>=u.path().split('/').filter(|x|!x.is_empty()).collect();if p.len()<2||!p[..2].iter().all(|s|!s.is_empty()&&*s!="."&&*s!=".."&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b"_.-".contains(&b))){continue}
 if ["topics","orgs","users","settings","features","marketplace","search","login","signup","sponsors","collections","explore","about"].contains(&p[0]){continue}
 seen.insert(format!("https://github.com/{}/{}",p[0].to_ascii_lowercase(),p[1].trim_end_matches(".git").to_ascii_lowercase()));if seen.len()>=200{break}
 }seen.into_iter().map(|url|Found{url,origin:origin.into()}).collect()
}
#[cfg(test)]mod tests{use super::*;#[test]fn links(){let x=extract(r#"<a href="https://github.com/A/B/releases">a</a><a href="https://github.com/a/b">b</a><a href="https://evil.test/a/b">x</a>"#,"https://viper-mods.com/");assert_eq!(x.len(),1);assert_eq!(x[0].url,"https://github.com/a/b");}}


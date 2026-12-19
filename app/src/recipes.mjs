import {newestRelease,compareVersions} from './releases.mjs';
import {request} from './github.mjs';
import {originalAsset} from './identity.mjs';
export const frameworks = {
 vise:{repository:'letilav0/VISE',layout:'framework-vise',asset:/^VISE-Runner-Bundle-.*-windows-x64\.zip$/i,name:'VISE'},
 scripthook:{repository:'modpapi/scripthook-vi',layout:'framework-shvi',asset:/mods-folder\.zip$/i,name:'ScriptHook VI'},
 vicehook:{repository:'0x000NULL/vicehook',layout:'framework-vicehook',asset:/^ViceHook-[\d.]+-(?:windows-)?x64\.zip$/i,name:'ViceHook'},
};
export const layouts=['archive','native','vicehook-plugin','vise-plugin','vise-script','shvi-plugin'];
export function recipe(value){
 if(!value||value.schema!==1||!layouts.includes(value.layout)||!Array.isArray(value.requires)||value.requires.length>3)throw Error('Nieobsługiwany opis instalacji moda.');
 const seen=new Set();
 return {schema:1,layout:value.layout,requires:value.requires.map(x=>{
  if(!x||!frameworks[x.framework]||seen.has(x.framework)||typeof x.minimum!=='string'||compareVersions(x.minimum,x.minimum)===null)throw Error('Nieprawidłowa lub powtórzona zależność.');
  seen.add(x.framework);return {framework:x.framework,minimum:x.minimum};
 })};
}
export function choiceRecipe(layout){
 if(!layouts.includes(layout))throw Error('Nieznany układ plików.');
 return {schema:1,layout,requires:layout.startsWith('vise-')?[{framework:'vise',minimum:'0.0.0'}]:layout==='shvi-plugin'?[{framework:'scripthook',minimum:'0.0.0'}]:layout==='vicehook-plugin'?[{framework:'vicehook',minimum:'0.0.0'}]:[]};
}
export async function readRecipe(repository,tag,signal,fetcher=request){
 try{
  const data=await fetcher('https://api.github.com/repos/'+repository+'/contents/leonida.mod.json?ref='+encodeURIComponent(tag),signal);
  if(data.encoding!=='base64'||data.size>16384)throw Error('Nieprawidłowy opis instalacji.');
  const text=new TextDecoder().decode(Uint8Array.from(atob(data.content.replace(/\s/g,'')),c=>c.charCodeAt(0)));
  return recipe(JSON.parse(text));
 }catch(e){if(signal?.aborted)throw e;if(/HTTP 404/.test(String(e)))return null;throw e;}
}
export function playerAssets(release,repository){
 return (release?.assets||[]).filter(a=>/\.zip$/i.test(a.name)&&!/(?:sdk|source|linux|arm64|macos|symbols|debug|game-folder|runner-folder)/i.test(a.name)&&originalAsset(a.browser_download_url,repository)&&Number.isSafeInteger(a.size)&&a.size>0);
}
export function chooseAsset(release,repository,pattern){
 const assets=playerAssets(release,repository).filter(a=>!pattern||pattern.test(a.name));
 if(assets.length!==1)throw Error(assets.length?'Wydanie ma kilka paczek. Wybierz właściwy plik w szczegółach moda.':'Brak zgodnej paczki ZIP dla Windows.');
 return assets[0];
}
export async function installPlan({mod,release,selectedAsset,configuration,installed=[],signal,fetcher=request}){
 const plan=[];
 for(const dependency of configuration.requires){
  const framework=frameworks[dependency.framework];
  const known=installed.filter(x=>x.source?.repository?.toLowerCase()===framework.repository.toLowerCase());
  if(dependency.framework==='vise'&&configuration.layout==='vise-script'&&known.some(x=>x.external&&!x.luau))throw Error('Wykryto VISE bez modułu Luau. Uzupełnij instalację VISE przed instalacją skryptu.');
  if(known.some(x=>{const c=compareVersions(x.source.tag,dependency.minimum);return c!==null&&c>=0||x.external&&dependency.minimum==='0.0.0';}))continue;
  const latest=await newestRelease({source:'GitHub',fullName:framework.repository},signal,fetcher,true);
  const comparison=compareVersions(latest?.tag_name,dependency.minimum);
  if(comparison===null||comparison<0)throw Error('Brak wymaganej wersji: '+framework.name+' '+dependency.minimum);
  if(known.length)throw Error('Najpierw zaktualizuj zależność '+framework.name+' w „Moje mody”.');
  plan.push({repository:framework.repository,tag:latest.tag_name,asset:chooseAsset(latest,framework.repository,framework.asset),layout:framework.layout,name:framework.name,dependency:true});
 }
 plan.push({repository:mod.fullName,tag:release.tag_name,asset:selectedAsset||chooseAsset(release,mod.fullName),layout:configuration.layout,name:mod.name,requires:configuration.requires});
 return plan;
}

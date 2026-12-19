import React,{useEffect,useRef,useState} from 'react';
import {createRoot} from 'react-dom/client';
import {invoke} from './logged-invoke.mjs';
import {listen} from '@tauri-apps/api/event';
import {version} from '../package.json';
import {Migration} from './Migration.jsx';
import {LocalArchive} from './LocalArchive.jsx';
import {SaveSnapshots} from './SaveSnapshots.jsx';
const MediaViewer=React.lazy(()=>import('./MediaViewer.jsx').then(m=>({default:m.MediaViewer})));
import {PluginOrder} from './PluginOrder.jsx';
import {AppLog} from './AppLog.jsx';
import {ConfigEditor} from './ConfigEditor.jsx';
import {RpfBrowser} from './RpfBrowser.jsx';
import {Sidebar,Icon,pageTitle} from './Sidebar.jsx';
import {LauncherUpdater} from './LauncherUpdater.jsx';
import {cachedCatalog as catalog,clearCatalogCache} from './catalog-cache.mjs';
import {category,categories} from './metadata.mjs';
import {request,normalize} from './github.mjs';
import {githubIdentity} from './identity.mjs';
import {savedLinks,addLink} from './saved.mjs';
import {newestRelease,installedUpdates} from './releases.mjs';
import {choiceRecipe,readRecipe,recipe,installPlan,playerAssets,frameworks} from './recipes.mjs';
import {runInstallPlan} from './install-jobs.mjs';
import {summary,polishDescription} from './descriptions.mjs';
import {DependencyMap,ReleaseComparison} from './LibraryInsights.jsx';
import {buildConflictReport} from './conflict-report.mjs';
import {ModStats,ModInfo} from './ModInfo.jsx';
import {isolationRound,isolationAnswer} from './isolation.mjs';
import {Dashboard,TestMods,themes} from './WorkspaceTools.jsx';
import {summarizeLogs} from './diagnostic-summary.mjs';
import {checkRequirements} from './compatibility.mjs';
import {ModMedia,CardThumbnail} from './ModMedia.jsx';
import {readProfiles,writeProfiles,makeProfile,switchProfile,exportProfile,importPreview} from './profiles.mjs';
import './style.css';
const native=()=>Boolean(window.__TAURI_INTERNALS__);
const load=(key,fallback)=>{try{return JSON.parse(localStorage.getItem(key))||fallback;}catch{return fallback;}};
const sameRoot=(a,b)=>a?.replaceAll('\\','/').replace(/\/$/,'').toLowerCase()===b?.replaceAll('\\','/').replace(/\/$/,'').toLowerCase();
const friendly=error=>String(error).replace(/^Error:\s*/,'').replace(/Failed to fetch/g,'Brak połączenia ze źródłem').replace(/NetworkError[^.]*/g,'Błąd połączenia');

function Dialog({title,close,children}){
 const ref=useRef(null);
 useEffect(()=>{const previous=document.activeElement;ref.current?.focus();const key=e=>{if(e.key==='Escape')close();if(e.key==='Tab'){const nodes=[...ref.current.querySelectorAll('button:not(:disabled),input,select,a[href],summary')];if(!nodes.length){e.preventDefault();return;}const first=nodes[0],last=nodes.at(-1);if(e.shiftKey&&document.activeElement===first){e.preventDefault();last.focus();}else if(!e.shiftKey&&document.activeElement===last){e.preventDefault();first.focus();}}};document.addEventListener('keydown',key);return()=>{document.removeEventListener('keydown',key);previous?.focus?.();};},[close]);
 return <div className="overlay" onClick={close}><section ref={ref} tabIndex={-1} className="modal panel" role="dialog" aria-modal="true" aria-label={title} onClick={e=>e.stopPropagation()}><div className="sectionhead"><h2>{title}</h2><button className="icon-button" aria-label="Zamknij" onClick={close}>×</button></div>{children}</section></div>;
}
function Description({mod}){
 const [description,setDescription]=useState({text:summary(mod)}),ref=useRef(null);
 useEffect(()=>{const c=new AbortController();let started=false;const start=()=>{if(started)return;started=true;polishDescription(mod,c.signal).then(d=>{if(!c.signal.aborted)setDescription(d);}).catch(()=>{});};const observer=new IntersectionObserver(entries=>{if(entries.some(x=>x.isIntersecting))start();});if(ref.current)observer.observe(ref.current);return()=>{observer.disconnect();c.abort();};},[mod.fullName,mod.description]);
 return <div ref={ref} className="mod-description"><p>{description.text}</p>{description.translated&&<small>Tłumaczenie opisu autora</small>}</div>;
}
function App(){
 const [page,setPage]=useState('Pulpit'),[query,setQuery]=useState(''),[term,setTerm]=useState(''),[source]=useState('all'),[cat,setCat]=useState('Wszystkie'),[sort,setSort]=useState('updated'),[number,setNumber]=useState(1),[refresh,setRefresh]=useState(0);
 const [items,setItems]=useState([]),[loading,setLoading]=useState(false),[more,setMore]=useState(false),[sourceErrors,setSourceErrors]=useState([]);
 const [links,setLinks]=useState(()=>savedLinks(localStorage.getItem('vice.links'))),[root,setRoot]=useState(localStorage.getItem('leonida.root')||''),[path,setPath]=useState(localStorage.getItem('leonida.root')||localStorage.getItem('vice.path')||''),[layout,setLayout]=useState(null);
 const [records,setRecords]=useState([]),[external,setExternal]=useState([]),[updates,setUpdates]=useState([]),[checking,setChecking]=useState(false),[scanning,setScanning]=useState(false);
 const [selected,setSelected]=useState(null),[selectedAsset,setSelectedAsset]=useState(''),[selectedLayout,setSelectedLayout]=useState(''),[needRecipe,setNeedRecipe]=useState(false);
 const [busy,setBusy]=useState(false),[status,setStatus]=useState(''),[progress,setProgress]=useState(null),[jobs,setJobs]=useState([]),[notifications,setNotifications]=useState([]),[diagnosis,setDiagnosis]=useState(null),[backups,setBackups]=useState([]);
 const [preview,setPreview]=useState(null),[disk,setDisk]=useState(null),[compat,setCompat]=useState(null);
 const [profileData,setProfileData]=useState(()=>root?readProfiles(root):{profiles:[],backups:{}}),[profileName,setProfileName]=useState(''),[detected,setDetected]=useState([]);
 const [conflictReport,setConflictReport]=useState(null);
 const [configRecord,setConfigRecord]=useState(null);
 const [share,setShare]=useState(null),[shareText,setShareText]=useState(''),[sharePreview,setSharePreview]=useState(null);
 const [locations,setLocations]=useState(null),[locationBusy,setLocationBusy]=useState(false);
 const [portalProjects,setPortalProjects]=useState(null);
 const [duplicates,setDuplicates]=useState(null),[mapOpen,setMapOpen]=useState(false),[comparison,setComparison]=useState(null),[pasteLink,setPasteLink]=useState('');
 const [noticeHistory,setNoticeHistory]=useState(()=>load('leonida.noticeHistory',[]));
 const [theme,setTheme]=useState(localStorage.getItem('leonida.theme')||'leonida');
 const [alerts,setAlerts]=useState(()=>load('leonida.alerts',{updates:true,logs:true}));
 const [testSelected,setTestSelected]=useState([]),[testSession,setTestSession]=useState({});
 const [isolation,setIsolation]=useState(null);
 useEffect(()=>{document.documentElement.dataset.theme=theme;localStorage.setItem('leonida.theme',theme);},[theme]);
 useEffect(()=>{if(!root){setTestSession({});return;}setTestSession(load('leonida.test.'+root,{}));setIsolation(load('leonida.isolation.'+root,null));setTestSelected([]);},[root]);
 function saveTest(data){localStorage.setItem('leonida.test.'+root,JSON.stringify(data));setTestSession({...data});}
 function saveIsolation(next){
  if(next)localStorage.setItem('leonida.isolation.'+root,JSON.stringify(next));
  else localStorage.removeItem('leonida.isolation.'+root);
  setIsolation(next);
 }
 async function setIsolationRound(next){
  // Save each backup immediately so an interrupted test can be restored.
  const data={...load('leonida.test.'+root,{})};
  for(const [id,item] of Object.entries(data)){
   await invoke('enable_mod',{backupId:item.backup});delete data[id];saveTest(data);
  }
  saveIsolation({...next,ready:false});
  for(const id of next.disabled){
   const record=recordsRef.current.find(r=>r.id===id);
   if(!record)throw Error('Mod nie jest już aktywny: '+id);
   const result=await invoke('disable_mod',{installId:id});
   const backup=String(result).match(/Kopia: ([0-9a-f-]{36})/i)?.[1];
   if(!backup)throw Error('Nie rozpoznano kopii.');
   data[id]={backup,name:record.source?.repository||id};saveTest(data);
  }
  saveIsolation({...next,ready:true});
 }
 async function startIsolation(){await perform(async()=>{
  if(Object.keys(testSession).length)throw Error('Najpierw przywróć mody z poprzedniego testu.');
  const ids=testSelected.length>=2?testSelected:recordsRef.current.map(r=>r.id);
  if(ids.length<2)throw Error('Potrzeba co najmniej dwóch aktywnych modów.');
  try{await setIsolationRound(isolationRound(ids));}finally{await refreshRecords();}
 });}
 async function answerIsolation(crashed){await perform(async()=>{
  if(!isolation?.ready)return;
  try{await setIsolationRound(isolationAnswer(isolation,crashed));}finally{await refreshRecords();}
 });}
 async function stopIsolation(){await restoreTest();if(!Object.keys(load('leonida.test.'+root,{})).length)saveIsolation(null);}
 async function startTest(){await perform(async()=>{
  const data={...testSession};
  try{for(const id of testSelected){const record=recordsRef.current.find(r=>r.id===id);if(!record||data[id])continue;
   const result=await invoke('disable_mod',{installId:id});
   const backup=String(result).match(/Kopia: ([0-9a-f-]{36})/i)?.[1];
   if(!backup)throw Error('Nie rozpoznano kopii zapasowej.');
   data[id]={backup,name:record.source?.repository||id};saveTest(data);
  }setTestSelected([]);notify('success','Wybrane mody wyłączone do testu.');}
  finally{await refreshRecords();}
 });}
 async function restoreTest(){await perform(async()=>{
  const data={...testSession};
  try{for(const [id,item] of Object.entries(data)){await invoke('enable_mod',{backupId:item.backup});delete data[id];saveTest(data);}notify('success','Przywrócono mody z testu.');}
  finally{await refreshRecords();}
 });}
 function saveAlerts(next){setAlerts(next);localStorage.setItem('leonida.alerts',JSON.stringify(next));}
 const [recipes,setRecipes]=useState(()=>load('leonida.recipes',{}));
 const lock=useRef(false),checkLock=useRef(false),recordsRef=useRef(records),rootRef=useRef(root),logSeen=useRef('');recordsRef.current=records;rootRef.current=root;
 useEffect(()=>{setProfileData(root?readProfiles(root):{profiles:[],backups:{}});},[root]);
 useEffect(()=>{if(!native()||root)return;let cancelled=false;invoke('detect_vodka').then(paths=>{if(!cancelled)setDetected(paths);}).catch(()=>{});return()=>{cancelled=true;};},[root]);
 function saveProfiles(data){writeProfiles(root,data);setProfileData({...data,profiles:[...data.profiles],backups:{...data.backups}});}
 function shareProfile(profile){
  try{setShareText(exportProfile(profile,records));setSharePreview(null);setShare('export');}
  catch(e){notify('error','Nie można wyeksportować profilu.',friendly(e));}
 }
 function previewProfile(){
  try{setSharePreview(importPreview(shareText,records));}
  catch(e){setSharePreview(null);notify('error','Nieprawidłowy profil.',friendly(e));}
 }
 function saveImportedProfile(){
  if(!sharePreview||sharePreview.missing.length)return;
  try{
   const fresh=importPreview(shareText,records);
   if(fresh.missing.length)throw Error('Zmieniono zainstalowane mody. Sprawdź profil ponownie.');
   const profile=makeProfile(fresh.name,fresh.matches);
   saveProfiles({...profileData,profiles:[...profileData.profiles,profile]});
   setShare(null);notify('success','Zaimportowano profil. Możesz go teraz włączyć.');
  }catch(e){notify('error','Nie można zapisać profilu.',friendly(e));}
 }
 async function applyProfile(profile){await perform(async()=>{try{await switchProfile(profile,{records:await refreshRecords(),data:structuredClone(profileData),save:saveProfiles,invoke});notify('success','Profil został włączony.');}finally{await refreshRecords();}});}
 const activeUpdates=updates.filter(x=>x.status==='available');
 function notify(kind,text,details='',action=null){
  const notice={id:crypto.randomUUID(),kind,text,details,action,at:new Date().toISOString()};
  setNotifications(old=>[...old.filter(x=>x.text!==text),notice].slice(-4));
  setNoticeHistory(old=>{const next=[notice,...old].slice(0,100);localStorage.setItem('leonida.noticeHistory',JSON.stringify(next));return next;});
 }
 async function refreshRecords(){if(!native())return [];const all=await invoke('installed_records');const filtered=all.filter(x=>sameRoot(x.root,root));setRecords(filtered);return filtered;}
 async function perform(action){if(lock.current)return;lock.current=true;setBusy(true);try{return await action();}catch(e){notify('error','Nie udało się dokończyć operacji.',friendly(e),'diagnose');}finally{lock.current=false;setBusy(false);setProgress(null);}}
 useEffect(()=>{if(!native()||!root)return;let disposed=false;invoke('vodka_layout',{path:root}).then(x=>{if(!disposed)setLayout(x);}).catch(()=>{if(!disposed)setLayout(null);});refreshRecords().catch(e=>{if(!disposed)notify('error','Nie można odczytać zainstalowanych modów.',friendly(e));});return()=>{disposed=true;};},[root]);
 useEffect(()=>{
  if(!query.trim()){setTerm('');setNumber(1);return;}
  if(query.includes('/')||query.trim().length<2)return;
  const timer=setTimeout(()=>{setTerm(query.trim());setNumber(1);},450);
  return()=>clearTimeout(timer);
 },[query]);
 useEffect(()=>{const c=new AbortController();setLoading(true);setSourceErrors([]);catalog(term,number,sort,source,c.signal,links,{discover:native()?url=>invoke('discover_portal',{url}):null}).then(data=>{if(!c.signal.aborted){setItems(data.items);setMore(data.more);setSourceErrors(data.errors);}}).catch(e=>{if(!c.signal.aborted){setItems([]);setSourceErrors([friendly(e)]);}}).finally(()=>{if(!c.signal.aborted)setLoading(false);});return()=>c.abort();},[term,source,number,sort,links,refresh]);
 useEffect(()=>{let off,disposed=false;if(native())listen('download-progress',e=>setProgress(e.payload)).then(fn=>{if(disposed)fn();else off=fn;});return()=>{disposed=true;off?.();};},[]);
 async function checkInstalled(signal){if(checkLock.current||!recordsRef.current.length)return;checkLock.current=true;const checkedRoot=root;setChecking(true);try{const result=await installedUpdates(recordsRef.current,signal);if(signal?.aborted||rootRef.current!==checkedRoot)return;setUpdates(result);if(!result.some(x=>x.status==='available'))setStatus(result.some(x=>['error','unknown','review'].includes(x.status))?'Sprawdzono wersje. Część modów wymaga sprawdzenia źródła.':'Wszystkie rozpoznane mody są aktualne.');}catch(e){if(!signal?.aborted)notify('error','Nie udało się sprawdzić aktualizacji.',friendly(e));}finally{checkLock.current=false;setChecking(false);}}
 useEffect(()=>{if(!records.length)return;const c=new AbortController();checkInstalled(c.signal);const timer=setInterval(()=>checkInstalled(c.signal),3600000);return()=>{c.abort();clearInterval(timer);};},[root,records.length]);
 useEffect(()=>{if(!native()||!layout)return;let disposed=false;const scan=async()=>{if(lock.current)return;try{const logs=await invoke('analyze_logs',{gamePath:root});const findings=logs.flatMap(x=>x.findings.map(f=>({...f,file:x.file})));const signature=JSON.stringify(findings);if(alerts.logs&&!disposed&&findings.length&&signature!==logSeen.current){logSeen.current=signature;notify('error','Logi modów zgłaszają problem.','Otwórz diagnostykę, aby sprawdzić zależności i konflikty.','diagnose');}}catch{}};scan();const timer=setInterval(scan,60000);return()=>{disposed=true;clearInterval(timer);};},[root,layout,alerts.logs]);
 async function inspectMod(mod){setSelected({...mod,loading:true});setSelectedAsset('');setSelectedLayout('');setNeedRecipe(false);try{const latest=await newestRelease(mod,null,request,true);setSelected({...mod,release:latest,loading:false});}catch(e){setSelected({...mod,loading:false,error:friendly(e)});}}
 async function configurationFor(mod,release,choice){
  const framework=Object.values(frameworks).find(f=>f.repository.toLowerCase()===mod.fullName.toLowerCase());
  if(framework)return {schema:1,layout:framework.layout,requires:[]};
  if(choice)return choiceRecipe(choice);
  const explicit=await readRecipe(mod.fullName,release.tag_name);
  if(explicit)return explicit;
  const saved=recipes[mod.fullName.toLowerCase()];if(saved)return recipe(saved);
  const existing=recordsRef.current.find(r=>r.source?.repository?.toLowerCase()===mod.fullName.toLowerCase());
  if(existing?.source?.layout)return choiceRecipe(existing.source.layout);
  if(existing?.files?.every(f=>/^(mods|plugins|scripts)\//.test(f.path)))return {schema:1,layout:'archive',requires:[]};
  return null;
 }
 async function executeInstall(mod,release,configuration,asset,updateId){
  const current=await refreshRecords();
  const externalFrameworks=await invoke('existing_frameworks',{path:root});
  const detected=externalFrameworks.map(x=>({external:true,luau:x.luau,source:{repository:x.repository,tag:x.version||'unknown'}}));
  const plan=await installPlan({mod,release,configuration,selectedAsset:asset,installed:[...current,...detected]});
  const id=crypto.randomUUID();setJobs(old=>[{id,name:mod.name,status:'running'},...old]);
  try{
   await runInstallPlan(plan.map(x=>({...x,root})),{invoke,records:current,updateId,onProgress:setStatus,onPreview:(name,files)=>new Promise(resolve=>setPreview({name,files,resolve}))});
   if(!configuration.layout.startsWith('framework-')){const next={...recipes,[mod.fullName.toLowerCase()]:configuration};localStorage.setItem('leonida.recipes',JSON.stringify(next));setRecipes(next);}
   await refreshRecords();setExternal([]);setUpdates(old=>old.filter(x=>x.id!==updateId));
   setJobs(old=>old.map(x=>x.id===id?{...x,status:'done'}:x));notify('success',updateId?'Mod został zaktualizowany.':'Mod i wymagane zależności są zainstalowane.');
  }catch(e){setJobs(old=>old.map(x=>x.id===id?{...x,status:'error',error:friendly(e)}:x));throw e;}
 }
 async function quickInstall(mod){
  if(!layout){notify('error','Najpierw wybierz folder VODKA w ustawieniach.');setPage('Ustawienia');return;}
  await perform(async()=>{
   const release=await newestRelease(mod,null,request,true);if(!release)throw Error('Brak stabilnego wydania.');
   const config=await configurationFor(mod,release);
   if(!config||playerAssets(release,mod.fullName).length!==1){await inspectMod(mod);setNeedRecipe(!config);return;}
   await executeInstall(mod,release,config,null,null);
  });
 }
 async function installSelected(){
  if(!layout){notify('error','Najpierw wybierz folder VODKA w ustawieniach.');setSelected(null);setPage('Ustawienia');return;}
  if(!selected?.release||selected.source!=='GitHub')return;
  await perform(async()=>{
   const config=await configurationFor(selected,selected.release,selectedLayout);
   if(!config){setNeedRecipe(true);return;}
   const asset=playerAssets(selected.release,selected.fullName).find(x=>x.name===selectedAsset);
   await executeInstall(selected,selected.release,config,asset,selected.installId||null);setSelected(null);
  });
 }
 async function updateOne(update){
  const record=recordsRef.current.find(x=>x.id===update.id);if(!record||!sameRoot(record.root,root))throw Error('Mod nie jest już zainstalowany w wybranym folderze.');
  const mod={name:record.source.repository.split('/')[1],fullName:record.source.repository,source:'GitHub'};
  const release=await newestRelease(mod,null,request,true);
  if(!release||release.tag_name!==update.latest)throw Error('Wydanie zmieniło się od sprawdzenia. Sprawdź aktualizacje ponownie.');
  const config=await configurationFor(mod,release);
  if(!config)throw Error('Wybierz loader tego moda w jego szczegółach przed aktualizacją.');
  const asset=playerAssets(release,mod.fullName).find(a=>a.name===record.source.asset);
  await executeInstall(mod,release,config,asset,record.id);
 }
 async function updateAll(){await perform(async()=>{let done=0;const failures=[];for(const update of activeUpdates){try{await updateOne(update);done++;}catch(e){failures.push((update.repository||update.id)+': '+friendly(e));}}setStatus('Zaktualizowano '+done+' z '+activeUpdates.length+' modów.');if(failures.length)notify('error','Część aktualizacji wymaga uwagi.',failures.join('\n'),'diagnose');});}
 async function testConflicts(){await perform(async()=>{
  setStatus('Sprawdzanie konfliktów…');
  const current=await refreshRecords();
  const checks=await Promise.allSettled([
   invoke('existing_frameworks',{path:root}),invoke('scan_runtime_conflicts',{gamePath:root}),
   invoke('scan_ownership_conflicts',{gamePath:root}),invoke('verify_installations',{gamePath:root}),
   invoke('analyze_logs',{gamePath:root})
  ]);
  const keys=['external','runtime','ownership','integrity','logs'],data={},errors=[];
  checks.forEach((c,i)=>{if(c.status==='fulfilled')data[keys[i]]=c.value;else errors.push(keys[i]+': '+friendly(c.reason));});
  setConflictReport({...buildConflictReport(current,recipes,data),errors});
 });}
 async function findDuplicates(){await perform(async()=>{setStatus('Porównywanie plików…');setDuplicates(await invoke('scan_duplicates',{path:root}));});}
 async function compareRelease(record,update){await perform(async()=>{
  const repo=record.source?.repository;if(!repo)throw Error('Brak źródła moda.');
  const latest=await newestRelease({source:'GitHub',fullName:repo},null,request,true);
  if(!latest){setComparison({current:record.source.tag,latest:'Nieznana',message:'Brak stabilnego wydania.'});return;}
  let previous=null;
  if(record.source.tag!==latest.tag_name){try{previous=await request('https://api.github.com/repos/'+repo+'/releases/tags/'+encodeURIComponent(record.source.tag));}catch{}}
  setComparison({current:record.source.tag,latest:latest.tag_name,message:record.source.tag===latest.tag_name?'Zainstalowane jest najnowsze wydanie.':'Zmiany według opisów wydań autora.',notes:record.source.tag===latest.tag_name?(latest.body||''):'Zainstalowane wydanie\n'+(previous?.body||'Brak opisu')+'\n\nNajnowsze wydanie\n'+(latest.body||'Brak opisu')});
 });}
 async function installLink(e){e.preventDefault();await perform(async()=>{
  const raw=pasteLink.trim();let id=githubIdentity(raw);
  if(!id){
   let url;try{url=new URL(raw);}catch{throw Error('Wklej link HTTPS do GitHub lub strony moda GTA6 Mods.');}
   if(!native()||url.protocol!=='https:'||!['gta6-mods.fr','www.gta6-mods.fr'].includes(url.hostname)||url.username||url.password||url.port)throw Error('Nieobsługiwany link do moda.');
   const matches=await invoke('discover_portal',{url:raw});
   const ids=[...new Set(matches.map(x=>githubIdentity(x.url)).filter(Boolean))];
   if(!ids.length)throw Error('Na stronie nie znaleziono odnośnika do projektu GitHub.');
   if(ids.length>1){setPortalProjects(ids);return;}
   id=ids[0];
  }
  const data=await request('https://api.github.com/repos/'+id);
  await inspectMod({...normalize(data),source:'GitHub'});setPasteLink('');
 });}
 async function launch(){await perform(async()=>{await invoke('launch_vodka',{path:root});notify('success','Uruchomiono launcher.');});}
 async function showDisk(){await perform(async()=>{setDisk(await invoke('disk_usage',{path:root}));});}
 async function checkCompatibility(){await perform(async()=>{
  const current=await refreshRecords();
  const [external,conflicts,owners,integrity]=await Promise.all([
   invoke('existing_frameworks',{path:root}),invoke('scan_runtime_conflicts',{gamePath:root}),
   invoke('scan_ownership_conflicts',{gamePath:root}),invoke('verify_installations',{gamePath:root})
  ]);
  const rows=checkRequirements(current,recipes,external);
  for(const c of conflicts)rows.push({name:'Loadery',status:'warning',message:c.message,paths:c.paths});
  for(const o of owners)rows.push({name:'Wspólne pliki',status:'warning',message:o.path});
  for(const i of integrity)if(i.missing.length||i.changed.length)rows.push({name:'Pliki moda',status:'warning',message:'Brakujące: '+i.missing.length+', zmienione: '+i.changed.length});
  setCompat(rows);
 });}
 const formatBytes=n=>{if(n<1024)return n+' B';const units=['KB','MB','GB','TB'];let v=n/1024,i=0;while(v>=1024&&i<units.length-1){v/=1024;i++;}return v.toFixed(1)+' '+units[i];};
 async function showLocations(){
  if(!root)return;
  setLocationBusy(true);
  try{setLocations(await invoke('inspect_locations',{path:root}));}
  catch(e){notify('error','Nie udało się sprawdzić folderów.',friendly(e));}
  finally{setLocationBusy(false);}
 }
 async function openLocation(location){
  try{await invoke('open_location',{path:root,location});}
  catch(e){notify('error','Nie można otworzyć folderu.',friendly(e));}
 }
 async function diagnose(){await perform(async()=>{setStatus('Sprawdzanie logów i zależności…');const result=await Promise.all([invoke('analyze_logs',{gamePath:root}),invoke('scan_dependencies',{gamePath:root}),invoke('scan_runtime_conflicts',{gamePath:root}),invoke('scan_ownership_conflicts',{gamePath:root}),invoke('verify_installations',{gamePath:root})]);setDiagnosis({integrity:result[4],logs:result[0],dependencies:result[1],conflicts:[...result[2],...result[3].map(x=>({message:'Wspólne pliki kilku modów',paths:[x.path]}))]});});}
 async function fixDependencies(){await perform(async()=>{
  const current=await refreshRecords();const steps=new Map();
  const integrity=await invoke('verify_installations',{gamePath:root});
  for(const report of integrity.filter(x=>x.missing.length)){
   const record=current.find(x=>x.id===report.id);if(!record?.source)continue;
   const mod={fullName:record.source.repository,name:record.source.repository.split('/')[1],source:'GitHub'};
   const release=await request('https://api.github.com/repos/'+mod.fullName+'/releases/tags/'+encodeURIComponent(record.source.tag));
   const configuration=await configurationFor(mod,release);if(!configuration)continue;
   const asset=playerAssets(release,mod.fullName).find(x=>x.name===record.source.asset);if(!asset)throw Error('Nie znaleziono oryginalnej paczki do naprawy: '+mod.name);
   steps.set(mod.fullName,{name:mod.name,repository:mod.fullName,tag:record.source.tag,asset,layout:configuration.layout,repairId:record.id});
  }

  for(const record of current){const repository=record.source?.repository;if(!repository)continue;const config=recipes[repository.toLowerCase()];if(!config?.requires?.length)continue;const plan=await installPlan({mod:{name:repository,fullName:repository},release:{tag_name:record.source.tag},selectedAsset:{},configuration:recipe(config),installed:current});for(const step of plan.filter(x=>x.dependency))steps.set(step.repository,step);}
  if(!steps.size){notify('info','Nie wykryto brakujących zależności możliwych do automatycznej instalacji.','Sprawdź wskazówki w logach. Nie zmieniono plików.');return;}
  await runInstallPlan([...steps.values()].map(x=>({...x,root})),{invoke,records:current,onProgress:setStatus});await refreshRecords();notify('success','Naprawiono rozpoznane braki. Uruchom grę ponownie i sprawdź logi.');
 });}
 const change=next=>{setPage(next);setSelected(null);};
 const visibleItems=items.filter(x=>cat==='Wszystkie'||category(x)===cat);
 const scanExisting=()=>perform(async()=>{setScanning(true);try{await refreshRecords();const rows=await invoke('scan_existing_mods',{path:root});setExternal(rows);setStatus('Wykryto '+rows.length+' modów dodanych poza menedżerem.');}finally{setScanning(false);}});
 return <div className="shell"><Sidebar page={page} change={change} queued={jobs.filter(x=>x.status==='running').length} path={layout?.root} version={version}/><main>
  <header><span>Biblioteka / <strong>{pageTitle(page)}</strong></span><div className="header-right"><span className="pill"><i/> GTA VI</span><button className="primary" disabled={busy||!layout} onClick={launch}>▶ Uruchom {layout?.launcher||'VODKA'}</button><span className="profile-dot">L</span></div></header>
  <div className="notifications" aria-live="polite">{alerts.updates&&activeUpdates.length>0&&<div className="notice update-notice"><Icon name="refresh"/><div><strong>{activeUpdates.length===1?'Dostępna aktualizacja moda':`Dostępne aktualizacje: ${activeUpdates.length}`}</strong><p>Nowe wersje są gotowe do pobrania.</p></div><button className="primary" disabled={busy} onClick={updateAll}>Aktualizuj wszystkie</button></div>}{notifications.map(n=><div key={n.id} className={'notice '+n.kind} role={n.kind==='error'?'alert':undefined}><span className="notice-icon">{n.kind==='error'?'!':'✓'}</span><div><strong>{n.text}</strong>{n.details&&<details><summary>Szczegóły</summary><pre>{n.details}</pre></details>}</div>{n.action==='diagnose'&&root&&<button disabled={busy} onClick={diagnose}>Diagnozuj / napraw</button>}<button className="icon-button" aria-label="Zamknij powiadomienie" onClick={()=>setNotifications(old=>old.filter(x=>x.id!==n.id))}>×</button></div>)}</div>
  <LauncherUpdater idle={!busy&&!checking} visible={page==='Ustawienia'}/>
  {busy&&<section className="operation" role="status"><span className="spinner"/><div><strong>{status||'Przygotowywanie…'}</strong>{progress&&<progress max={progress.total||undefined} value={progress.total?progress.received:undefined}/>}</div></section>}
  {page==='Archiwa RPF'&&<><RpfBrowser/><React.Suspense fallback={<p>Ładowanie podglądu…</p>}><MediaViewer perform={perform} busy={busy}/></React.Suspense></>}
  {page==='Migracja'&&<Migration/>}
  {page==='Pulpit'&&<Dashboard records={records} updates={updates} root={root} go={change} launch={launch} busy={busy} noticeCount={notifications.length+(alerts.updates?activeUpdates.length:0)}/>}
  {page==='Test modów'&&<div className="actions"><button disabled={busy||!layout} onClick={testConflicts}>Skanuj konflikty</button></div>}
  {page==='Test modów'&&<section className="panel settings-panel"><h2>Wykryj wadliwy mod</h2>
   <p>Testuj połowy zestawu. Po każdej próbie odpowiedz, czy gra się zawiesiła. Zamknij grę przed zmianą zestawu.</p>
   {!isolation?<button disabled={busy||!layout||records.length<2||Object.keys(testSession).length>0} onClick={startIsolation}>Rozpocznij test połówek</button>:<>
    {isolation.suspect?<p>Podejrzany mod · {records.find(r=>r.id===isolation.suspect)?.source?.repository||isolation.suspect}. Potwierdź wynik, testując go osobno.</p>:
     <><p>Pozostało kandydatów · {isolation.candidates.length}</p><div className="actions">
      <button disabled={busy||!isolation.ready} onClick={launch}>Uruchom VODKA</button>
      <button disabled={busy||!isolation.ready} onClick={()=>answerIsolation(true)}>Gra się zawiesiła</button>
      <button disabled={busy||!isolation.ready} onClick={()=>answerIsolation(false)}>Gra działa</button></div></>}
    <button disabled={busy} onClick={stopIsolation}>Zakończ i przywróć mody</button></>}
  </section>}
  {page==='Test modów'&&<TestMods records={records} session={testSession} selected={testSelected} setSelected={setTestSelected} busy={busy||!layout} start={startTest} restore={restoreTest} launch={launch}/>}
  {page==='Powiadomienia'&&<><div className="page-heading"><div><span className="eyebrow">CENTRUM ZDARZEŃ</span><h1>Powiadomienia</h1><p>Aktualizacje i komunikaty wymagające uwagi.</p></div></div>
   {activeUpdates.length>0&&<section className="panel settings-panel"><h2>Dostępne aktualizacje · {activeUpdates.length}</h2><button className="primary" disabled={busy} onClick={updateAll}>Aktualizuj wszystkie</button></section>}
   {notifications.map(n=><article className="installed-row" key={n.id}><div className="installed-info"><strong>{n.text}</strong><p>{n.details}</p></div><button onClick={()=>setNotifications(old=>old.filter(x=>x.id!==n.id))}>Usuń</button></article>)}
   {!notifications.length&&!activeUpdates.length&&<div className="empty"><h2>Brak nowych powiadomień.</h2></div>}
   {noticeHistory.length>0&&<section className="panel settings-panel"><h2>Historia</h2>{noticeHistory.map(n=><div className="diagnostic-finding" key={n.id}><strong>{n.text}</strong><small> · {new Date(n.at).toLocaleString('pl-PL')}</small>{n.details&&<p>{n.details}</p>}</div>)}<button onClick={()=>{localStorage.removeItem('leonida.noticeHistory');setNoticeHistory([]);}}>Wyczyść historię</button></section>}</>}
  {page==='Odkrywaj'&&<>
   <form className="searchbar" onSubmit={installLink}><input aria-label="Link do moda" placeholder="Wklej link GitHub lub GTA6 Mods…" value={pasteLink} onChange={e=>setPasteLink(e.target.value)}/><button className="primary" disabled={busy||!pasteLink.trim()}>Otwórz instalację</button></form>
   <section className="hero"><div className="hero-copy"><span className="eyebrow">TWOJA LEONIDA. TWOJE ZASADY.</span><h1>Odkrywaj mody GTA VI</h1><p>Przeglądaj projekty, sprawdzaj wymagania<br/>i instaluj w VODKA.</p><span className="hero-tag"><i/> Wspólny katalog modów</span></div><div className="hero-art" aria-hidden="true"><div className="sun"/><div className="coast"/><div className="palm palm-one"/><div className="palm palm-two"/><span>LEONIDA</span></div></section>
   <form className="searchbar" onSubmit={async e=>{e.preventDefault();const id=githubIdentity(query);if(id){await perform(async()=>{const data=await request('https://api.github.com/repos/'+id);inspectMod({...normalize(data),source:'GitHub'});});return;}clearCatalogCache();setTerm(query.trim());setNumber(1);setRefresh(x=>x+1);}}><Icon name="compass"/><input aria-label="Szukaj modów" placeholder="Szukaj moda lub wklej link do GitHub…" value={query} onChange={e=>setQuery(e.target.value)}/><button className="primary">Szukaj</button></form>
   <div className="filterbar"><div className="category-tabs">{categories.map(c=><button key={c} className={cat===c?'selected':''} onClick={()=>setCat(c)}>{c==='Wszystkie'?'Wszystkie mody':c}</button>)}</div><details className="filters"><summary>Filtry</summary><div><label>Sortowanie<select value={sort} onChange={e=>{setSort(e.target.value);setNumber(1);}}><option value="updated">Ostatnio aktualizowane</option><option value="stars">Popularne</option></select></label></div></details></div>
   <div className="sectionhead"><h2>{term?'Wyniki wyszukiwania':'Odkryj coś nowego'}</h2><small>{loading?'Pobieranie…':`${visibleItems.length} modów na stronie`}</small></div>
   {sourceErrors.length>0&&<details className="source-status"><summary>Nie wszystkie źródła odpowiedziały ({sourceErrors.length})</summary>{sourceErrors.map((x,i)=><p key={i}>{x}</p>)}<button onClick={()=>setRefresh(x=>x+1)}>Spróbuj ponownie</button></details>}
   {loading?<div className="cards" aria-label="Ładowanie modów">{[1,2,3,4,5,6].map(x=><div className="mod skeleton" key={x}><div className="art"/><div/><div/></div>)}</div>:<div className="cards">{visibleItems.map(m=><article className="mod" key={m.id}><button className={'art category-'+categories.indexOf(category(m))} aria-label={'Szczegóły: '+m.name} onClick={()=>inspectMod(m)}><CardThumbnail mod={m}/><span className="art-category">{category(m)}</span><span className="art-symbol">{({'Loadery i narzędzia':'⌘',Pojazdy:'◇',Ekonomia:'$',Rozgrywka:'✦',Interfejs:'▣',Inne:'◈'})[category(m)]}</span><span className="art-word">{m.name.slice(0,22)}</span></button><div className="mod-body"><div className="mod-meta"><small>{m.owner}</small>{m.version&&<span className="version">{m.version}</span>}</div><h3><button className="text-button" onClick={()=>inspectMod(m)}>{m.name}</button></h3><Description mod={m}/><ModStats mod={m}/><div className="mod-footer"><small>{m.version?'Wersja '+m.version:'Wersja nieznana'}</small><button className="install-button" disabled={busy||!m.release||m.source!=='GitHub'} onClick={()=>quickInstall(m)}>{m.source!=='GitHub'?'Szczegóły':m.release?'Zainstaluj':'Brak paczki'}</button>{m.source!=='GitHub'&&<button className="text-button" onClick={()=>inspectMod(m)}>Otwórz</button>}</div></div></article>)}</div>}
   {!loading&&!visibleItems.length&&<div className="empty"><Icon name="compass"/><h2>Poszukajmy czegoś innego.</h2><p>Spróbuj innej nazwy albo wklej link do projektu.</p></div>}
   <div className="pagination"><button disabled={number===1||loading} onClick={()=>setNumber(x=>x-1)}>← Poprzednia</button><small>Strona {number}</small><button disabled={!more||loading} onClick={()=>setNumber(x=>x+1)}>Następna →</button></div>
  </>}
  {page==='Zainstalowane'&&<><div className="page-heading"><div><span className="eyebrow">TWOJA BIBLIOTEKA</span><h1>Moje mody</h1><p>Wszystko, co dodaje coś do Twojej gry.</p></div><div className="actions"><button disabled={busy||!layout} onClick={checkCompatibility}>Sprawdź zgodność</button><button disabled={busy||!layout} onClick={testConflicts}>Test konfliktów</button><button disabled={busy||!layout} onClick={findDuplicates}>Wykryj duplikaty</button><button disabled={!records.length} onClick={()=>setMapOpen(true)}>Mapa zależności</button><button disabled={!layout||locationBusy} onClick={showLocations}>Foldery i zapisy</button><button disabled={busy||checking||!records.length} onClick={()=>checkInstalled()}>{checking?'Sprawdzanie…':'Sprawdź aktualizacje'}</button><button disabled={busy||!layout||scanning} onClick={scanExisting}>Wyszukaj zainstalowane mody</button></div></div>
   {!records.length&&!external.length&&<div className="empty"><Icon name="library"/><h2>Twoja kolekcja zaczyna się tutaj.</h2><p>Zainstaluj pierwszy mod lub przeskanuj folder VODKA.</p><button className="primary" onClick={()=>change('Odkrywaj')}>Odkrywaj mody</button></div>}
   <div className="installed-list">{records.map(r=>{const update=updates.find(x=>x.id===r.id);return <article className="installed-row" key={r.id}><div className="mod-icon"><Icon name="library"/></div><div className="installed-info"><h3>{r.source?.repository.split('/')[1]||r.label||'Mod bez nazwy'}</h3><small>{r.source?.tag||'Wersja nieznana'} · {r.files.length} plików</small>{update?.status==='available'&&<p className="update-label">Nowa wersja: {update.latest}</p>}{update&&['error','unknown','review'].includes(update.status)&&<p className="muted">{update.message||'Nie można ustalić wersji.'}</p>}</div>{update?.status==='available'&&<button className="primary" disabled={busy} onClick={()=>perform(()=>updateOne(update))}>Aktualizuj</button>}<details className="row-details"><summary>Więcej</summary><div><button disabled={busy||!r.source} onClick={()=>compareRelease(r,update)}>Porównaj wydania</button><button disabled={busy} onClick={()=>perform(async()=>{const text=await invoke('backup_mod',{installId:r.id});notify('success','Utworzono kopię zapasową.',text);})}>Utwórz kopię</button><button disabled={busy} onClick={()=>perform(async()=>{await invoke('disable_mod',{installId:r.id});await refreshRecords();notify('success','Mod wyłączony. Kopię zapasową zachowano.');})}>Wyłącz mod</button><button disabled={busy} onClick={()=>perform(async()=>{await invoke('disable_mod',{installId:r.id});await invoke('uninstall_disabled',{installId:r.id});await refreshRecords();notify('success','Mod odinstalowany. Kopię zapasową zachowano.');})}>Odinstaluj</button><button disabled={busy||!r.source} onClick={()=>inspectMod({name:r.source.repository.split('/')[1],fullName:r.source.repository,url:'https://github.com/'+r.source.repository,source:'GitHub',installId:r.id})}>Ustawienia instalacji</button><button disabled={busy} onClick={()=>setConfigRecord(r)}>Edytuj konfigurację</button><details><summary>Pliki</summary>{r.files.map(f=><div key={f.path}>{f.path}</div>)}</details></div></details></article>})}
   {external.map(r=><article className="installed-row" key={r.path}><div className="mod-icon external"><Icon name="library"/></div><div className="installed-info"><h3>{r.name}</h3><small>{r.kind} · Dodany ręcznie · Wersja nieznana</small></div><details className="row-details"><summary>Pliki</summary><div>{r.files.map(f=><div key={f}>{f}</div>)}<p>Do sprawdzania aktualizacji potrzebne są źródło i wersja tego moda. Pliki nie zostały zmienione.</p></div></details></article>)}</div>
   {status&&!busy&&<p role="status" className="muted">{status}</p>}
  </>}
  {page==='Profile'&&<><div className="page-heading"><div><span className="eyebrow">ZESTAWY MODÓW</span><h1>Profile</h1><p>Zapisz aktualny zestaw i przełączaj go przed uruchomieniem gry.</p></div></div>
   {!layout?<p>Najpierw wybierz folder VODKA w ustawieniach.</p>:<><section className="panel settings-panel"><h2>Zapisz zestaw</h2><p>Profil zawiera aktualnie włączone mody zarządzane przez Leonida. Zamknij grę przed przełączaniem.</p>
   <form className="path-form" onSubmit={e=>{e.preventDefault();try{const profile=makeProfile(profileName,records);saveProfiles({...profileData,profiles:[...profileData.profiles,profile]});setProfileName('');notify('success','Zapisano profil.');}catch(err){notify('error',friendly(err));}}}><input aria-label="Nazwa profilu" placeholder="Np. Realizm" maxLength={60} value={profileName} onChange={e=>setProfileName(e.target.value)}/><button className="primary" disabled={busy||!profileName.trim()}>Zapisz profil</button></form></section>
   {profileData.profiles.map(p=><article className="installed-row" key={p.id}><div className="installed-info"><h3>{p.name}</h3><small>{p.ids.length} modów</small></div><button className="primary" disabled={busy} onClick={()=>applyProfile(p)}>Włącz</button><button disabled={busy} onClick={()=>shareProfile(p)}>Udostępnij</button><button disabled={busy} onClick={()=>saveProfiles({...profileData,profiles:profileData.profiles.filter(x=>x.id!==p.id)})}>Usuń profil</button></article>)}
   <button disabled={busy} onClick={()=>{setShareText('');setSharePreview(null);setShare('import');}}>Importuj profil</button>
   <button disabled={busy||!records.length} onClick={()=>applyProfile({id:'empty',ids:[]})}>Wyłącz wszystkie zarządzane mody</button><SaveSnapshots perform={perform} notify={notify} busy={busy} profiles={profileData.profiles} onLink={(id,saveSnapshotId)=>saveProfiles({...profileData,profiles:profileData.profiles.map(p=>p.id===id?{...p,saveSnapshotId}:p)})}/></>}</>}
  {page==='Pobrane'&&<><LocalArchive root={root} perform={perform} setPreview={setPreview} refresh={refreshRecords} notify={notify} busy={busy}/><div className="page-heading"><div><span className="eyebrow">POBIERANIE I INSTALACJA</span><h1>Pobieranie</h1><p>Mod i jego zależności w jednej kolejce.</p></div></div>{!jobs.length?<div className="empty"><Icon name="download"/><h2>Wszystko gotowe.</h2><p>Tutaj zobaczysz postęp pobierania i instalacji.</p></div>:jobs.map(j=><article className="installed-row" key={j.id}><div className="mod-icon"><Icon name="download"/></div><div className="installed-info"><h3>{j.name}</h3><small>{({running:'Pobieranie / instalacja',done:'Zainstalowano',error:'Wymaga uwagi'})[j.status]}</small>{j.error&&<details><summary>Szczegóły błędu</summary><p>{j.error}</p></details>}</div>{j.status==='error'&&<button disabled={busy} onClick={diagnose}>Diagnozuj / napraw</button>}</article>)}</>}
  {page==='Ustawienia'&&<><div className="page-heading"><div><span className="eyebrow">PO SWOJEMU</span><h1>Ustawienia</h1><p>Wybierz VODKA. Resztą zajmie się menedżer.</p></div></div><section className="panel settings-panel"><h2>Wygląd</h2><div className="actions">{themes.map(([id,label])=><button key={id} className={theme===id?'primary':''} onClick={()=>setTheme(id)}>{label}</button>)}</div></section>
   <section className="panel settings-panel"><h2>Foldery i zapisy</h2><p>Sprawdź wykryte loadery oraz lokalizacje zapisów gry i modów.</p><button disabled={!layout||locationBusy} onClick={showLocations}>Sprawdź foldery</button></section><section className="panel settings-panel"><h2>Powiadomienia</h2><label className="test-choice"><input type="checkbox" checked={alerts.updates} onChange={e=>saveAlerts({...alerts,updates:e.target.checked})}/>Pasek nowych aktualizacji</label><label className="test-choice"><input type="checkbox" checked={alerts.logs} onChange={e=>saveAlerts({...alerts,logs:e.target.checked})}/>Automatyczne alerty z logów</label></section>
   <section className="panel settings-panel"><h2>Miejsce na dysku</h2><p>Rozmiar modów, kopii i pobranych paczek.</p><button disabled={busy||!layout} onClick={showDisk}>Sprawdź miejsce</button></section><section className="panel settings-panel"><h2>Folder launchera</h2><p>Wskaż folder VODKA lub LARP. Program sprawdzi pliki wykonywalne również w podfolderze <code>bin</code>.</p><form className="path-form" onSubmit={e=>{e.preventDefault();perform(async()=>{const result=await invoke('vodka_layout',{path});setRecords([]);setUpdates([]);setExternal([]);setRoot(result.root);setPath(result.root);setLayout(result);localStorage.setItem('leonida.root',result.root);notify('success','Folder launchera jest gotowy.',result.warning||'');});}}><input aria-label="Folder launchera" value={path} onChange={e=>setPath(e.target.value)} placeholder="D:\VODKA"/><button className="primary" disabled={busy||!path.trim()}>Zapisz folder</button></form>{!root&&detected.length>0&&<div><p>Znalezione foldery VODKA</p>{detected.map(p=><button key={p} disabled={busy} onClick={()=>perform(async()=>{const result=await invoke('vodka_layout',{path:p});setRoot(result.root);setPath(result.root);setLayout(result);localStorage.setItem('leonida.root',result.root);notify('success','Wybrano folder VODKA.');})}>{p}</button>)}</div>}{layout&&<div className="folder-map">{['mods','plugins','scripts'].map(key=><div key={key}><span>{key}</span><small>{({mods:'Mody natywne i ScriptHook',plugins:'Wtyczki VISE',scripts:'Skrypty Luau'})[key]}</small></div>)}</div>}</section>
   <AppLog perform={perform} busy={busy} notify={notify}/><PluginOrder root={root} perform={perform} busy={busy} notify={notify}/><details className="advanced panel"><summary>Opcje zaawansowane</summary><section><h3>Kopie zapasowe</h3><button disabled={busy} onClick={()=>perform(async()=>setBackups(await invoke('list_backups')))}>Pokaż kopie</button>{backups.map(id=><div className="backup-row" key={id}><small>{id}</small><button disabled={busy} onClick={()=>perform(async()=>{await invoke('verify_backup',{backupId:id});notify('success','Kopia zapasowa jest poprawna.');})}>Sprawdź</button><button disabled={busy} onClick={()=>perform(async()=>{await invoke('enable_mod',{backupId:id});await refreshRecords();notify('success','Mod został włączony z kopii.');})}>Włącz z kopii</button><button disabled={busy} onClick={()=>perform(async()=>{await invoke('restore_version',{backupId:id});await refreshRecords();notify('success','Przywrócono poprzednią wersję.');})}>Przywróć wersję</button></div>)}</section><section><h3>Źródła i opisy</h3><p>Wszystkie obsługiwane źródła są przeszukiwane automatycznie. Wyniki są scalane w jeden katalog, z usuwaniem powtórzeń. Dostępność wyników zależy od publicznych API i zawartości stron.</p><p>Angielskie opisy autorów są tłumaczone przez MyMemory i zapamiętywane lokalnie. Usługa ma limit dzienny; gdy jest niedostępna, opis jest oznaczony jako niepełny.</p><p>Wybrany folder: {root||'nie wybrano'}<br/>Wersja aplikacji: {version}</p></section></details>
  </>}
  <footer className="app-footer"><span>Leonida Mod Manager</span><small>GTA VI · Mody w jednym miejscu</small></footer>
 </main>
 {conflictReport&&<Dialog title="Wynik testu konfliktów" close={()=>setConflictReport(null)}>
  <p>Sprawdzono pliki, loadery, wymagania i logi. Podejrzenia wymagają sprawdzenia w grze.</p>
  {conflictReport.findings.map((f,i)=><div className="diagnostic-finding" key={i}><strong>{f.kind==='conflict'?'Konflikt plików':f.kind==='warning'?'Ostrzeżenie':'Do sprawdzenia'}</strong><p>{f.message}</p>
   {f.ids.map(id=><small key={id}>{records.find(r=>r.id===id)?.source?.repository||id} · </small>)}
   {f.paths.length>0&&<details><summary>Ścieżki</summary>{f.paths.map(p=><p key={p}>{p}</p>)}</details>}
  </div>)}
  {!conflictReport.findings.length&&!conflictReport.errors.length&&<p>Nie wykryto rozpoznanych konfliktów.</p>}
  {conflictReport.unknownRequirements>0&&<p>Brak pełnych danych o wymaganiach: {conflictReport.unknownRequirements}.</p>}
  {conflictReport.errors.length>0&&<details><summary>Niepełny skan</summary>{conflictReport.errors.map(e=><p key={e}>{e}</p>)}</details>}
  {conflictReport.candidates.length>0&&<button className="primary full" onClick={()=>{setTestSelected(conflictReport.candidates);setConflictReport(null);setPage('Test modów');}}>Przejdź do testu podejrzanych modów</button>}
 </Dialog>}
 {configRecord&&<Dialog title="Konfiguracja moda" close={()=>setConfigRecord(null)}>
  <ConfigEditor record={configRecord} close={()=>setConfigRecord(null)} onDone={async()=>{await refreshRecords();notify('success','Zapisano konfigurację.');}}/>
 </Dialog>}
 {share&&<Dialog title={share==='export'?'Udostępnij profil':'Importuj profil'} close={()=>setShare(null)}>
  <p>{share==='export'?'Skopiuj tekst i przekaż go drugiej osobie. Profil zawiera nazwy projektów i wersje.':'Wklej tekst profilu Leonida. Sprawdzimy zgodność z zainstalowanymi modami.'}</p>
  <textarea className="translated-guide" aria-label="Dane profilu" rows={10} value={shareText} readOnly={share==='export'} onChange={e=>{setShareText(e.target.value);setSharePreview(null);}}/>
  {share==='export'?<button onClick={async()=>{try{await navigator.clipboard.writeText(shareText);notify('success','Skopiowano profil.');}catch{notify('info','Zaznacz tekst i skopiuj go ręcznie.');}}}>Kopiuj profil</button>:
   <><button disabled={!shareText.trim()} onClick={previewProfile}>Sprawdź profil</button>
    {sharePreview&&<div className="diagnostic-finding"><strong>{sharePreview.name}</strong><p>Zgodne mody · {sharePreview.matches.length}</p>
     {sharePreview.missing.map(m=><p key={m.repository}>{m.repository} · wymagane {m.tag} · {m.installedTag?'zainstalowano '+m.installedTag:'brak'}</p>)}
     {sharePreview.missing.length?<p>Zainstaluj brakujące wersje i sprawdź profil ponownie.</p>:<button className="primary" onClick={saveImportedProfile}>Zapisz profil</button>}
    </div>}
   </>}
 </Dialog>}
 {portalProjects&&<Dialog title="Wybierz projekt moda" close={()=>setPortalProjects(null)}>
  <p>Na stronie znaleziono kilka projektów GitHub. Wybierz właściwego autora i mod.</p>
  {portalProjects.map(id=><button key={id} onClick={()=>perform(async()=>{
   const data=await request('https://api.github.com/repos/'+id);
   setPortalProjects(null);setPasteLink('');await inspectMod({...normalize(data),source:'GitHub'});
  })}>{id}</button>)}
 </Dialog>}
 {locations&&<Dialog title="Foldery i zapisy" close={()=>setLocations(null)}>
  <p>Folder VODKA · <code>{locations.root}</code></p>
  <h3>Zależności</h3><p className="muted">Obecność plików nie potwierdza ich działania w grze.</p>
  {locations.frameworks.map(f=><div className="diagnostic-finding" key={f.name}>
   <strong>{f.name}{f.version?' · '+f.version:''} · {({found:'Znaleziono pliki',partial:'Niepełna instalacja',missing:'Nie znaleziono'})[f.status]}</strong>
   {f.expected.map(p=><p key={p}><code>{p}</code> {f.found.includes(p)?'✓':'—'}</p>)}
   {f.found.map(p=><button key={p} onClick={()=>openLocation(p.replace(/[\\/][^\\/]+$/,''))}>Otwórz folder</button>)}
  </div>)}
  <h3>Zapisy gry i modów</h3>
  <p className="muted">Foldery zapisów modów są wykrywane po nazwach i rozszerzeniach. Nie każdy mod zapisuje postęp lokalnie.</p>
  {locations.saves.length?locations.saves.map(s=><div className="diagnostic-finding" key={s.path}><strong>{s.kind}</strong><p><code>{s.path}</code></p><button onClick={()=>openLocation(s.path)}>Otwórz folder</button></div>):<p>Nie znaleziono folderów zapisów w sprawdzonych lokalizacjach.</p>}
  {locations.limited&&<p>Osiągnięto limit skanowania. Część folderów mogła zostać pominięta.</p>}
  <button disabled={locationBusy} onClick={showLocations}>Odśwież</button>
 </Dialog>}
 {duplicates&&<Dialog title="Duplikaty plików" close={()=>setDuplicates(null)}><p>Identyczna zawartość SHA-256 w folderach mods, plugins i scripts. Pliki nie są usuwane automatycznie.</p>{duplicates.length?duplicates.map(g=><div className="diagnostic-finding" key={g.hash}><strong>{formatBytes(g.bytes)} · {g.paths.length} kopie</strong>{g.paths.map(p=><p key={p}>{p}</p>)}</div>):<p>Nie znaleziono identycznych plików w sprawdzonym zakresie.</p>}</Dialog>}
 {mapOpen&&<Dialog title="Zależności modów" close={()=>setMapOpen(false)}><DependencyMap records={records} recipes={recipes}/></Dialog>}
 {comparison&&<Dialog title="Porównanie wydań" close={()=>setComparison(null)}><ReleaseComparison comparison={comparison}/></Dialog>}
 {disk&&<Dialog title="Miejsce na dysku" close={()=>setDisk(null)}><p>Łącznie: <strong>{formatBytes(disk.reduce((sum,x)=>sum+x.bytes,0))}</strong></p>{disk.map(x=><p key={x.name}>{x.name} · {formatBytes(x.bytes)}{!x.complete?' (pomiar niepełny)':''}</p>)}</Dialog>}
 {compat&&<Dialog title="Zgodność modów" close={()=>setCompat(null)}><p>Sprawdzono zapisane wymagania, loadery i pliki. Zgodność z wersją gry wymaga uruchomienia gry.</p>{compat.length?compat.map((x,i)=><div className="diagnostic-finding" key={i}><strong>{x.status==='ok'?'✓':x.status==='warning'?'⚠':'?'} {x.name}</strong><p>{x.message}</p>{x.paths?.map(p=><small key={p}>{p}</small>)}</div>):<p>Brak zarządzanych modów do sprawdzenia.</p>}</Dialog>}
 {preview&&<Dialog title={'Podgląd instalacji · '+preview.name} close={()=>{preview.resolve(false);setPreview(null);}}><p>Sprawdź pliki przed instalacją. Konflikty blokują zapis.</p><div className="preview-files">{preview.files.map(f=><p key={f.path}>{f.path} · {f.status==='new_file'?'Nowy plik':('Konflikt · '+f.status)}</p>)}</div><div className="actions"><button onClick={()=>{preview.resolve(false);setPreview(null);}}>Anuluj</button><button className="primary" disabled={preview.files.some(f=>f.status!=='new_file')} onClick={()=>{preview.resolve(true);setPreview(null);}}>Zainstaluj</button></div></Dialog>}
 {selected&&<Dialog title={selected.name} close={()=>{if(!busy)setSelected(null);}}><span className="pill">{selected.loading?'Sprawdzanie wersji…':selected.release?.tag_name||'Brak stabilnego wydania'}</span><Description mod={selected}/><ModInfo mod={selected}/><ModMedia mod={selected}/>{selected.error&&<p role="alert">{selected.error}</p>}{selected.source==='GitHub'&&selected.release&&<><label className="field-label">Paczka do instalacji<select value={selectedAsset} onChange={e=>setSelectedAsset(e.target.value)}><option value="">Wybierz automatycznie</option>{playerAssets(selected.release,selected.fullName).map(a=><option key={a.name} value={a.name}>{a.name}</option>)}</select></label>{needRecipe&&<div className="recipe-choice"><h3>Jakiego loadera wymaga ten mod?</h3><p>Autor nie dodał opisu instalacji. Wybierz na podstawie jego instrukcji — zapamiętamy to dla kolejnych wersji.</p><select aria-label="Układ instalacji" value={selectedLayout} onChange={e=>setSelectedLayout(e.target.value)}><option value="">Wybierz…</option><option value="native">VODKA — mod natywny bez dodatkowego loadera</option><option value="vicehook-plugin">ViceHook — wtyczka ASI (mods)</option><option value="vise-plugin">VISE — wtyczka ASI (plugins)</option><option value="vise-script">VISE — skrypt Luau (scripts)</option><option value="shvi-plugin">ScriptHook VI — wtyczka ASI</option><option value="archive">Paczka ma już foldery mods / plugins / scripts</option></select></div>}<p className="muted">Zamknij grę przed instalacją. Wymagane zależności zostaną pobrane razem z modem.</p><button className="primary full" disabled={busy||selected.loading||(needRecipe&&!selectedLayout)} onClick={installSelected}>{busy?'Przygotowywanie…':'Zainstaluj z zależnościami'}</button></>}{selected.source!=='GitHub'&&<p>Ten projekt jest dostępny w katalogu. Instalacja automatyczna wymaga paczki z oryginalnego wydania GitHub.</p>}<details className="mod-source"><summary>Szczegóły projektu</summary><p>{selected.url}</p>{selected.origins?.map(x=><p key={x}>{x}</p>)}<button onClick={()=>{try{const next=addLink(links,selected.url,selected.origin||'');localStorage.setItem('vice.links',JSON.stringify(next));setLinks(next);notify('success','Link zapisany w katalogu.');}catch(e){notify('error','Nie można zapisać linku.',friendly(e));}}}>Zapisz link</button></details></Dialog>}
 {diagnosis&&<Dialog title="Sprawdźmy, co się stało" close={()=>{if(!busy)setDiagnosis(null);}}><p>Wskazówki z logów pomagają znaleźć przyczynę. Nie każdy wpis oznacza awarię ani wskazuje winny mod.</p>{summarizeLogs(diagnosis.logs).map(g=><div className="diagnostic-finding" key={g.kind}><strong>{g.label} · {g.count}</strong><p>{g.example}</p><small>{g.files.join(', ')}</small></div>)}{diagnosis.integrity?.filter(x=>x.missing.length||x.changed.length).map(x=><div className="diagnostic-finding" key={x.id}><strong>Kontrola plików moda</strong><p>Brakujące pliki: {x.missing.length} · Zmienione pliki: {x.changed.length}</p><small>Zmienionych plików nie nadpisujemy automatycznie.</small></div>)}{diagnosis.conflicts.map((x,i)=><div className="diagnostic-finding" key={i}><strong>{x.message}</strong>{x.paths.map(p=><code key={p}>{p}</code>)}</div>)}{diagnosis.logs.filter(x=>x.findings.length).map(x=><section key={x.file}><h3>{x.file}</h3>{x.findings.slice(-8).map((f,i)=><div className="diagnostic-finding" key={i}><p>{f.suggestion}</p><details><summary>Wpis z logu</summary><pre>{f.line}</pre></details></div>)}</section>)}{!diagnosis.conflicts.length&&!diagnosis.logs.some(x=>x.findings.length)&&<p>Nie znaleziono rozpoznanych błędów w dostępnych logach.</p>}<button className="primary" disabled={busy} onClick={fixDependencies}>Napraw brakujące pliki i zależności</button><details><summary>Wykryte loadery</summary>{diagnosis.dependencies.map(x=><p key={x.name}>{x.name}: {x.status==='not_detected'?'nie znaleziono':`${x.files.length} plików`}</p>)}</details></Dialog>}
 </div>;
}
createRoot(document.getElementById('root')).render(<App/>);

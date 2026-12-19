import {test} from 'node:test';
import assert from 'node:assert/strict';
import {LauncherUpdates} from './src/launcher-update.mjs';
import {compareVersions,installedUpdates} from './src/releases.mjs';
import {latestRelease} from './src/metadata.mjs';
import {dedupe} from './src/identity.mjs';
import {choiceRecipe,recipe,installPlan} from './src/recipes.mjs';
import {runInstallPlan} from './src/install-jobs.mjs';
import {utf8Limit,polishDescription} from './src/descriptions.mjs';
const asset=(repo,tag,name)=>({name,size:100,browser_download_url:`https://github.com/${repo}/releases/download/${tag}/${name}`});
const release=(repo,tag,name)=>({tag_name:tag,assets:[asset(repo,tag,name)]});

test('wersje nie prowadzą do obniżenia wersji ani porównywania nieznanych tagów',()=>{
 assert.equal(compareVersions('v1.10.0','1.9'),1);
 assert.equal(compareVersions('1.0','v1.0.0'),0);
 assert.equal(compareVersions('nightly','1.9'),null);
 assert.equal(compareVersions('1.0','2.0'),-1);
});
test('najnowsze stabilne wydanie jest niezależne od kolejności odpowiedzi',()=>{
 const rows=[{tag_name:'v3',prerelease:true,published_at:'2026-03-01'},{tag_name:'v1',published_at:'2026-01-01'},{tag_name:'v2',published_at:'2026-02-01'}];
 assert.equal(latestRelease(rows).tag_name,'v2');
});
test('duplikaty zachowują źródła, ale różni autorzy pozostają osobno',()=>{
 const result=dedupe([{id:'saved:a/b',url:'https://github.com/A/B/releases',source:'Portal',origin:'https://vicemods.net/mods/b'},{id:'github:1',url:'https://github.com/a/b',source:'GitHub',name:'B'},{id:'github:2',url:'https://github.com/other/b',source:'GitHub',name:'B'}]);
 assert.equal(result.length,2);assert.equal(result[0].id,'github:1');assert.equal(result[0].origins.length,1);assert.equal(result[0].sources.length,2);
});
test('sprawdzenie zainstalowanych modów rozróżnia nowszą wersję i nieznane źródło',async()=>{
 const result=await installedUpdates([{id:'a',source:{repository:'test/a',tag:'v2'}},{id:'b',source:{repository:'test/b',tag:'v1'}},{id:'c'}],null,async url=>url.includes('test/a')?release('test/a','v1','a.zip'):release('test/b','v2','b.zip'));
 assert.equal(result[0].status,'newer_installed');assert.equal(result[1].status,'available');assert.equal(result[2].status,'unknown');
});
test('plan instaluje VISE przed skryptem i nie pobiera ponownie właściwej zależności',async()=>{
 const mod={name:'Tour',fullName:'author/tour'},r=release('author/tour','v1','Tour.zip');
 const config=choiceRecipe('vise-script');
 const fetcher=async()=>release('letilav0/VISE','v0.5.0','VISE-Runner-Bundle-0.5.0-windows-x64.zip');
 const plan=await installPlan({mod,release:r,configuration:config,fetcher});assert.equal(plan.length,2);assert.equal(plan[0].layout,'framework-vise');assert.equal(plan[1].layout,'vise-script');
 const skip=await installPlan({mod,release:r,configuration:config,installed:[{source:{repository:'letilav0/VISE',tag:'0.5.0'}}],fetcher:()=>{throw Error('Nie powinno pobierać');}});assert.equal(skip.length,1);
 assert.throws(()=>recipe({schema:1,layout:'vise-plugin',requires:[{framework:'unknown',minimum:'1.0'}]}));
});
test('instalacja zatrzymuje się przed modem, jeżeli zależność ma konflikt',async()=>{
 const calls=[];const id='11111111-1111-4111-8111-111111111111';
 const invoke=async(command,args)=>{calls.push(command);if(command==='download_asset')return `Zapisano C:\\downloads\\${id}.download`;if(command==='stage_zip'||command==='prepare_package')return {id};if(command==='preview_install')return [{path:'xinput1_4.dll',status:'conflict'}];throw Error('Nie powinno kopiować plików');};
 const plan=[{name:'VISE',asset:asset('letilav0/VISE','v1','vise.zip'),layout:'framework-vise',dependency:true},{name:'Tour',asset:asset('author/tour','v1','tour.zip'),layout:'vise-script'}];
 await assert.rejects(runInstallPlan(plan,{invoke}),/Konflikt/);
 assert.equal(calls.filter(x=>x==='download_asset').length,1);assert(!calls.includes('install_new_files'));
});
test('naprawa korzysta z osobnej operacji i nie uruchamia instalacji ponownie',async()=>{
 const calls=[];const id='11111111-1111-4111-8111-111111111111';
 const invoke=async command=>{calls.push(command);if(command==='download_asset')return `${id}.download`;if(command==='stage_zip'||command==='prepare_package')return {id};return 'OK';};
 await runInstallPlan([{name:'Tour',repairId:id,repository:'author/tour',tag:'v1',asset:asset('author/tour','v1','tour.zip'),layout:'native'}],{invoke});
 assert(calls.includes('repair_install'));assert(!calls.includes('apply_update'));assert(!calls.includes('install_new_files'));
});
test('launcher nie instaluje nic bez poprawnego skonfigurowania podpisanych wydań',async()=>{
 let checks=0;const c=new LauncherUpdates({info:async()=>({version:'1',configured:false}),check:async()=>{checks++;}});await c.scan();await c.install();assert.equal(checks,0);assert.equal(c.state.status,'unconfigured');
});
test('launcher blokuje równoległe operacje i zachowuje błąd weryfikacji',async()=>{
 let resolve;const waiting=new Promise(r=>resolve=r);let checks=0,downloads=0;
 const c=new LauncherUpdates({info:async()=>({version:'1',configured:true}),check:async()=>{checks++;await waiting;return {version:'2',close:async()=>{},downloadAndInstall:async()=>{downloads++;throw Error('Nieprawidłowy podpis');}};}});
 const first=c.scan();await c.scan();resolve();await first;await c.install();assert.equal(checks,1);assert.equal(downloads,1);assert.equal(c.state.status,'error');assert.match(c.state.message,/podpis/);
});
test('polskie opisy nie dzielą znaków UTF-8 i zachowują cache tłumaczenia',async()=>{
 assert(new TextEncoder().encode(utf8Limit('ż'.repeat(500))).length<=480);
 const data=new Map();const storage={getItem:k=>data.get(k),setItem:(k,v)=>data.set(k,v),get length(){return data.size;},key:i=>[...data.keys()][i],removeItem:k=>data.delete(k)};
 const mod={fullName:'test/description',description:'Adds fishing missions.'};let calls=0;
 const fetcher=async()=>{calls++;return {ok:true,json:async()=>({responseStatus:200,responseData:{translatedText:'Dodaje misje wędkarskie.'}})};};
 assert.equal((await polishDescription(mod,null,storage,fetcher)).text,'Dodaje misje wędkarskie.');await polishDescription(mod,null,storage,fetcher);assert.equal(calls,1);
});

test('zewnętrzny VISE z potwierdzoną wersją nie jest instalowany po raz drugi',async()=>{
 const plan=await installPlan({mod:{name:'Tour',fullName:'author/tour'},release:release('author/tour','v1','Tour.zip'),configuration:choiceRecipe('vise-script'),installed:[{external:true,luau:true,source:{repository:'letilav0/VISE',tag:'0.5.0'}}],fetcher:()=>{throw Error('Nie powinno pobierać');}});
 assert.equal(plan.length,1);
 await assert.rejects(installPlan({mod:{name:'Tour',fullName:'author/tour'},release:release('author/tour','v1','Tour.zip'),configuration:choiceRecipe('vise-script'),installed:[{external:true,luau:false,source:{repository:'letilav0/VISE',tag:'0.5.0'}}]}),/bez modułu Luau/);
});

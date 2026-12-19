const known = {
 'letilav0/vise':'Platforma modów do GTA VI. Obsługuje wtyczki oraz skrypty Luau i udostępnia menu zarządzania nimi.',
 'modpapi/scripthook-vi':'Loader i narzędzia dla modów GTA VI. Uruchamia zgodne wtyczki ASI korzystające z ScriptHook VI.',
 '0x000null/vicehook':'Loader dla GTA VI z obsługą wtyczek ASI, modów Lua i menu ViceMenu.',
};
export function summary(mod){return known[mod.fullName?.toLowerCase()]||mod.description_pl||'Opis funkcji tego moda będzie dostępny po pobraniu opisu autora.';}
export function utf8Limit(text,max=480){let result='';for(const c of text){if(new TextEncoder().encode(result+c).length>max)break;result+=c;}return result;}
export async function polishDescription(mod,signal,storage=localStorage,fetcher=fetch){
 const preset=known[mod.fullName?.toLowerCase()]||mod.description_pl;if(preset)return {text:preset,translated:false};
 const text=mod.description?.trim();if(!text||text==='Brak opisu')return {text:'Autor nie udostępnił opisu tego moda.',translated:false};
 if(/[ąćęłńóśźż]/i.test(text)&&/\b(do|oraz|mod|gry|dodaje|zmienia|jest)\b/i.test(text))return {text,translated:false};
 const segment=utf8Limit(text);const key='leonida.pl:'+segment;
 try{const saved=JSON.parse(storage.getItem(key)||'null');if(saved&&Date.now()-saved.at<30*86400000)return {text:saved.text,translated:true};}catch{}
 const response=await fetcher('https://api.mymemory.translated.net/get?'+new URLSearchParams({q:segment,langpair:'en|pl'}),{signal});
 if(!response.ok)throw Error('Tłumaczenie opisu jest chwilowo niedostępne.');
 const data=await response.json();const translated=data.responseData?.translatedText;
 if(Number(data.responseStatus)!==200||typeof translated!=='string'||!translated.trim())throw Error('Nie udało się przetłumaczyć opisu autora.');
 try{
  const keys=[];for(let i=0;i<storage.length;i++){const k=storage.key(i);if(k?.startsWith('leonida.pl:'))keys.push(k);}
  if(keys.length>=150)storage.removeItem(keys[0]);
  storage.setItem(key,JSON.stringify({text:translated,at:Date.now()}));
 }catch{}
 return {text:translated,translated:true};
}

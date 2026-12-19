const labels={crash:'Awaria gry',dependency:'Brak zależności',version:'Niezgodna wersja',load:'Błąd ładowania',error:'Inny błąd'};
export function summarizeLogs(logs){
 const groups=new Map();
 for(const log of logs){
  for(const finding of log.findings||[]){
   const key=finding.kind||'error';
   if(!groups.has(key))groups.set(key,{kind:key,label:labels[key]||labels.error,count:0,files:new Set(),example:finding.suggestion});
   const group=groups.get(key);group.count++;group.files.add(log.file);
  }
 }
 return [...groups.values()].sort((a,b)=>Object.keys(labels).indexOf(a.kind)-Object.keys(labels).indexOf(b.kind)).map(g=>({...g,files:[...g.files]}));
}

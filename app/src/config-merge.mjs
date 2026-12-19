// Three-way JSON merge. Arrays and scalar values are atomic.
const absent=Symbol('absent');
const object=x=>x!==null&&typeof x==='object'&&!Array.isArray(x)&&x!==absent;
const equal=(a,b)=>a===b||(a!==absent&&b!==absent&&JSON.stringify(a)===JSON.stringify(b));
const own=(o,k)=>Object.prototype.hasOwnProperty.call(o,k)?o[k]:absent;
export function mergeJson(baseText,localText,incomingText){
 if([baseText,localText,incomingText].some(x=>typeof x!=='string'||x.length>1048576))throw Error('Limit konfiguracji wynosi 1 MiB.');
 let base,local,incoming;
 try{[base,local,incoming]=[baseText,localText,incomingText].map(x=>JSON.parse(x));}catch{throw Error('Każda wersja musi być poprawnym JSON.');}
 const conflicts=[];
 function merge(b,l,r,path,depth){
  if(depth>100)throw Error('Zbyt głęboka konfiguracja.');
  if(equal(l,r))return l;
  if(equal(l,b))return r;
  if(equal(r,b))return l;
  if(object(b)&&object(l)&&object(r)){
   const out=Object.create(null);
   for(const k of new Set([...Object.keys(b),...Object.keys(l),...Object.keys(r)])){
    const v=merge(own(b,k),own(l,k),own(r,k),path+'/'+k.replaceAll('~','~0').replaceAll('/','~1'),depth+1);
    if(v!==absent)out[k]=v;
   }
   return out;
  }
  conflicts.push(path||'/');return l;
 }
 const result=merge(base,local,incoming,'',0);
 return {text:JSON.stringify(result,null,2)+'\n',conflicts};
}

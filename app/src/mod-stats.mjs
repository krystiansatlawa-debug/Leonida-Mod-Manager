export function modStats(mod){
 const assets=mod.release?.assets;
 const downloads=Array.isArray(assets)?assets.reduce((n,a)=>n+(Number.isSafeInteger(a.download_count)&&a.download_count>=0?a.download_count:0),0):null;
 return {downloads,stars:Number.isSafeInteger(mod.stars)?mod.stars:null};
}
export function readRating(storage,key){try{const n=Number(storage.getItem('leonida.rating.'+key));return n>=1&&n<=5?n:0;}catch{return 0;}}
export function saveRating(storage,key,n){if(!Number.isInteger(n)||n<0||n>5)throw Error('Nieprawidłowa ocena');if(n===0)storage.removeItem('leonida.rating.'+key);else storage.setItem('leonida.rating.'+key,String(n));}

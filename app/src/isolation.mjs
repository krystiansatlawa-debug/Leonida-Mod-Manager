// Guided binary search assumes a single reproducible culprit.
export function isolationRound(ids){
 const candidates=[...new Set(ids)];
 if(candidates.length<2)return {candidates,disabled:[],suspect:candidates[0]||null};
 return {candidates,disabled:candidates.slice(0,Math.floor(candidates.length/2)),suspect:null};
}
export function isolationAnswer(round,crashed){
 if(!round||round.suspect||!round.disabled.length)throw Error('Brak aktywnej rundy.');
 const off=new Set(round.disabled);
 return isolationRound(crashed?round.candidates.filter(id=>!off.has(id)):round.disabled);
}

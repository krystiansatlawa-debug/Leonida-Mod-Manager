export const categories=['Wszystkie','Loadery i narzędzia','Pojazdy','Ekonomia','Rozgrywka','Interfejs','Inne'];
export function category(m){const s=[m.name,m.description,...(m.topics||[])].join(' ').toLowerCase();for(const [label,re] of [['Loadery i narzędzia',/vicehook|scripthook|\bvise\b|\bnmvi\b|loader|\bsdk\b|framework/],['Pojazdy',/vehicle|boat|marina|\bcar\b|samoch|łód/],['Ekonomia',/econom|exchange|bank|money|business/],['Interfejs',/interface|\bui\b|\bhud\b|phone|menu/],['Rozgrywka',/fishing|mission|gameplay|hunting|contractor|homestead/]])if(re.test(s))return label;return 'Inne';}
export function latestRelease(rows){
 const stable=rows.filter(r=>!r.draft&&!r.prerelease&&typeof r.tag_name==='string'&&r.tag_name.trim());
 return stable.sort((a,b)=>(Date.parse(b.published_at||b.released_at||b.created_at)||0)-(Date.parse(a.published_at||a.released_at||a.created_at)||0))[0]||null;
}
export function releaseChange(previous,next){return previous&&next&&previous!==next?'changed':next?'known':'unknown';}
export function readWatch(raw){try{const x=JSON.parse(raw||'{}');return x&&typeof x==='object'&&!Array.isArray(x)?x:{}}catch{return {}}}


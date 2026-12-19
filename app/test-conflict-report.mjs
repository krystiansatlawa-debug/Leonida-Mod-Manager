import test from 'node:test';
import assert from 'node:assert/strict';
import {buildConflictReport} from './src/conflict-report.mjs';
test('wspólne pliki wskazują tylko znane instalacje',()=>{
 const records=[{id:'a',source:{repository:'x/Alpha'},files:[{path:'mods/A.asi'}]},{id:'b',source:{repository:'x/Beta'},files:[{path:'mods/A.asi'}]}];
 const r=buildConflictReport(records,{}, {ownership:[{path:'mods/A.asi',installations:['a','b','missing']}]});
 assert.deepEqual(r.candidates,['a','b']);assert.equal(r.findings[0].kind,'conflict');
});
test('brak danych nie oznacza potwierdzonego konfliktu',()=>{
 const r=buildConflictReport([{id:'a',files:[]}],{});
 assert.equal(r.findings.length,0);assert.equal(r.unknownRequirements,1);
});

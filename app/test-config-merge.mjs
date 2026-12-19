import test from 'node:test';
import assert from 'node:assert/strict';
import {mergeJson} from './src/config-merge.mjs';
test('łączy niezależne zmiany i usunięcia',()=>{
 const r=mergeJson('{"a":1,"b":2,"c":3}','{"a":4,"b":2,"c":3}','{"a":1,"b":5}');
 assert.deepEqual(JSON.parse(r.text),{a:4,b:5});assert.deepEqual(r.conflicts,[]);
});
test('zachowuje lokalną wartość i wskazuje konflikt tablic',()=>{
 const r=mergeJson('{"a":[1]}','{"a":[2]}','{"a":[3]}');
 assert.deepEqual(r.conflicts,['/a']);assert.deepEqual(JSON.parse(r.text),{a:[2]});
});
test('odrzuca niepoprawny JSON',()=>assert.throws(()=>mergeJson('{','{}','{}')));

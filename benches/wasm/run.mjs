import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
for (const mode of ['scalar','simd']) {
  const {instance:{exports:w}} = await WebAssembly.instantiate(readFileSync('target/'+mode+'.wasm'));
  w.check(mode === 'simd');
  for (const cols of [5,50]) {
    const bytes = w.prepare(cols);
    const samples = [[],[]];
    for (let i=0;i<120;i++) {
      for (const backend of (i%2 ? [0,1] : [1,0])) {
        const start = performance.now();
        const fields = w.scan(backend);
        const ms = performance.now()-start;
        assert.equal(fields,cols*10000);
        if (i>=20) samples[backend].push(bytes*1000/ms/2**30);
      }
    }
    console.log(mode,cols,...samples.map(a=>{
      a.sort((x,y)=>x-y);
      return ((a[49]+a[50])/2).toFixed(3);
    }));
  }
}

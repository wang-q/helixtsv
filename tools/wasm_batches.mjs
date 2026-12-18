import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const variants=[];
for(const n of [1,2,4]){
  const {instance:{exports:w}}=await WebAssembly.instantiate(readFileSync(process.argv[2]+'/'+n+'.wasm'));
  w.check(true);
  variants.push(w);
}
for(const [cols,len] of [[2,2],[5,4],[50,4],[50,16],[5,256]]){
  const samples=variants.map(()=>[]);
  const bytes=variants.map(w=>w.prepare(cols,len));
  for(let i=0;i<42;i++){
    for(let j=0;j<3;j++){
      const k=(i+j)%3;
      const start=performance.now();
      const count=variants[k].scan(1);
      const ms=performance.now()-start;
      assert.equal(count,10000*cols);
      if(i>=12)samples[k].push(bytes[k]*1000/ms/2**30);
    }
  }
  for(const [k,s] of samples.entries()){
    const sorted=s.toSorted((a,b)=>a-b);
    console.log(cols,len,2**k,((sorted[14]+sorted[15])/2).toFixed(3),...s.map(v=>v.toFixed(3)));
  }
}

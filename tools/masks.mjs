import { WASI } from 'node:wasi';
import { readFileSync } from 'node:fs';
const wasi = new WASI({version: 'preview1'});
const {instance} = await WebAssembly.instantiate(readFileSync('target/masks.wasm'),
    {wasi_snapshot_preview1: wasi.wasiImport});
wasi.start(instance);

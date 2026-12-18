"""Build isolated scanner variants without changing the working tree."""
import os
from pathlib import Path
import shutil
import subprocess as sp
import tempfile

Path("target").mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir="target") as tmp:
    root = Path(tmp).resolve()
    for path in ["Cargo.toml", "Cargo.lock", "README.md"]:
        shutil.copy(path, root)
    for path in ["src", "benches", "examples"]:
        shutil.copytree(path, root/path)
    check = root/"benches/wasm/check.rs"
    check.write_text(check.read_text().replace("0..65", "0..130")
        .replace("17, 128", "17, 31, 32, 33, 63, 64, 65, 128")
        .replace("prepare(cols: usize)", "prepare(cols: usize, len: usize)")
        .replace('v.extend(format!("row{i}_col{j}").bytes());',
                 'v.resize(v.len()+len, (65+i%26) as u8);'))
    src = root/"src/simd/wasm.rs"
    original = src.read_text()
    for n in [1,2,4]:
        if n>1:
            body = original.replace("let mut mask = 0u16;", "let mut mask = 0u64; let mut base = 0;")
            body = body.replace("pos - 16 + lane", "base + lane")
            start = body.index("            // SAFETY:")
            end = body.index("            pos += 16;")+len("            pos += 16;")
            body = body[:start]+"""
            base=pos;
            let count=if bytes.len()-pos>=16*N {N} else {1};
            for j in 0..count {
                // SAFETY: count covers only complete unaligned vectors.
                let v=unsafe{v128_load(bytes.as_ptr().add(pos).cast())};
                mask|=(u8x16_bitmask(v128_or(u8x16_eq(v,a),u8x16_eq(v,b))) as u64)<<(16*j);
                pos+=16;
            }
""".replace("16*N",f"16*{n}").replace("{N}",f"{{{n}}}")+body[end:]
            src.write_text(body)
        sp.run(["cargo","build","--locked","--release","--example","wasm_check",
                "--target","wasm32-unknown-unknown"],cwd=root,check=True,
               env=dict(os.environ,RUSTFLAGS="-Ctarget-feature=+simd128",CARGO_TARGET_DIR=str(root/"target")))
        shutil.copy(root/"target/wasm32-unknown-unknown/release/examples/wasm_check.wasm",root/f"{n}.wasm")
    sp.run(["node","tools/wasm_batches.mjs",root],check=True)

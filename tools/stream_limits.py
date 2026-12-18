"""Measure child RSS and verify ordered output and bounded failure handling on Linux."""
from pathlib import Path
import tempfile
import subprocess as sp
import sys
import hashlib

with tempfile.TemporaryDirectory(dir=".") as tmp:
    root = Path(tmp).resolve()
    (root/"Cargo.toml").write_text(
        '[package]\nname="limits"\nversion="0.0.0"\nedition="2021"\n'
        '[dependencies]\nhelixtsv={path=".."}\n'
        '[[bin]]\nname="limits"\npath="../tools/pipeline.rs"\n')
    sp.run(["cargo","build","--offline","--release","--target-dir",root,
            "--manifest-path",root/"Cargo.toml"],check=True)
    exe=root/"release/limits"
    rows=Path(sys.argv[1]).read_bytes().splitlines()[1:]
    body=b"\n".join(rows)+b"\n"
    prices=[int(r.split(b"\t")[6]) for r in rows]
    src=root/"input"
    with src.open("wb") as f:
        for i in range(64):
            f.write(body)
            if i+1 not in (4,16,64):
                continue
            f.flush()
            for minimum in (0,15000):
                ref=hashlib.sha256()
                part=b"".join(r+b"\n" for r,p in zip(rows,prices) if p>=minimum)
                for _ in range(i+1):
                    ref.update(part)
                for mode in ("serial","pool4"):
                    rss=[]
                    for _ in range(3):
                        with src.open("rb") as inp, sp.Popen(
                            ["/usr/bin/time","-f","%M",exe,mode,"256",str(minimum)],
                            stdin=inp,stdout=sp.PIPE,stderr=sp.PIPE) as child:
                            digest=hashlib.file_digest(child.stdout,"sha256")
                            err=child.stderr.read().splitlines()
                            assert child.wait(timeout=10)==0 and digest.digest()==ref.digest()
                            assert int(err[0])==sum(prices)*(i+1)
                            rss.append(int(err[1]))
                    print(i+1, minimum, mode, sorted(rss)[1], *rss,flush=True)
    for mode in ("pool2","pool4","pool8"):
        cmd=[exe,mode,"256","0"]
        with src.open("rb") as f, sp.Popen(cmd,stdin=f,stdout=sp.PIPE,stderr=sp.PIPE) as p:
            p.stdout.read(1024)
            p.stdout.close()
            assert p.wait(timeout=5)!=0 and b"BrokenPipe" in p.stderr.read()
        for bad in (b"bad\n",b"x"*(2<<20)+rows[0]+b"\n"):
            p=sp.run(cmd,input=body+bad+body,stdout=sp.DEVNULL,stderr=sp.PIPE,timeout=5)
            assert p.returncode!=0 and b"InvalidData" in p.stderr
        print(mode,"broken-pipe malformed oversized passed")

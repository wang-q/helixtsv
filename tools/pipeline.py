"""Run from the repository root with diamonds.tsv as the first argument."""
import gzip
import subprocess as sp
import sys
import tempfile
import time
from pathlib import Path
from statistics import median

with tempfile.TemporaryDirectory(dir=".") as tmp:
    root = Path(tmp).resolve()
    (root / "Cargo.toml").write_text(
        '[package]\nname="pipeline"\nversion="0.0.0"\nedition="2021"\n'
        '[dependencies]\nhelixtsv={path=".."}\n'
        '[[bin]]\nname="pipeline"\npath="../tools/pipeline.rs"\n')
    sp.run(["cargo", "build", "--release", "--offline", "--target-dir", root,
            "--manifest-path", root / "Cargo.toml"], check=True)
    exe = root / "release/pipeline"
    copies = int(sys.argv[2]) if len(sys.argv)>2 else 4
    rows = Path(sys.argv[1]).read_bytes().splitlines()[1:]
    prices = [int(r.split(b"\t")[6]) for r in rows]
    configs = [("serial", 64)] + [(m, k) for m in ("batch", "pool") for k in (64, 256, 1024)]
    if "--scale" in sys.argv:
        configs = [("serial", 64)] + [(f"pool{n}", 256) for n in (2, 4, 8, 12, 16, 24, 32)]
    if "--workers" in sys.argv:
        configs = [("serial", 64)] + [(f"pool{n}", 256) for n in (1, 2, 4, 8)]
    for m, k in configs:
        cmd = [exe, m, str(k), "0"]
        edge = b"x"*300000 + rows[0] + b"\r\n" + rows[-1]
        assert sp.check_output(cmd, input=edge, stderr=sp.PIPE, timeout=5) == edge.replace(b"\r", b"")+b"\n"
        assert sp.run(cmd, input=b"bad\n", capture_output=True, timeout=5).returncode != 0
        with open("/dev/full", "wb") as f:
            assert sp.run(cmd, input=(rows[0]+b"\n")*50000, stdout=f, stderr=sp.PIPE, timeout=5).returncode != 0
    data = (b"\n".join(rows)+b"\n")*copies
    src = root/"data"
    src.write_bytes(data)
    packed = root/"data.gz"
    packed.write_bytes(gzip.compress(data, 1))
    for mode, threshold in [("file",15000),("file",0),("gzip",15000),("slow",0)]:
        if "--scale" in sys.argv and mode != "file":
            continue
        expected = b"".join(r+b"\n" for r,p in zip(rows,prices) if p>=threshold)*copies
        samples = {c:[] for c in configs}
        for i in range(8):
            for m,k in configs:
                with src.open("rb") as f:
                    start=time.perf_counter()
                    z=sp.Popen(["gzip","-dc",packed],stdout=sp.PIPE) if mode=="gzip" else None
                    with sp.Popen([exe,m,str(k),str(threshold)],stdin=z.stdout if z else f,
                                  stdout=sp.PIPE,stderr=sp.PIPE) as p:
                        if mode=="slow":
                            result=bytearray()
                            while chunk:=p.stdout.read(65536):
                                result.extend(chunk)
                                time.sleep(0.0002)
                            err=p.stderr.read()
                        else:
                            result,err=p.communicate(timeout=10)
                        assert p.wait()==0 and (not z or z.wait()==0)
                    elapsed=(time.perf_counter()-start)*1000
                    assert result==expected and int(err)==sum(prices)*copies
                    if i: samples[m,k].append(elapsed)
            configs=configs[1:]+configs[:1]
        for (m,k),times in samples.items():
            print(mode,threshold,m,k,round(median(times),2),*(round(t,2) for t in times),flush=True)

"""Measure Linux stream copies from the repository root."""
import random
import sys
import subprocess as sp
from pathlib import Path
from statistics import median
from tempfile import TemporaryDirectory
from time import perf_counter

with TemporaryDirectory(dir=".") as tmp:
    root = Path(tmp).resolve()
    (root / "Cargo.toml").write_text(
        '[package]\nname="stream-test"\nversion="0.0.0"\nedition="2021"\n'
        '[dependencies]\nhelixtsv={path=".."}\n'
        '[[bin]]\nname="copy"\npath="../tools/stream.rs"\n')
    sp.run(["cargo", "build", "--release", "--offline", "--target-dir", root,
            "--manifest-path", root / "Cargo.toml"], check=True)
    exe = root / "release/copy"
    data = b"123456789\t1234\r\n" * (1 << 20) + b"\xff\tlast"
    if "--random" in sys.argv:
        data = random.Random(42).randbytes(16 << 20) + b"\xff\tlast"
    src, dst = root / "input", root / "output"
    src.write_bytes(b"a\tb\r\n" + data)
    sp.run(["gzip", "-1k", src], check=True)
    for mode in ("file", "pipe", "gzip"):
        sizes = [0, 8, 64, 256]
        times = {k: [] for k in sizes}
        for iteration in range(10):
            for k in sizes:
                cmd = [exe, str(k)]
                with src.open("rb") as f, dst.open("wb") as out:
                    start = perf_counter()
                    if mode == "file":
                        sp.run(cmd, stdin=f, stdout=out, check=True)
                    else:
                        first, second = (cmd, ["cat"]) if mode == "pipe" else (
                            ["gzip", "-dc", str(src) + ".gz"], cmd)
                        with sp.Popen(first, stdin=f, stdout=sp.PIPE) as p:
                            try:
                                sp.run(second, stdin=p.stdout, stdout=out, check=True)
                            finally:
                                p.stdout.close()
                            if p.wait():
                                raise RuntimeError(first)
                    elapsed = perf_counter() - start
                if dst.read_bytes() != data:
                    raise RuntimeError((mode, k))
                if iteration:
                    times[k].append(elapsed * 1000)
            sizes = sizes[1:] + sizes[:1]
        for k, samples in times.items():
            print(mode, k, round(median(samples), 2), "ms", flush=True)

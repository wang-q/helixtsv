"""Interleave the historical prototype and the current chunk API on diamonds."""
from pathlib import Path
import subprocess as sp
import shutil
import tempfile
import sys
import time
from statistics import median

rows = Path(sys.argv[1]).read_bytes().splitlines()[1:]
prices = [int(row.split(b"\t")[6]) for row in rows]
current = Path("tools/pipeline.rs").read_text()
limit = "input.set_max_line_len(Some(1 << 20));"
assert current.count(limit) == 1
sources = {
    "prototype": sp.check_output(["git", "show", "fa9b26d:tools/pipeline.rs"], text=True),
    "limited": current,
    "unlimited": current.replace(limit, ""),
}
with tempfile.TemporaryDirectory(dir=".") as tmp:
    root = Path(tmp).resolve()
    bins = root / "src/bin"
    bins.mkdir(parents=True)
    for name, src in sources.items():
        (bins / (name + ".rs")).write_text(src)
    (root / "Cargo.toml").write_text(
        '[package]\nname="compare-streams"\nversion="0.0.0"\nedition="2021"\n'
        '[dependencies]\nhelixtsv={path=".."}\n')
    sp.run(["cargo", "build", "--release", "--offline", "--target-dir", root,
            "--manifest-path", root / "Cargo.toml"], check=True)
    baseline = root / "baseline"
    shutil.copytree("src", baseline / "src")
    shutil.copy("README.md", baseline)
    shutil.copy("Cargo.toml", baseline)
    (baseline / "src/reader.rs").write_bytes(
        sp.check_output(["git", "show", "e1c8edb:src/reader.rs"]))
    manifest = root / "Cargo.toml"
    manifest.write_text(manifest.read_text().replace('path=".."', 'path="baseline"'))
    (bins / "previous.rs").write_text(current)
    sp.run(["cargo", "build", "--release", "--offline", "--bin", "previous",
            "--target-dir", root, "--manifest-path", manifest], check=True)
    sources["previous"] = current
    src = root / "data"
    src.write_bytes((b"\n".join(rows) + b"\n") * 16)
    for price in (15000, 0):
        expected = b"".join(row + b"\n" for row, p in zip(rows, prices) if p >= price) * 16
        samples = {key: [] for key in sources}
        order = list(samples)
        for i in range(13):
            for name in order:
                with src.open("rb") as f:
                    start = time.perf_counter()
                    r = sp.run([root / "release" / name, "pool", "256", str(price)],
                               stdin=f, capture_output=True, check=True, timeout=15)
                    elapsed = (time.perf_counter() - start) * 1000
                assert r.stdout == expected and int(r.stderr) == sum(prices) * 16
                if i:
                    samples[name].append(round(elapsed, 3))
            order = order[1:] + order[:1]
        for name, values in samples.items():
            print(price, name, round(median(values), 3), *values)

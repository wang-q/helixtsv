"""Render benchmark tables with HelixLang."""
import math
import os
from pathlib import Path
import subprocess
import xml.etree.ElementTree as ET

root = Path(__file__).resolve().parents[1]
hxs = os.getenv("HXS", root.parent / "helixlang/target/release/hxs")
rows = [list(map(str.strip, line.strip("|").split("|")))
        for line in (root / "docs/BENCHMARKS.md").read_text().splitlines()
        if line.startswith("|")]
rates = {r[0]: float(r[2]) for r in rows if r[0].startswith("tsv_reader/")}
native = []
for cols in (5, 50):
    for n in (1000, 10000):
        native.append((f"{n:,} × {cols}", *(
            rates[f"tsv_reader/simd_compare/{path}/{n}rows_{cols}cols"]
            for path in ("memchr2", "auto"))))
wasm = [(f"{r[0]} · {r[1]} 列", float(r[2]), float(r[3]))
        for r in rows if r[0] in ("基础", "SIMD128")]


def draw(name, title, data, timing=False):
    assert len(data) == (2 if timing else 4)
    lines = []
    def rect(x, y, w, h, color):
        lines.append(f"rect ({x}, {y}) ({x+w:.3f}, {y+h}) fill=#{color};")
    def label(x, y, value, size=15, color="243950"):
        lines.append(f'text ({x}, {y}) "{value}" anchor=base_west size={size} color=#{color};')

    rect(0, 0, 820, 370, "ffffff")
    label(22, 333, title, 21)
    keys = ("逐行追加", "批量追加") if timing else ("memchr2", "自动选择")
    for x, color, key in [(529, "8296ad", keys[0]), (664, "008577", keys[1])]:
        rect(x, 334, 16, 11, color)
        label(x+24, 333, key)
    ceiling = math.ceil(max(max(a, b) for _, a, b in native + wasm))
    if timing:
        ceiling = 50
    unit = 480 / ceiling
    for tick in range(0, ceiling + 1, 10 if timing else 1):
        x = 170 + tick*unit
        rect(x, 39, 1, 268, "dce5ed")
        label(x-4, 17, tick, 14)
    label(720, 17, "ms" if timing else "GiB/s")
    for i, (key, base, auto) in enumerate(data):
        y = 273 - (134 if timing else 67)*i
        label(22, y-5, key)
        for offset, rate, ink in [(2, base, "8296ad"), (-17, auto, "008577")]:
            assert 0 < rate <= ceiling
            rect(170, y+offset, rate*unit, 15, ink)
            label(178+rate*unit, y+offset+2, f"{rate:.3f}", 14)
        label(718, y-5, f"{base/auto if timing else auto/base:.2f}×", 17, "00665d")
    path = root / "docs/figures" / name
    src, svg = path.with_suffix(".hxs"), path.with_suffix(".svg")
    src.write_text("\n".join(lines)+"\n")
    subprocess.run([hxs, src, "-o", svg], check=True)
    ET.parse(svg)


draw("native", "x86_64  /  逐字段读取（行 × 列）", native)
draw("wasm", "WASM  /  逐字段读取（10,000 行）", wasm)

chunks = [(r[0][3:], float(r[1]), float(r[2])) for r in rows if r[0].startswith("分块·")]
draw("chunks", "流式分块  /  四线程耗时与加速比", chunks, timing=True)

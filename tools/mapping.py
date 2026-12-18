"""Compare cached input delivery with the same CRC32 computation."""
import mmap
import statistics
import sys
import time
import zlib
from pathlib import Path

path = Path(sys.argv[1])
data = path.read_bytes()
expected = zlib.crc32(data)
samples = {name: [] for name in ("memory", "buffer", "mapping")}
for i in range(10):
    for name in samples:
        start = time.perf_counter_ns()
        if name == "memory":
            value = zlib.crc32(data)
        else:
            with path.open("rb") as f:
                if name == "mapping":
                    with mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as m:
                        value = zlib.crc32(m)
                else:
                    value = 0
                    while block := f.read(65536):
                        value = zlib.crc32(block, value)
        elapsed = time.perf_counter_ns() - start
        if value != expected:
            raise ValueError(name)
        if i:
            samples[name].append(elapsed)
for name, times in samples.items():
    print(name, statistics.median(times) / 1000, "us")

# Repository tools

Run from the repository root. These tools are excluded from the published crate.

| Task | Entry point |
| --- | --- |
| Test the unpacked crate with both feature settings | `sh tools/consumer.sh` after `cargo package --locked` |
| Verify release metadata and extract notes | `python3 tools/release.py TAG ARCHIVE` |
| Check local Markdown links | `python3 tools/links.py` |
| Render the benchmark figures | `python3 tools/plot.py` with HXS set to the renderer path |

## Archived performance experiments

[Experiment log](../docs/archive/PERFORMANCE_PLAN.md) records the inputs, commands and limitations.
The Rust helpers run separately from the library. Source rewriting in width.py and
wasm_batches.py operates on temporary copies and assumes the tested source layout.

| Question | Tools |
| --- | --- |
| Raw copying and pipeline scheduling | stream.py, pipeline.py, stream_limits.py and their Rust helpers |
| Index representation and allocation | width.py, width.rs, offsets.rs |
| File delivery and host partitioning | mapping.py and ../benches/workloads.rs |
| Native and WebAssembly scanning | masks.rs, masks.mjs, neon.rs, wasm_batches.py, wasm_batches.mjs |

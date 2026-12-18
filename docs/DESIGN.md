# HelixTSV 的边界

首版从 TVA 提交 `5cd509f` 的 `src/libs/tsv` 提取 reader、record、header 和 simd，保留 MIT 许可、单元测试以及 tsv_reader 和 tsv_parse 两组基准。TVA 仍在使用原实现。

调用方提供实现 Read 的输入流。读取器复用缓冲区，按字节拆行和定位字段。列号从 1 开始。跨行保存数据时使用 TsvRecord 或复制所需字段。宿主负责文件打开、解压、类型推断、空值解释和表达式绑定。字段选择语法、排序键和连接策略留在 TVA。

next_row 在 x86_64 使用 SSE2，在 aarch64 使用 NEON，其余目标走 memchr2。WASM 也走后者。整行和末字段均移除 CRLF，末行可以没有换行符，尾部分隔符保留空字段。tests/stream.rs 对照两条读取路径，覆盖小缓冲区、空字段和非 UTF-8 字节。

## 验证

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --lib --target wasm32-unknown-unknown
RUSTFLAGS='-C target-feature=+simd128' cargo build --lib --target wasm32-unknown-unknown
cargo bench --bench tsv_reader
cargo bench --bench tsv_parse
```

# HelixTSV 的边界

首版从 TVA 提交 `5cd509f` 的 `src/libs/tsv` 提取 reader、record、header 和 simd，保留 MIT 许可、单元测试以及 tsv_reader 和 tsv_parse 两组基准。TVA 仍在使用原实现。

调用方提供实现 Read 的输入流。读取器复用缓冲区，按字节拆行和定位字段。列号从 1 开始。跨行保存数据时使用 TsvRecord 或复制所需字段。宿主负责文件打开、解压、类型推断、空值解释和表达式绑定。字段选择语法、排序键和连接策略留在 TVA。

next_row 在 x86_64 使用 SSE2，在 aarch64 使用 NEON，wasm32 启用 +simd128 时使用手写 SIMD128，其余目标走 memchr2。整行和末字段均移除 CRLF，末行可以没有换行符，尾部分隔符保留空字段。tests/stream.rs 对照两条读取路径，覆盖小缓冲区、空字段和非 UTF-8 字节。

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

## 选择读取方式

只复制或检查整行时用 `for_each_line`。需要按列访问时用 `next_row` 或 `for_each_row`，一次定位制表符和换行符。SIMD 每次比较 16 个字节，按掩码逐个取出匹配位置，尾部不足 16 字节时逐字节检查。跨缓冲区的行需要搬移未完成的部分，SIMD 路径会重新扫描这部分内容。借用行能省去逐字段复制，不能消除缓冲区搬移。

## 表头

每个输入流在读取数据前调用 `read_header_mode`。没有表头时直接读数据。FirstLine 取第一行，LinesN 取指定行数，两者都计入空行。HashLines 取开头连续的井号行，HashLines1 再取下一行作为列名。跨文件是否复用列名、重排字段或输出一次表头由宿主决定。

## 迁移来源

- [原表头约定](../reference/tva/conventions.md)保留 TVA 的命令行语义。
- [原解析器设计与性能记录](../reference/tva/design.md)保留格式选择、SIMD 实现和历史比较。
- [原开发笔记](../reference/tva/developer.md)记录字段迭代器提案。
- [基准说明与实测](BENCHMARKS.md)列出当前测试输入、复现方法和结果。TVA 的命令级比较、聚合和表达式基准仍在原仓库。

- [TSV 解析优化历程](../reference/tva/optimization.md)收录早期解析器设计、seps 字段实验、simd-csv 与 memchr 对照，以及 SSE2 和 AVX2 的取舍。

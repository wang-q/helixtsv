# HelixTSV 读取器设计

[使用指南](GUIDE.md)描述输入和返回值。这里沿一次读取说明各模块如何配合。

## 从字节到字段

`reader.rs` 持有输入缓冲区、未消费位置和字段结束位置数组。扫描器按顺序返回分隔符和 LF 的位置。读取器遇到分隔符时记录它相对行首的偏移，遇到 LF 时检查前一个字节是否为 CR，再记录有效内容长度。

例如 `A\t\tBC\r\n` 的行内容为 `A\t\tBC`，结束位置为 `[1, 2, 5]`。第一列从 0 开始，其余列从上一个结束位置加 1 开始。第二列的范围是 `2..2`，第三列是 `3..5`。取第三列只需要两次偏移访问，无须重新寻找制表符。

`record.rs` 的 Row 接口让借用行和持有记录都能按列取字节。读取器在行之间清空并复用位置数组。长行跨越缓冲区时，读取器把未完成的部分移到前端，必要时扩大缓冲区。跨块时保留相对行首的字段偏移，只扫描新读入的字节。

`header.rs` 将注释和列名分开保存。表头可跨多次读取使用，因此它拥有自己的字节。宿主负责文件打开、解压、类型推断和计算。

## 扫描后端

| 编译目标 | next_row 的实现 |
| --- | --- |
| x86_64 | 默认 SSE2，启用 avx2 且 CPU 支持时使用 AVX2 |
| aarch64 | simd/neon.rs |
| wasm32 且启用 simd128 | simd/wasm.rs |
| 其他目标 | next_row_memchr2 |

四个向量后端实现 DelimiterSearcher，共用行读取逻辑。AVX2 每次装入 32 字节，其余后端每次装入 16 字节，分别比较分隔符和 LF，合并匹配结果。掩码的最低置位对应下一个匹配。移除该位后可以继续处理同一批字节。剩余不足一个向量时逐字节检查，避免越界加载。

`for_each_line` 和 `read_header` 共享按 LF 分行的路径。跨块只扫描新字节，输入中的 0xFF 不产生字段偏移。旧的 `for_each_line_legacy` 转发到 for_each_line，回调失败时同样已消费当前行。

## 验证改动

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
sh benches/wasm/run.sh
```

`tests/stream.rs` 用小缓冲区对照自动路径和 memchr2，覆盖跨行、空字段和非 UTF-8。WASM 脚本需要 Node.js 与 wasm32-unknown-unknown 目标，会运行基础版和 SIMD128 版。修改搜索器时还应在对应架构上执行[基准测试](BENCHMARKS.md)。[优化历程](OPTIMIZATION.md)说明不同工作量的测量结果为何不能直接比较。

## 分块与宿主并行

库负责识别完整记录的边界，宿主决定线程数、调度、表头、错误处理和结果合并。
`split_chunks`只借用已有字节，按 LF 切出有序、非空、互不重叠的片段。
期望块数是上限，超长记录跨越多个目标切点时只交付一次。表头由宿主先取一次。
`read_chunk` 将完整记录交付给调用者提供的缓冲区。错误恢复见[指南](GUIDE.md)。库不管理线程。

TVA 的独立行过滤和可合并统计可按块执行。有序输出按块序号汇合。
依赖前行的表达式仍按顺序求值。stdin 和解压流需要独立设计有界队列和缓冲区所有权，
不能为了分块强制把整个流读入内存。HelixLang 和 WASM 调用者仍可直接单线程读取。

分块目标的单位不同。split_chunks 接收期望块数，read_chunk 接收目标字节数。
宿主需要在重试前接收已完成的记录，或像实验工具一样直接终止任务。
按需取列沿用 for_each_line 和切片迭代，完整索引使用 next_row。
真实窄表与宽表的性能分界不同，暂不增加独立投影 API。

## 接口维护

公开 API 保持 0.2 系列兼容。新调用使用 for_each_line，历史入口
for_each_line_legacy 仍供已有调用与基准使用。next_row_memchr2 用于显式选择
对照路径。is_simd_available 表示构建中包含 SIMD 后端，不能据此判断是否选中 AVX2。
[性能数据](BENCHMARKS.md)汇总测量方法与图表，[实验归档](archive/PERFORMANCE_PLAN.md)保留原始样本和未采用方案。

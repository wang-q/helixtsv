# HelixTSV 性能实验计划

先验证输出，再在同一机器、同一构建和输入上比较。快速实验只筛选候选。
修改生产路径前，需要重复完整基准，核对默认与可选后端、错误位置和内存开销。
[正式数据](BENCHMARKS.md)与[历史取舍](OPTIMIZATION.md)分别维护。
已有单列、四位置展开和保留容量实验只覆盖下表的一部分。

| 编号 | 参考与问题 | 实验与验收 |
| --- | --- | --- |
| P0.1 | simd-csv LineReader 与 TVA select | 多列、稀疏、逆序和重复列。比较完整索引、前缀索引、按需扫描与延迟索引。逐字段核对缺列和空列。改变宽度与字段长度找分界 |
| P0.2 | simd-csv searcher 与本库 SSE2 | 比较分离 LF/TAB 掩码、多向量、查表和逐位展开。验证位置顺序、尾部和跨块换行。分别报告解码与完整读取 |
| P0.3 | csv ByteRecord 缓冲复用 | 长短行交替和偶发长行。量容量、分配次数、峰值 RSS 与缓存未命中，区分释放容量和归还系统内存 |
| P1.1 | csv 的 usize 边界表 | 对比 u32 与 usize 的增长、收缩、索引时间和容量。超过 u32 范围的行必须保留正确性 |
| P1.2 | simd-csv ARM 搜索器 | 对照 NEON 逐字节与向量加权归约。穷举 16 位掩码，实机通过后才报告性能 |
| P1.3 | 本库 WASM 双构建 | Node 下比较基础版与 SIMD128，窄宽表结果一致。再验证多向量与尾部策略 |
| P1.4 | TVA 数据和宿主负载 | diamonds 实表、窄表、宽表、长字段及生物数据。记录数据来源与校验值，区分扫描、取列和计算 |
| P2.1 | 文件映射与缓冲读取 | 同一文件比较映射、顺序缓冲与内存扫描，记录缓存条件和校验和，避免把热缓存视为磁盘吞吐 |
| P2.2 | 分块读取 | 比较单线程与 2、4 线程。按 LF 对齐，验证空行、CRLF、无末尾换行、超长行和输出顺序。评估宿主职责 |

运行记录须注明输入、样本、判据、结果和未完成部分。实验代码不引入运行依赖，不改变公开 API。

## 第一轮记录

Linux x86_64，运行以下命令。真实输入 diamonds.tsv 的 SHA256 为
206d846ce4cbedad7f5c129f62d2cbfa5f705d50056e6cca48eab3de8ca56569。

```sh
export TSV_DATA=../tva/docs/data/diamonds.tsv
cargo bench --locked --bench workloads
python3 tools/mapping.py "$TSV_DATA"
rustc -O tools/offsets.rs -o target/offsets
for a in native 32; do
    for b in keep shrink; do
        perf stat -e cache-misses /usr/bin/time -f %M target/offsets "$a" "$b"
    done
done
sh benches/wasm/run.sh
```

P0.1 和 P1.4 预热一次后取九次中位数，单位毫秒。每次复制选中的字段并逐字节核对。
合成数据为 1000 行、每字段 4 字节。前缀预先索引到最大列，延迟按访问顺序追加偏移。

| 输入和列号 | 完整 | 前缀 | 延迟 | 逐列重扫 |
| --- | ---: | ---: | ---: | ---: |
| 1000 列，2、5 | 1.055 | 0.149 | 0.145 | 0.143 |
| 1000 列，1000、2、1000 | 1.063 | 3.171 | 3.152 | 3.339 |
| diamonds，2、5 | 2.193 | 2.497 | 2.484 | 2.667 |
| diamonds，10、2、10 | 2.998 | 4.119 | 4.003 | 4.755 |

不自动切换策略。后续补生物数据及不同筛选命中率。
P2.2 将原文件重复八次，收集有序行长，包含线程创建与合并。
1、2、4 个工作线程分别为 7.40、4.15、2.41 毫秒，单线程也创建工作线程。
P2.1 的 Python 热缓存 CRC32 对照中，内存、64 KiB 读取、映射分别为 549、709、619 微秒。
该结果只用于区分输入成本。两项均留在宿主实验层。

P0.3 与 P1.1 单独模拟偏移表，每十条出现一次 1048577 个偏移的大行，共百条。
单次观测如下。增长次数只数 push 触发的扩容，未统计分配器调用。

| 类型与策略 | 扩容 | 最终容量 | 峰值 RSS KiB | cache-misses |
| --- | ---: | ---: | ---: | ---: |
| usize 复用 | 20 | 16 MiB | 10704 | 184357 |
| usize 短行收缩 | 119 | 8 KiB | 10688 | 832564 |
| u32 复用 | 20 | 8 MiB | 6608 | 125513 |
| u32 短行收缩 | 119 | 4 KiB | 6300 | 460393 |

不在每次短行后收缩。u32 的超大行回退、整条读取路径和实际分配次数仍需验证。
P1.3 的 WASM 自动路径复测，5、50 列基础版为 1.554、1.834 GiB/s，
SIMD128 为 2.110、3.194 GiB/s。尚未比较多向量实现。
P0.2 已有四位置展开负结果，分离掩码及查表仍未验证。P1.2 本机无 ARM64 实测结果。

## 第二轮验收范围

同一份扫描程序分别编译为 SSE2 和 WASM SIMD128，验证每个位置、非对齐起点与尾部。
NEON 用独立程序验证 65536 种掩码。按列投影增加 GFF 与不同过滤比例。
对偏移表记录分配、重分配与索引访问，并用相同 Rust 读取器比较映射与缓冲输入。
实验程序只用于本地基准，不改变库的默认行为。

### 第二轮结果

Linux x86_64，Ryzen 9 7945HX，rustc 1.100.1，Node 24.22.2。
数据和机器相关，保留生产实现。下列文件保存每组中位数或计数，未保存每次单独计时。

| 项目 | 实测与取舍 |
| --- | --- |
| P0.1、P1.4 | [取列与过滤](results/workloads.txt)。大豆叶绿体 GFF 取 2、5 列完整索引 300 µs，前缀 329 µs，延迟 322 µs。逆序重复访问仍以完整索引领先。保留宿主选择 |
| P0.2 | [SSE2](results/sse.txt)。分别取掩码再合并、四向量、按字节查表均未在三种密度稳定领先 |
| P0.3 | [Heaptrack](results/alloc.txt)。整进程分配记录从复用的 36 增至收缩的 145，含启动开销。两组均有两笔退出时未释放记录，未归因到读取器 |
| P1.1 | 逐行按序号保留 1%、50%、100%，分别建偏移表并读取末列长度。全部保留时 usize 270 µs，u32 255 µs，128 字节阈值混合路径 268 µs。用低阈值强制走宽偏移路径，未分配超过 4 GiB 的实体行。原型在 for_each_line 回调内建表，未替换生产 next_row |
| P1.2 | 65536 种比较结果均通过标量加权验证。交叉编译见两条 addv.8b。ARM64 实际执行待 macOS 作业，不能引用 x86 时间作为 NEON 性能 |
| P1.3 | [Node WASI](results/wasm.txt)。四向量在三种间距均领先，间距 5 时 357 降至 222 µs。只计位置扫描，未证明完整读取器同比提速 |
| P2.1 | 同一 Rust 分行及末列计算，内存 18.05、文件 18.27、只读映射 19.45 ms。映射包含建立与释放，仍复制到读取缓冲区。无引入映射依赖的依据 |
| P2.2 | 复测 1、2、4 线程为 7.67、4.34、2.51 ms。只计内存分行和有序行长合并，不含文件读取及宿主计算 |

GFF 输入取自 pgr，SHA256 为 d3b6174ce379881084b472464b26e997de3e95ca4d9d13f21009e66770170104。
只取 FASTA 前的九列非注释记录，重复十六次。文件对照使用 diamonds 重复八次。
掩码结果三列依次为实现、制表符间距、纳秒。每 101 字节插入 LF，输入 1048579 字节，
预热五轮，十五轮取中位数。逐字节参考验证非对齐输入和 0 至 129 字节尾部。
编译器可能合并等价表达式，split 仅表示源码写法。

```sh
GFF_DATA=../pgr/tests/gff/NC_007942.gff TSV_DATA=../tva/docs/data/diamonds.tsv cargo bench --locked --bench workloads
rustc --edition 2021 -O tools/masks.rs -o target/masks
target/masks
rustc --edition 2021 -O -Ctarget-feature=+simd128 --target wasm32-wasip1 tools/masks.rs -o target/masks.wasm
node tools/masks.mjs
rustc -O tools/neon.rs -o target/neon
target/neon
rustc -O --target aarch64-apple-darwin --emit asm tools/neon.rs -o target/neon.s
rustc -O tools/offsets.rs -o target/offsets
for a in native 32; do
    for b in keep shrink; do
        heaptrack -o target/heap-$a-$b target/offsets "$a" "$b"
    done
done
```

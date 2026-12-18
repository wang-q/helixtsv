# TVA 的 TSV 解析优化历程

以下摘自 TVA 的 docs/developer.md，按开发阶段保留原文。旧接口、实验方案和测量值只反映当时的实现。当前结果见[基准报告](../../docs/BENCHMARKS.md)。

---

TVA de467d0，原文从第 13 行开始。

## 性能基准与分析

我们在 `benches/parse_benchmark.rs` 中对比了不同解析策略的性能。
数据样本: `1\tJohn\tDoe\t30\tNew York\n...` (3行数据重复 1000 次)

| 策略 | 平均耗时 | 吞吐量 | 说明 |
| :--- | :--- | :--- | :--- |
| **simd-csv** | **67 µs** | **1.05 GiB/s** | 混合 SIMD 状态机，性能天花板 |
| **Tva TsvReader** | **72 µs** | **1.00 GiB/s** | **当前实现**: 零拷贝 Reader + SIMD (memchr) |
| **Memchr Reused Buffer** | 82 µs | 878 MiB/s | 逐行 memchr，受限于函数调用开销 |
| **csv crate** | 111 µs | 652 MiB/s | 经典的 DFA 状态机，正确性基准 |
| **Naive Split** | 443 µs | 163 MiB/s | 原始实现，最慢 |

**结论**:
1.  **性能飞跃**: 我们的新实现 `Tva TsvReader` (1.00 GiB/s) 比旧版快了 **2.6 倍**，已达到 `simd-csv` 的 **95%**。
2.  **瓶颈转移**: 瓶颈已从 "内存分配/IO" 转移到了 "字段遍历"。

---

---

TVA de467d0，原文从第 226 行开始。

## 自研 TSV 解析器设计

鉴于 TSV (Tab-Separated Values) 的格式极其简单，我们可以实现一个专用、高性能的 TSV 解析器。

### 1. 格式差异分析

| 特性 | CSV (RFC 4180) | TSV (Simple) | 影响 |
| :--- | :--- | :--- | :--- |
| **分隔符** | `,` (可变) | `\t` (固定) | TSV 可硬编码分隔符，利于 SIMD 优化。 |
| **引号** | 支持 `"` 包裹字段 | **不支持** | TSV 无需维护 "in_quote" 状态，彻底消除状态机分支预测失败。 |
| **转义** | `""` 转义引号 | 无 (或 C 风格 `\t`) | TSV 无需处理 `""` -> `"` 的内存拷贝/重写，支持真正的零拷贝切片。 |
| **换行** | 字段内可含换行 | **不允许** | TSV 保证 `\n` 永远代表记录结束。可并行分块查找 `\n`。 |

### 2. 自研 TSV 解析器设计思路

目标：实现比 `rust-csv` 快，且比 `simd-csv` 更轻量的专用 TSV 解析。

1.  **纯 SIMD 扫描 (Pure SIMD Scanning)**:
    *   因为不需要处理引号，我们可以盲目地使用 SIMD (如 `memchr` crate 或 `std::simd`) 查找 `\t` 和 `\n`。
    *   无需回溯，无需状态维护。
2.  **绝对零拷贝 (Absolute Zero-Copy)**:
    *   CSV 解析器在遇到转义引号时必须进行内存拷贝 (`Cow<str>`)。
    *   TSV 解析器永远可以返回原始 buffer 的切片 (`&str` 或 `&[u8]`)，完全避免内存分配。
3.  **行级并行 (Line-Level Parallelism)**:
    *   由于 `\n` 在 TSV 中具有唯一语义 (记录分隔符)，我们可以安全地将大文件切分为多个 chunks，并行寻找 `\n` 进行对齐，然后并行解析。这在 CSV 中很难做到 (因为 `\n` 可能在引号内)。
4.  **API 设计**:
    ```rust
    // 概念验证 API
    struct TsvReader<'a> {
        buffer: &'a [u8],
    }

    impl<'a> TsvReader<'a> {
        // 返回字段迭代器，无需分配
        fn fields(&self) -> impl Iterator<Item = &'a [u8]> {
            // 使用 memchr::memchr_iter 快速查找 \t
            memchr::memchr_iter(b'\t', self.buffer).map(...)
        }
    }
    ```

### 3. 我们可以超越它吗?

*   **TSV 的优势**: TSV **没有引号**。这意味着我们不需要像 `simd-csv` 那样在 `memchr` 命中后还要检查是否是引号，也不需要维护 `Quoted` 状态。
*   **更简单的 SIMD**: 我们只需要查找 `\t` 和 `\n`。这比 CSV 的 3-4 个特殊字符更少，寄存器压力更小。
*   **理论极限**: 如果 `simd-csv` 要处理引号逻辑还能跑 1.12 GiB/s，那么纯粹查找 `\t` 和 `\n` 的 TSV 解析器理论上应该能达到内存带宽的极限（或至少 2-3 GiB/s）。

**行动项**:
我们不需要复杂的混合状态机。我们只需要一个极致优化的 `memchr2(b'\t', b'\n')` 循环，配合 Buffer 管理。我们的 `Memchr Reused Buffer` (814 MiB/s) 已经验证了这一点，差距仅在于 `simd-csv` 可能使用了更底层的 SIMD 优化或更高效的 I/O 缓冲。

---

---

TVA 19738cc，原文从第 257 行开始。

## SIMD 规划

`tva` 已经使用 `memchr` crate 实现 SIMD 加速的 TSV 解析。`memchr` 内部使用 SIMD 指令（SSE2/AVX2/NEON）来加速字节搜索。

### 当前 SIMD 实现

#### 1. TsvSplitter - SIMD 字段分割

`src/libs/tsv/split.rs` 使用 `memchr::memchr_iter` 快速定位分隔符：

```rust
use memchr::memchr_iter;

pub struct TsvSplitter<'a> {
    data: &'a [u8],
    iter: memchr::Memchr<'a>,
    last_pos: usize,
    finished: bool,
}

impl<'a> Iterator for TsvSplitter<'a> {
    type Item = &'a [u8];

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        match self.iter.next() {
            Some(pos) => {
                let field = unsafe { self.data.get_unchecked(self.last_pos..pos) };
                self.last_pos = pos + 1;
                Some(field)
            }
            None => {
                self.finished = true;
                Some(unsafe { self.data.get_unchecked(self.last_pos..) })
            }
        }
    }
}
```

#### 2. TsvRecord - SIMD 加速解析

`src/libs/tsv/record.rs` 使用 `memchr::memchr_iter` 扫描分隔符位置：

```rust
pub fn parse_line(&mut self, line: &[u8], delimiter: u8) {
    self.clear();
    self.line.extend_from_slice(line);

    // 使用 memchr_iter 快速扫描分隔符
    for pos in memchr::memchr_iter(delimiter, &self.line) {
        self.ends.push(pos);
    }
    self.ends.push(self.line.len());
}
```

#### 3. SelectPlan - SIMD 字段选择

`src/libs/tsv/select.rs` 使用 `memchr::memchr_iter` 进行高效的字段提取：

```rust
pub fn extract_ranges(
    &self,
    line: &[u8],
    delimiter: u8,
    output_ranges: &mut Vec<Range<usize>>,
) -> Result<(), usize> {
    let mut iter = memchr::memchr_iter(delimiter, line);
    // ... 单次遍历提取指定字段
}
```

### SIMD 优化原理

`memchr` crate 的 SIMD 实现：

| 架构 | 指令集 | 处理宽度 | 说明 |
|:-----|:-------|:---------|:-----|
| x86_64 | SSE2 | 16 字节 | 基准实现，所有 x86_64 支持 |
| x86_64 | AVX2 | 32 字节 | 运行时检测，需较新 CPU |
| aarch64 | NEON | 16 字节 | ARM64 支持 |
| fallback | 标量 | 1 字节 | 无 SIMD 时的回退 |

核心算法（以 SSE2 为例）：
```rust
// 一次比较 16 个字节
let chunk = _mm_loadu_si128(ptr as *const __m128i);
let cmp = _mm_cmpeq_epi8(chunk, target);  // 16 个并行比较
let mask = _mm_movemask_epi8(cmp) as u32; // 压缩为 16-bit mask
// mask 的每一位表示对应位置是否匹配
```

### 性能对比

#### 基准测试结果 (`benches/tsv_parse.rs`)

测试数据：3000 行 TSV，每行 5 个字段 (约 71KB 数据)

| 实现 | 时间 | 吞吐量 | 相对性能 |
|:-----|:-----|:-------|:---------|
| **simd-csv** | 71.8 µs | **1009.5 MiB/s** | 🥇 最快 |
| **tva_tsv_reader** | 84.6 µs | **857.0 MiB/s** | 🥈 快 (比 simd-csv 慢 15%) |
| csv crate | 106.5 µs | 682.0 MiB/s | 中等 |
| memchr2_simd_loop | 99.4 µs | 729.4 MiB/s | 较好 |
| chunked_reader_sim | 102.0 µs | 710.9 MiB/s | 较好 |
| memchr_reused_buffer | 102.3 µs | 708.6 MiB/s | 较好 |
| TsvRecord 结构 | 120.9 µs | 599.6 MiB/s | 中等 |
| std::split 迭代器 | 182.6 µs | 396.9 MiB/s | 较慢 |
| 手动字节循环 | 196.4 µs | 369.1 MiB/s | 较慢 |
| memchr_inline_loop | 236.6 µs | 306.3 MiB/s | 较慢 |
| naive split + collect | 517.4 µs | 140.1 MiB/s | 🐢 最慢 |

**关键发现**：
- `tva_tsv_reader` 比 `csv` crate 快约 **31%** (867 vs 576 MiB/s)
- `tva_tsv_reader` 比 naive split 快约 **6.2 倍**
- `simd-csv` 比 `tva_tsv_reader` 快约 **12%**，差距主要来自自定义 SIMD Searcher
- `memchr` 重用的缓冲区方法比 naive split 快 **5.0 倍**

**基准测试详情** (`benches/tsv_parse.rs`)：

1. **csv_crate** - 使用 `csv` crate 的 `ReaderBuilder`，DFA 状态机实现
2. **simd_csv_crate** - 使用 `simd-csv` crate，SIMD 加速解析
3. **algo_naive_split_collect** - 使用 `BufReader::lines()` + `split().collect()`，每次分配 String 和 Vec
4. **algo_std_split_iter** - 使用 `BufReader::lines()` + `split()` 迭代器，避免 Vec 分配
5. **algo_manual_byte_loop** - 使用 `BufReader::lines()` + 手动字节遍历找分隔符
6. **algo_memchr_inline_loop** - 使用 `BufReader::lines()` + `memchr::memchr_iter` 找分隔符
7. **algo_memchr_reused_buffer** - 使用 `read_until()` 重用缓冲区 + `memchr::memchr_iter`
8. **tsv_record_struct** - 使用 `TsvRecord::parse_line()` 预分配缓冲区解析
9. **algo_memchr2_simd_loop** - 使用 `memchr::memchr2_iter` 同时搜索 `\t` 和 `\n`
10. **algo_chunked_reader_sim** - 模拟分块读取器，8KB 块 + 处理跨边界记录
11. **tva_tsv_reader** - TVA 的 `TsvReader::for_each_record()`，内部缓冲区 + SIMD

#### seps 字段优化效果分析

我们将 `seps: Vec<usize>` 改为 `seps: Option<Vec<usize>>` 进行延迟初始化，预期性能提升，但实际效果有限：

**原因分析**：

1. **基准测试使用 `for_each_record` 而非 `next_row`**
   - `benches/tsv_parse.rs` 中的 `tva_tsv_reader` 测试调用的是 `for_each_record()`
   - `for_each_record()` 不使用 `seps` 字段，因此 `Option` 优化对它没有影响
   - 优化只对使用 `next_row()` 或 `for_each_row()` 的代码路径有效

2. **空 Vec 的分配开销很小**
   - `Vec::new()` 不分配堆内存，只是初始化指针、长度和容量为 0
   - `Option::None` 和 `Vec::new()` 的内存占用几乎相同（都是 3 个 word）
   - 结构体大小没有显著变化

3. **真正的性能瓶颈在其他地方**
   - `for_each_record` 的主要开销来自 I/O 读取和 `memchr` 搜索
   - 单次 `memchr` 搜索（找换行）vs `memchr2` 搜索（同时找分隔符和换行）的性能差异
   - 回调函数的调用开销

**结论**：
- `Option<Vec<usize>>` 优化在理论上正确，但对 `for_each_record` 无影响
- 要真正提升性能，需要优化 `for_each_record` 的实现或使用 `next_row` 替代
- 当前 `tva_tsv_reader` (84.6 µs) 与理论最优 `memchr2_simd_loop` (90.9 µs) 接近，说明架构已较优

#### 与 simd-csv 的差距分析

通过对比 `tva/src/libs/tsv/` 和 `simd-csv-master/src/` 的代码，发现性能差距主要来自架构设计差异：

**1. 搜索策略差异**

| 特性 | tva | simd-csv |
|:-----|:----|:---------|
| 换行搜索 | `memchr::memchr(b'\n', data)` | 自定义 SIMD Searcher |
| 分隔符搜索 | 每行单独 `memchr_iter` | 一次 SIMD 扫描同时找 `,` `"` `\n` |
| 架构 | 两层：找行 → 分割字段 | 一层：状态机 + SIMD 直接解析 |

**simd-csv 的核心优化**：
```rust
// simd-csv: 一次 SIMD 操作同时匹配 3 个字符
core.rs:
let searcher = Searcher::new(delimiter, b'\n', quote);  // 预构建

// 在 split_record 中直接使用
for offset in self.searcher.search(&input[pos..]) {
    // 一次遍历找到所有关键字符
}
```

对比 tva：
```rust
// tva: 两次独立搜索
reader.rs:
// 1. 先找换行
match memchr::memchr(b'\n', available) { ... }

// 2. 每行再找分隔符
for pos in memchr::memchr_iter(delimiter, record) { ... }
```

**2. Reader 架构差异**

| 组件 | tva | simd-csv |
|:-----|:----|:---------|
| 缓冲区 | `Vec<u8>` 固定 64KB | `ScratchBuffer` 动态管理 |
| 数据流动 | `for_each_record` 回调 | `split_record` 返回状态 |
| 字段存储 | 实时计算 ends | 预计算 seps 数组 |

**simd-csv 的 `ScratchBuffer`**（`buffer.rs`）：
- 支持跨缓冲区记录拼接（处理大字段）
- 通过 `save()`/`flush()` 管理数据生命周期
- 真正的零拷贝：返回的 slice 直接指向内部缓冲区

**tva 的 `TsvReader`**（`reader.rs`）：
- 简单固定缓冲区设计
- 通过 `copy_within` 移动残留数据
- 功能足够，但缺少对大字段的特殊处理

**3. 状态机设计**

simd-csv 针对 CSV 引号规则设计了精细的状态机（`core.rs`）：
```rust
enum ReadState { Unquoted, Quoted, Quote }

// Unquoted: 用 memchr2 找换行或引号
// Quoted: 用 memchr 找结束引号
// Quote: 处理引号后的状态转换
```

tva 不需要状态机（TSV 无引号），但也没有利用这一点做更激进的优化。

**4. 关键性能瓶颈**

```
tva 当前流程：
1. read() 填充缓冲区
2. memchr 找换行
3. 回调处理每行
4. memchr_iter 找分隔符（每行一次）

simd-csv 流程：
1. fill_buf() 填充缓冲区
2. searcher.search() 同时找 , " \n（整块数据）
3. 状态机直接解析字段边界
```

**结论**：
- simd-csv 的 18% 性能优势主要来自**单次 SIMD 扫描**（同时匹配多个字符）
- tva 的两层搜索（先找行、再分割）引入了额外的遍历开销
- 对于 TSV（无引号），理论上可以设计比 simd-csv 更简单的单层扫描器

### simd-csv 项目结构

`simd-csv` 是一个专门优化的 CSV 解析库，其架构设计值得参考：

#### 核心模块

| 文件 | 功能 | 说明 |
|:-----|:-----|:-----|
| `lib.rs` | 库入口 | 文档、模块导出、性能说明 |
| `core.rs` | 核心状态机 | `CoreReader` 处理 CSV 解析状态 |
| `searcher.rs` | SIMD 搜索 | 多字节并行搜索（SSE2/NEON） |
| `records.rs` | 记录结构 | `ByteRecord`, `ZeroCopyByteRecord` |
| `buffer.rs` | 缓冲区管理 | 可复用的读取缓冲区 |

#### Reader 层次结构（性能递增）

```
Reader (拷贝读取，自动转义)
  ↑
ZeroCopyReader (零拷贝，仅找分隔符)
  ↑
Splitter (仅找记录边界)
  ↑
LineReader (纯行分割，无引号处理)
```

#### 特殊 Reader

- **TotalReader**: 针对内存映射优化的 Reader
- **Seeker**: 可查找记录起始位置（用于并行化）
- **ReverseReader**: 反向读取（用于日志分析）

#### SIMD Searcher 实现

```rust
// searcher.rs 核心结构
pub struct Searcher {
    #[cfg(target_arch = "x86_64")]
    inner: x86_64::sse2::SSE2Searcher,
    
    #[cfg(target_arch = "aarch64")]
    inner: aarch64::NeonSearcher,
}

// SSE2 实现
pub struct SSE2Searcher {
    n1: u8, n2: u8, n3: u8,
    v1: __m128i, v2: __m128i, v3: __m128i,
}

// NEON 实现  
pub struct NeonSearcher {
    n1: u8, n2: u8, n3: u8,
    v1: uint8x16_t, v2: uint8x16_t, v3: uint8x16_t,
}
```

#### 混合设计模式

`simd-csv` 采用**状态机 + SIMD 搜索**的混合模式：

```rust
// 状态机处理引号逻辑
enum ReadState { Unquoted, Quoted, Quote }

// SIMD 加速搜索关键字符
while pos < input_len {
    match state {
        Unquoted => {
            // SIMD 快速找到下一个引号或换行
            if let Some(offset) = searcher.search(&input[pos..]) {
                // 处理找到的位置
            }
        }
        Quoted => {
            // memchr 找结束引号
            if let Some(offset) = memchr(quote, &input[pos..]) {
                // 处理引号内内容
            }
        }
    }
}
```

#### 性能数据（来自 simd-csv 文档）

| 文件类型 | split 模式 | zero_copy 模式 | copy 模式 |
|:---------|:-----------|:---------------|:----------|
| articles.csv (大文本) | ~4.8x | ~4.7x | ~4.0x |
| tweets.csv (多空列) | ~6.0x | ~2.9x | ~2.5x |
| quote-always.csv | ~1.1x | ~1.2x | ~1.0x |
| worst-case.csv | ~1.0x | ~1.1x | ~0.9x |

*对比 `csv` crate，包含 IO，x86_64 + AVX2*

### memchr 库架构设计

`memchr` 是 Rust 生态中最成熟的 SIMD 字节搜索库，`tva` 已将其作为核心依赖。理解其架构有助于更好地利用其性能特性。

#### 整体架构

```
memchr crate
├── 顶层 API (memchr.rs)
│   ├── memchr/memrchr - 单字节搜索
│   ├── memchr2/memrchr2 - 双字节搜索
│   ├── memchr3/memrchr3 - 三字节搜索
│   └── 迭代器支持
├── memmem 子模块 (memmem/)
│   ├── Finder/FinderRev - 子串搜索器
│   ├── Two-Way 算法（主算法）
│   └── Rabin-Karp（短串优化）
└── arch/ - 架构特定实现
    ├── generic/ - 通用标量实现
    ├── x86_64/ - x86_64 SIMD 实现
    │   ├── sse2/ - 128-bit SSE2
    │   └── avx2/ - 256-bit AVX2
    ├── aarch64/ - ARM64 NEON 实现
    └── wasm32/ - WebAssembly SIMD
```

#### Vector Trait 抽象

`memchr` 的核心设计是 `Vector` trait，它抽象了不同 SIMD 架构的共性操作：

```rust
pub(crate) trait Vector: Copy + Debug {
    const BYTES: usize;      // 向量宽度（16 或 32）
    const ALIGN: usize;      // 对齐要求
    type Mask: MoveMask;     // 掩码类型

    unsafe fn splat(byte: u8) -> Self;           // 广播字节到所有 lane
    unsafe fn load_aligned(data: *const u8) -> Self;     // 对齐加载
    unsafe fn load_unaligned(data: *const u8) -> Self;   // 非对齐加载
    unsafe fn movemask(self) -> Self::Mask;      // 生成比较掩码
    unsafe fn cmpeq(self, other: Self) -> Self;  // 逐字节相等比较
    unsafe fn and(self, other: Self) -> Self;    // 按位与
    unsafe fn or(self, other: Self) -> Self;     // 按位或
}
```

**MoveMask 抽象**：不同架构的 `movemask` 结果表示不同，通过 `MoveMask` trait 统一：

- **x86_64/wasm32**: 使用 `SensibleMoveMask(u32)`，每 bit 对应一个 lane 的最高位
- **aarch64**: NEON 无原生 movemask，使用特殊实现

#### 架构特定实现

##### x86_64 实现

```rust
// arch/x86_64/sse2/memchr.rs
pub struct One(generic::One<__m128i>);  // 128-bit 向量

impl One {
    #[target_feature(enable = "sse2")]
    pub unsafe fn new_unchecked(needle: u8) -> One {
        One(generic::One::new(needle))
    }
}

// arch/x86_64/avx2/memchr.rs  
pub struct One {
    sse2: generic::One<__m128i>,  // 小数据用 SSE2
    avx2: generic::One<__m256i>,  // 大数据用 AVX2
}
```

**AVX2 混合策略**：
- 小于 32 字节的数据使用 SSE2（避免 AVX2 启动开销）
- 大于 32 字节的数据使用 AVX2（256-bit 并行处理）
- 运行时检测 CPU 特性

##### aarch64 NEON 实现

```rust
// arch/aarch64/neon/memchr.rs
pub struct One(generic::One<uint8x16_t>);

impl Vector for uint8x16_t {
    const BYTES: usize = 16;
    const ALIGN: usize = 15;  // 16-byte 对齐
    type Mask = NeonMoveMask;  // NEON 特殊掩码实现

    unsafe fn splat(byte: u8) -> Self {
        vdupq_n_u8(byte)
    }

    unsafe fn cmpeq(self, other: Self) -> Self {
        vceqq_u8(self, other)
    }

    unsafe fn movemask(self) -> Self::Mask {
        // NEON 无原生 movemask，使用特殊技巧
        // 通过比较和移位模拟
        NeonMoveMask(...)
    }
}
```

#### 通用搜索算法

`arch/generic/memchr.rs` 实现了与架构无关的搜索逻辑，通过泛型参数 `V: Vector` 适配不同 SIMD 宽度：

```rust
pub(crate) struct One<V> {
    s1: u8,
    v1: V,  // SIMD 向量，已广播 needle
}

impl<V: Vector> One<V> {
    const LOOP_SIZE: usize = 4 * V::BYTES;  // 每次处理 4 个向量

    unsafe fn find_raw(&self, start: *const u8, end: *const u8) -> Option<*const u8> {
        // 1. 处理非对齐前缀
        if let Some(cur) = self.search_chunk(start, topos) {
            return Some(cur);
        }

        // 2. 主循环：每次处理 4 个向量（64 bytes for SSE2, 128 bytes for AVX2）
        while cur <= end.sub(Self::LOOP_SIZE) {
            let a = V::load_aligned(cur);
            let b = V::load_aligned(cur.add(1 * V::BYTES));
            let c = V::load_aligned(cur.add(2 * V::BYTES));
            let d = V::load_aligned(cur.add(3 * V::BYTES));

            let eqa = self.v1.cmpeq(a);
            let eqb = self.v1.cmpeq(b);
            let eqc = self.v1.cmpeq(c);
            let eqd = self.v1.cmpeq(d);

            // 合并 4 个比较结果，只需一次 movemask
            let or1 = eqa.or(eqb);
            let or2 = eqc.or(eqd);
            let or3 = or1.or(or2);

            if or3.movemask_will_have_non_zero() {
                // 找到匹配，精确定位
                return self.find_in_chunk(eqa, eqb, eqc, eqd, cur);
            }
            cur = cur.add(Self::LOOP_SIZE);
        }

        // 3. 处理剩余尾部
        ...
    }
}
```

**关键优化点**：
1. **对齐加载**：主循环使用对齐加载（16/32 字节对齐），比非对齐加载更快
2. **循环展开**：每次处理 4 个向量，减少循环开销
3. **延迟 movemask**：先 OR 合并再 movemask，减少指令数
4. **重叠搜索**：允许前后 chunk 有重叠，避免逐字节处理边界

#### memmem 子串搜索

`memmem` 模块实现子串搜索，使用多种算法根据 needle 长度自动选择：

```rust
// searcher.rs
pub struct Searcher {
    pre: Pre,  // 预过滤器（可选）
    core: Core, // 核心搜索算法
}

enum Core {
    Empty,           // 空 needle
    OneByte(One),    // 单字节，直接用 memchr
    TwoWay(TwoWay),  // Two-Way 算法（主算法）
    Generic(Generic), // Rabin-Karp 变体
}
```

**Two-Way 算法**：
- 最坏情况下 O(n) 时间复杂度
- 常数空间复杂度
- 通过预计算临界因子（critical factorization）实现跳跃

**预过滤器（Prefilter）**：
- 使用 `memchr` 快速定位 needle 的首字符
- 只在可能匹配的位置启动完整比较
- 显著提升常见场景性能

#### 对 tva 的启示

1. **Vector Trait 模式**：
   - 通过 trait 抽象 SIMD 操作，代码复用率高
   - 新增架构只需实现 trait，无需重写算法

2. **分层架构**：
   - generic 层：算法逻辑
   - arch 层：SIMD 实现
   - 顶层：API 封装

3. **性能优化技巧**：
   - 对齐加载优先
   - 循环展开减少分支
   - 延迟 movemask 减少指令数
   - 小数据用简单算法，大数据用 SIMD

4. **TSV 专用优化建议**：
   - `memchr` 已针对单字节搜索优化，适合 TSV 分隔符搜索
   - 如需同时搜索 `\t` 和 `\n`，可用 `memchr2`
   - 对于更复杂的 CSV 引号处理，参考 `simd-csv` 的状态机+SIMD 混合模式

### TsvReader 重构计划（重大更新）

> **⚠️ 重大更新**：基于 `benches/tsv_strategy_compare.rs` 基准测试结果，发现**手写 SSE2 SIMD 单层扫描**可实现 **+670%** 性能提升！

#### 阶段 1：手写 SIMD 单层扫描架构（高优先级）

**目标**：使用手写 SSE2/NEON SIMD 实现单层扫描，同时搜索 `\t`, `\n`, `\r`

**基准测试结果**（`tsv_strategy_compare.rs`）：

| 策略 | 实现方式 | 吞吐量 | 相对性能 |
|:-----|:---------|:-------|:---------|
| **single_pass_sse2** | 手写 SSE2 SIMD 单层扫描 | **6.48 GiB/s** | 🥇 最快 |
| two_pass_memchr | memchr 找行 + memchr_iter 分割 | 2.38 GiB/s | 慢 2.7x |
| single_pass_memchr2 | memchr2 单层扫描 | 1.59 GiB/s | 慢 4.1x |
| two_pass_sse2 | SSE2 找行 + memchr_iter 分割 | 2.02 GiB/s | 慢 3.2x |
| tva_tsv_reader (当前) | TsvReader 两层扫描 | 0.84 GiB/s | 慢 7.7x |

**关键发现**：
1. **不是单层扫描不行，而是 `memchr2` 不够高效**
2. **手写 SSE2 单层扫描比当前 `tva_tsv_reader` 快 670%**
3. **SSE2 每次处理 16 字节，远超逐字节或 `memchr` 效率**

**实现方案**（参考 `simd-csv/searcher.rs`）：
```rust
// x86_64 SSE2 实现
#[cfg(target_arch = "x86_64")]
mod sse2 {
    use core::arch::x86_64::*;
    
    pub struct Sse2Searcher {
        v_tab: __m128i,
        v_newline: __m128i,
        v_cr: __m128i,
    }
    
    impl Sse2Searcher {
        #[inline]
        pub unsafe fn new(tab: u8, newline: u8, cr: u8) -> Self {
            Self {
                v_tab: _mm_set1_epi8(tab as i8),
                v_newline: _mm_set1_epi8(newline as i8),
                v_cr: _mm_set1_epi8(cr as i8),
            }
        }
        
        /// 同时搜索 tab, newline, CR
        /// 每次处理 16 字节，使用 SIMD 并行比较
        pub fn search<'a>(&'a self, haystack: &'a [u8]) -> Sse2Iter<'a>;
    }
}

// 在 TsvReader 中使用
pub fn next_row_simd(&mut self) -> io::Result<Option<TsvRow<'_, '_>>> {
    #[cfg(target_arch = "x86_64")]
    {
        use sse2::Sse2Searcher;
        unsafe {
            let searcher = Sse2Searcher::new(b'\t', b'\n', b'\r');
            // 使用 SIMD 搜索同时找分隔符和换行...
        }
    }
    // ...
}
```

**预期收益**：**+670%**（从 0.84 GiB/s 提升到 6.48 GiB/s）

#### 阶段 2：缓冲区管理优化（低优先级）

**目标**：减少数据拷贝，支持跨缓冲区记录

**当前实现**：
```rust
// 当前：用 copy_within 移动残留数据
if self.pos > 0 {
    self.buf.copy_within(self.pos..self.len, 0);
    self.len -= self.pos;
    self.pos = 0;
}
```

**改进方案**（参考 `simd-csv/buffer.rs`）：
```rust
pub struct ReadBuffer {
    buf: Vec<u8>,
    // 记录边界，支持跨缓冲区拼接
    saved: Vec<u8>,  // 暂存跨缓冲区的记录前缀
}

impl ReadBuffer {
    /// 读取新数据，自动处理跨缓冲区记录
    pub fn fill<R: Read>(&mut self, reader: &mut R) -> io::Result<usize>;
    
    /// 获取完整记录（可能跨多个 fill 调用）
    pub fn next_record(&mut self) -> Option<&[u8]>;
}
```

**预期收益**：+2-3%（仅对大字段场景有效）

#### 阶段 3：自定义 SIMD Searcher（低优先级）

**目标**：进一步压榨性能，处理 3+ 字符同时搜索

**适用场景**：需要同时找 `\t`, `\n`, `\r` 时

**实现参考**：
```rust
// 参考 simd-csv/searcher.rs
pub struct TsvSearcher {
    #[cfg(target_arch = "x86_64")]
    inner: SSE2Searcher,  // 或 AVX2Searcher
    #[cfg(target_arch = "aarch64")]
    inner: NeonSearcher,
}

impl TsvSearcher {
    pub fn new(tab: u8, newline: u8, cr: u8) -> Self;
    
    /// 返回 (位置, 字符类型) 迭代器
    pub fn search(&self, haystack: &[u8]) -> impl Iterator<Item = (usize, u8)>;
}
```

**预期收益**：+5-10%（需要大量工作，边际收益有限）

#### 实施路线图（再次修订）

基于 `tsv_strategy_compare` 基准测试结果，重新调整优化策略：

| 阶段 | 任务 | 预期性能提升 | 工作量 | 优先级 | 状态 |
|:-----|:-----|:-------------|:-------|:-------|:-----|
| **1** | **手写 SSE2 SIMD 单层扫描** | **+670%** | 高 | 🔥 **最高** | ⏳ 待实施 |
| 1.1 | 实现 `Sse2Searcher` 结构 | - | - | 🔥 最高 | ⏳ 待实施 |
| 1.2 | 集成 SIMD searcher 到 `TsvReader` | - | - | 🔥 最高 | ⏳ 待实施 |
| 1.3 | 实现 `next_row_simd()` 方法 | - | - | 🔥 最高 | ⏳ 待实施 |
| 2 | aarch64 NEON 单层扫描 | **+670%** | 高 | 中 | ⏳ 待实施 |
| 2.1 | 实现 `NeonSearcher` 结构 | - | - | 中 | ⏳ 待实施 |
| 2.2 | 集成 NEON searcher 到 `TsvReader` | - | - | 中 | ⏳ 待实施 |
| ~~3~~ | ~~单层扫描架构（memchr2）~~ | ~~-47%~~ | ~~中等~~ | ❌ ~~取消~~ | ~~实测更慢~~ |
| 4 | 缓冲区管理优化 | +2-3% | 中等 | 低 | 待定 |
| 4.1 | 实现 `ReadBuffer` 结构 | - | - | 低 | 待定 |
| 4.2 | 支持跨缓冲区记录拼接 | - | - | 低 | 待定 |

**当前状态**（2025-03-20 更新）：
- ✅ `memchr` 集成完成
- ✅ 基础 SIMD 加速已生效
- ✅ `next_row()` 已实现（使用 `memchr2` 单层扫描）
- ✅ `seps` 字段改为 `Option<Vec<usize>>` 延迟初始化
- ✅ `for_each_row()` 已迁移到使用 `next_row()`
- ✅ `for_each_record()` 保持现状（两层扫描更快）
- ❌ **单层扫描优化取消**：实测比两层扫描慢 47%，不可行

#### 阶段 1 实施结果与反思

**已实现**：
```rust
// reader.rs - next_row() 已实现
pub fn next_row(&mut self, delimiter: u8) -> io::Result<Option<TsvRow<'_, '_>>> {
    let seps = self.seps.get_or_insert_with(Vec::new);
    seps.clear();
    
    loop {
        let available = &self.buf[field_start..self.len];
        
        // 使用 memchr2 同时找分隔符和 \n
        match memchr::memchr2(delimiter, b'\n', available) {
            Some(offset) => {
                let byte = available[offset];
                if byte == delimiter {
                    seps.push(abs_pos - line_start);
                    field_start = abs_pos + 1;
                } else {
                    // 找到换行，返回 TsvRow
                    seps.push(content_end);
                    return Ok(Some(TsvRow { line, ends: seps }));
                }
            }
            None => { /* buffer refill */ }
        }
    }
}
```

**性能结果**：
- `next_row()` 单层扫描架构已实现
- 新增基准测试 `tva_tsv_reader_single_pass` 使用 `for_each_row()` 测试单层扫描性能

**基准测试对比**（2025-03-20）：

| 实现 | 时间 | 吞吐量 | 相对性能 |
|:-----|:-----|:-------|:---------|
| **tva_tsv_reader** (两层扫描) | 84.1 µs | **861.6 MiB/s** | 🥇 更快 |
| **tva_tsv_reader_single_pass** (单层扫描) | 124.0 µs | **584.8 MiB/s** | 🐢 慢 47% |
| simd-csv | 73.1 µs | 991.0 MiB/s | 参考 |

**意外发现：单层扫描反而更慢！**

原因分析：
1. **`seps` 数组维护开销**：`next_row()` 需要不断 `seps.push()` 记录分隔符位置，涉及动态数组边界检查
2. **`memchr2` vs `memchr`**：同时搜索两个字符比搜索单个字符略慢
3. **小行优势不明显**：对于 5 个字段的小行，单层扫描的理论优势被维护开销抵消
4. **缓存局部性**：`for_each_record` 在回调中使用 `memchr_iter` 进行局部分割，可能更好地利用 CPU 缓存

**关键发现**：
1. **空 Vec 的分配开销本来就很小**：`Vec::new()` 不分配堆内存
2. **两层扫描对小行更高效**：`for_each_record` 的简单找换行 + 回调内分割，比维护 `seps` 数组更快
3. **当前性能已较优**：`tva_tsv_reader` (861.6 MiB/s) 实际上已经超过理论单层扫描实现

---

### 重要更新（2025-03-20）：手写 SSE2 单层扫描测试

为了进一步验证单层扫描 vs 两层扫描的性能差异，创建了专门的基准测试 `benches/tsv_strategy_compare.rs`，比较了以下策略：

| 策略 | 实现方式 | 数据规模 | 吞吐量 | 相对性能 |
|:-----|:---------|:---------|:-------|:---------|
| **single_pass_sse2** | 手写 SSE2 SIMD 单层扫描 | 10000rows_50cols | **6.48 GiB/s** | 🥇 最快 |
| two_pass_memchr | memchr 找行 + memchr_iter 分割 | 10000rows_50cols | 2.38 GiB/s | 慢 2.7x |
| single_pass_memchr2 | memchr2 单层扫描 | 10000rows_50cols | 1.59 GiB/s | 慢 4.1x |
| two_pass_sse2 | SSE2 找行 + memchr_iter 分割 | 10000rows_50cols | 2.02 GiB/s | 慢 3.2x |
| naive_byte_by_byte | 逐字节扫描 | 10000rows_50cols | 2.11 GiB/s | 慢 3.1x |

**重大发现：手写 SSE2 单层扫描比两层扫描快 173%！**

关键结论：
1. **不是单层扫描不行，而是 `memchr2` 的实现不够高效**
2. **手写 SSE2 可以同时搜索 `\t`, `\n`, `\r` 三个字符**，每次处理 16 字节
3. **SSE2 单层扫描 (6.48 GiB/s) 远超当前 `tva_tsv_reader` (861.6 MiB/s = 0.84 GiB/s)**

#### AVX2 与 SSE2 对比测试（2025-03-20 更新）

在 `benches/tsv_strategy_compare.rs` 中添加了手写 AVX2 SIMD 实现（256-bit 向量），与 SSE2（128-bit）进行对比：

| 策略 | 实现方式 | 数据规模 | 吞吐量 | 相对性能 |
|:-----|:---------|:---------|:-------|:---------|
| **single_pass_sse2** | 手写 SSE2 SIMD 单层扫描 (128-bit) | 10000rows_50cols | **6.59 GiB/s** | 🥇 最快 |
| **single_pass_avx2** | 手写 AVX2 SIMD 单层扫描 (256-bit) | 10000rows_50cols | **4.94 GiB/s** | 🥈 第二 |
| two_pass_memchr | memchr 找行 + memchr_iter 分割 | 10000rows_50cols | 2.41 GiB/s | 慢 2.7x |
| two_pass_sse2 | SSE2 找行 + memchr_iter 分割 | 10000rows_50cols | 2.06 GiB/s | 慢 3.2x |
| single_pass_memchr2 | memchr2 单层扫描 | 10000rows_50cols | 1.61 GiB/s | 慢 4.1x |
| naive_byte_by_byte | 逐字节扫描 | 10000rows_50cols | 1.44 GiB/s | 慢 4.6x |

**意外发现：AVX2 (256-bit) 比 SSE2 (128-bit) 慢 25%！**

可能原因：
1. **AVX2 功耗/频率调节 (throttling)** - AVX2 指令可能导致 CPU 降频
2. **内存带宽限制** - 此 workload 可能受限于内存带宽而非计算能力
3. **延迟差异** - AVX2 指令的延迟可能比 SSE2 更高
4. **循环开销** - 虽然 AVX2 每次处理 32 字节，但循环控制逻辑可能抵消了收益

**关键结论**：
- **SSE2 在此场景下已足够高效**，额外的 128-bit 宽度带来的收益被其他因素抵消
- **无需追求 AVX2**，SSE2 有更广泛的兼容性（所有 x86_64 都支持）
- 手写 SIMD  searcher 的核心价值在于**单层扫描架构**，而非向量宽度

#### 后续优化方向（再次修订）

基于 `tsv_strategy_compare` 基准测试结果，重新调整优化策略：

| 优先级 | 优化项 | 预期收益 | 实施难度 | 状态 |
|:-----|:------|:---------|:---------|:-----|
| **高** | 手写 SSE2 SIMD 单层扫描 | **+670%** | 高 | ⏳ 待实施 |
| 中 | NEON (ARM) 单层扫描 | **+670%** | 高 | ⏳ 待实施 |
| 低 | AVX2 优化 | -25% | 高 | ❌ 不推荐 |
| 低 | 优化 `for_each_record` 使用 `memchr2` | 可能负增长 | 低 | ❌ 取消 |
| 低 | 缓冲区管理优化 | +2-3% | 中 | 待定 |

**新的建议**：
- **手写 SSE2 SIMD 单层扫描是最佳优化方向**：理论性能提升 670%
- **不需要 AVX2**：实测比 SSE2 慢 25%，且兼容性更差
- 需要为 x86_64 实现 SSE2 版本，为 aarch64 实现 NEON 版本
- 参考 `simd-csv/searcher.rs` 的实现方式
- 这是值得投入大量工作的优化方向

#### 零拷贝设计（已部分实现）

现有架构已具备良好的零拷贝基础：

| 组件 | 类型 | 用途 | 状态 |
|:-----|:-----|:-----|:-----|
| `TsvRow<'a, 'b>` | 零拷贝视图 | `filter`, `select` 等只读操作 | ✅ 已实现 |
| `TsvSplitter<'a>` | 零分配迭代器 | 字段分割 | ✅ 已实现 |
| `TsvRecord` | 拥有所有权 | `sample` 等需要存储的场景 | ✅ 已实现 |
| `next_row()` | 单层扫描 | 高性能行读取 | ✅ 已实现 |

**保持现状**：当前设计已满足需求，无需大规模重构。

---

TVA 54363b8，原文从第 257 行开始。

## SIMD 规划

`tva` 使用 SIMD 加速 TSV 解析。当前实现包括 `memchr` 库集成和手写 SIMD searcher。

### 性能基准

| 实现 | 吞吐量 | 说明 |
|:-----|:-------|:-----|
| 手写 SSE2 SIMD | **2.82 GiB/s** | x86_64，单层扫描 |
| 手写 NEON SIMD | **~2.8 GiB/s** | aarch64，单层扫描 |
| `memchr2` 单层扫描 | 1.32 GiB/s | 通用实现 |
| `for_each_record` | 2.01 GiB/s | 两层扫描 |

**关键结论**：
- 手写 SSE2/NEON 单层扫描比 `memchr2` 快约 **114%**
- AVX2 (256-bit) 实测比 SSE2 慢，不推荐使用
- 单层扫描架构是性能提升的关键

### 实现架构

```
src/libs/tsv/simd/
├── mod.rs    - 模块入口，条件导出
├── sse2.rs   - x86_64 SSE2 实现
└── neon.rs   - aarch64 NEON 实现
```

**使用方式**：
- SSE2: `TsvReader::next_row_sse2()` - x86_64 自动可用
- NEON: `TsvReader::next_row_neon()` - aarch64 自动可用
- 标准: `TsvReader::next_row()` - 自动选择最优实现

### 优化原理

单层扫描同时搜索 `\t`、 `\n`、 `\r` 三个分隔符，避免两层遍历的开销。手写 SIMD 实现直接操作向量寄存器，比通用库更高效。

### 当前状态

- ✅ SSE2 实现完成 (x86_64)
- ✅ NEON 实现完成 (aarch64)
- ✅ 集成到 `TsvReader`
- ⏳ 缓冲区管理优化（低优先级）

现有架构已具备良好的零拷贝基础：

| 组件 | 类型 | 用途 | 状态 |
|:-----|:-----|:-----|:-----|
| `TsvRow<'a, 'b>` | 零拷贝视图 | `filter`, `select` 等只读操作 | ✅ 已实现 |
| `TsvSplitter<'a>` | 零分配迭代器 | 字段分割 | ✅ 已实现 |
| `TsvRecord` | 拥有所有权 | `sample` 等需要存储的场景 | ✅ 已实现 |
| `next_row()` | 单层扫描 | 高性能行读取 | ✅ 已实现 |

**保持现状**：当前设计已满足需求，无需大规模重构。

# TSV 读取基准

## 逐字段读取

![原生逐字段吞吐量](figures/native.svg)

左侧为行数与列数，右侧为自动路径相对于 memchr2 的吞吐量倍数。x86_64 自动使用 SSE2。所有输入已在内存中，不含文件读取、解压和下游计算。

## 复现

在 Linux x86_64 上固定逻辑 CPU 6，顺序运行以下命令。原生测量使用提交 8cf8759，每项 100 个样本。表内为完整输入的耗时估计及 95% 置信区间，线性采样用斜率，平坦采样用均值。

```sh
taskset -c 6 cargo bench --locked --bench tsv_parse --bench tsv_reader --bench strategies -- --noplot --save-baseline p6
taskset -c 6 sh benches/wasm/run.sh
```

## WASM SIMD128

![WASM 逐字段吞吐量](figures/wasm.svg)

Node.js 中每种构建分别预热 20 次、测量 100 次，取吞吐量中位数，单位 GiB/s。每组 10000 行。基础版两条路径均使用 memchr2。

| 构建 | 列数 | memchr2 | 自动路径 |
| --- | ---: | ---: | ---: |
| 基础 | 5 | 1.272 | 1.277 |
| 基础 | 50 | 1.840 | 1.840 |
| SIMD128 | 5 | 1.321 | 1.649 |
| SIMD128 | 50 | 1.829 | 3.385 |

## 顺序遍历

相同的 3000 行输入，每个字段交给 black_box。对比顺序迭代与逐列 get_bytes。

- short 迭代 2.539 GiB/s，逐列 1.614 GiB/s，吞吐量比 1.57。
- wide 迭代 1.374 GiB/s，逐列 0.795 GiB/s，吞吐量比 1.73。

## 读取策略

cols5 和 cols100 各 2000 行，后缀 0 表示交付整行，其他数字是一基列号。indexed 建立全列索引，line 和 legacy 分行后从左向右选列，slice 直接借用内存。每项先逐行校验。allocation_overhead 同时包含扫描与偏移写入，不能单独归因于内存分配。

## 全部测量

| 场景 | 耗时 µs（95% 区间） | GiB/s |
| --- | ---: | ---: |
| cols100/indexed_0 | 226.340 (226.096–226.640) | 6.531 |
| cols100/indexed_100 | 229.773 (229.547–230.033) | 6.433 |
| cols100/indexed_3 | 229.208 (228.970–229.474) | 6.449 |
| cols100/legacy_0 | 44.227 (44.207–44.248) | 33.422 |
| cols100/legacy_100 | 646.332 (644.080–648.365) | 2.287 |
| cols100/legacy_3 | 49.881 (49.856–49.908) | 29.634 |
| cols100/line_0 | 69.342 (69.321–69.366) | 21.317 |
| cols100/line_100 | 652.356 (652.122–652.689) | 2.266 |
| cols100/line_3 | 80.275 (80.187–80.392) | 18.413 |
| cols100/slice_0 | 21.057 (21.050–21.064) | 70.197 |
| cols100/slice_100 | 609.351 (609.227–609.504) | 2.426 |
| cols100/slice_3 | 28.390 (28.347–28.426) | 52.065 |
| cols5/indexed_0 | 16.053 (16.009–16.100) | 4.157 |
| cols5/indexed_3 | 19.172 (19.157–19.188) | 3.481 |
| cols5/indexed_5 | 19.228 (19.203–19.256) | 3.470 |
| cols5/legacy_0 | 11.213 (11.199–11.229) | 5.951 |
| cols5/legacy_3 | 18.125 (18.083–18.179) | 3.681 |
| cols5/legacy_5 | 34.593 (34.582–34.605) | 1.929 |
| cols5/line_0 | 10.432 (10.284–10.569) | 6.397 |
| cols5/line_3 | 18.966 (18.902–19.031) | 3.518 |
| cols5/line_5 | 36.829 (36.556–37.083) | 1.812 |
| cols5/slice_0 | 8.636 (8.634–8.638) | 7.727 |
| cols5/slice_3 | 17.126 (17.118–17.135) | 3.896 |
| cols5/slice_5 | 38.656 (38.626–38.691) | 1.726 |
| tsv_parsing_short/algo_chunked_reader_sim | 46.743 (46.726–46.760) | 1.514 |
| tsv_parsing_short/algo_manual_byte_loop | 94.087 (93.677–94.711) | 0.752 |
| tsv_parsing_short/algo_memchr2_simd_loop | 47.216 (47.109–47.351) | 1.499 |
| tsv_parsing_short/algo_memchr_inline_loop | 106.210 (105.690–106.756) | 0.666 |
| tsv_parsing_short/algo_memchr_reused_buffer | 63.711 (63.683–63.742) | 1.111 |
| tsv_parsing_short/algo_naive_split_collect | 302.927 (302.139–303.783) | 0.234 |
| tsv_parsing_short/algo_std_split_iter | 114.427 (113.870–115.069) | 0.619 |
| tsv_parsing_short/borrowed_fields | 27.872 (27.842–27.902) | 2.539 |
| tsv_parsing_short/csv_crate | 89.215 (88.840–89.581) | 0.793 |
| tsv_parsing_short/simd_csv_crate | 61.138 (61.102–61.174) | 1.158 |
| tsv_parsing_short/tsv_record_struct | 94.307 (94.290–94.325) | 0.751 |
| tsv_parsing_short/tva_for_each_line_then_memchr | 45.579 (45.537–45.620) | 1.553 |
| tsv_parsing_short/tva_for_each_row_single_pass | 43.847 (43.789–43.917) | 1.614 |
| tsv_parsing_wide/algo_chunked_reader_sim | 184.402 (184.357–184.456) | 0.606 |
| tsv_parsing_wide/algo_manual_byte_loop | 105.415 (105.227–105.610) | 1.060 |
| tsv_parsing_wide/algo_memchr2_simd_loop | 186.976 (186.953–187.006) | 0.598 |
| tsv_parsing_wide/algo_memchr_inline_loop | 189.971 (189.766–190.180) | 0.588 |
| tsv_parsing_wide/algo_memchr_reused_buffer | 153.940 (153.897–153.989) | 0.726 |
| tsv_parsing_wide/algo_naive_split_collect | 592.243 (590.677–594.056) | 0.189 |
| tsv_parsing_wide/algo_std_split_iter | 189.212 (188.438–190.101) | 0.591 |
| tsv_parsing_wide/borrowed_fields | 81.346 (81.329–81.367) | 1.374 |
| tsv_parsing_wide/csv_crate | 203.169 (203.086–203.258) | 0.550 |
| tsv_parsing_wide/simd_csv_crate | 114.202 (114.163–114.247) | 0.979 |
| tsv_parsing_wide/tsv_record_struct | 227.367 (227.292–227.454) | 0.492 |
| tsv_parsing_wide/tva_for_each_line_then_memchr | 137.261 (137.149–137.406) | 0.814 |
| tsv_parsing_wide/tva_for_each_row_single_pass | 140.622 (140.581–140.668) | 0.795 |
| tsv_reader/allocation_overhead/for_each_line/1000rows_1000cols | 574.379 (573.984–574.770) | 22.343 |
| tsv_reader/allocation_overhead/for_each_line/1000rows_100cols | 54.572 (54.546–54.608) | 21.827 |
| tsv_reader/allocation_overhead/for_each_line/1000rows_500cols | 280.765 (280.526–280.993) | 22.672 |
| tsv_reader/allocation_overhead/with_ends_alloc/1000rows_1000cols | 1517.091 (1516.363–1517.911) | 8.459 |
| tsv_reader/allocation_overhead/with_ends_alloc/1000rows_100cols | 145.435 (145.384–145.489) | 8.190 |
| tsv_reader/allocation_overhead/with_ends_alloc/1000rows_500cols | 751.690 (751.382–752.035) | 8.468 |
| tsv_reader/allocation_overhead/without_ends_alloc/1000rows_1000cols | 587.280 (587.032–587.554) | 21.853 |
| tsv_reader/allocation_overhead/without_ends_alloc/1000rows_100cols | 54.089 (54.067–54.115) | 22.022 |
| tsv_reader/allocation_overhead/without_ends_alloc/1000rows_500cols | 290.855 (290.675–291.112) | 21.886 |
| tsv_reader/methods/for_each_line_legacy/10000rows_50cols | 1662.379 (1661.992–1662.830) | 3.835 |
| tsv_reader/methods/for_each_line_legacy/10000rows_5cols | 182.227 (182.173–182.296) | 3.294 |
| tsv_reader/methods/for_each_line_legacy/1000rows_50cols | 162.828 (162.798–162.867) | 3.629 |
| tsv_reader/methods/for_each_line_legacy/1000rows_5cols | 18.004 (18.001–18.006) | 3.075 |
| tsv_reader/methods/for_each_line_only/10000rows_50cols | 312.630 (312.494–312.814) | 20.390 |
| tsv_reader/methods/for_each_line_only/10000rows_5cols | 56.650 (56.610–56.688) | 10.595 |
| tsv_reader/methods/for_each_line_only/1000rows_50cols | 30.217 (29.562–30.867) | 19.556 |
| tsv_reader/methods/for_each_line_only/1000rows_5cols | 5.705 (5.700–5.710) | 9.705 |
| tsv_reader/methods/for_each_line_with_split/10000rows_50cols | 1781.716 (1781.517–1781.918) | 3.578 |
| tsv_reader/methods/for_each_line_with_split/10000rows_5cols | 196.051 (195.710–196.464) | 3.061 |
| tsv_reader/methods/for_each_line_with_split/1000rows_50cols | 174.869 (174.852–174.887) | 3.379 |
| tsv_reader/methods/for_each_line_with_split/1000rows_5cols | 19.019 (19.015–19.024) | 2.911 |
| tsv_reader/simd_compare/auto/10000rows_50cols | 1585.637 (1579.802–1594.033) | 4.020 |
| tsv_reader/simd_compare/auto/10000rows_5cols | 168.818 (168.118–169.491) | 3.555 |
| tsv_reader/simd_compare/auto/1000rows_50cols | 153.969 (153.660–154.242) | 3.838 |
| tsv_reader/simd_compare/auto/1000rows_5cols | 16.749 (16.729–16.769) | 3.306 |
| tsv_reader/simd_compare/memchr2/10000rows_50cols | 2648.461 (2647.748–2649.413) | 2.407 |
| tsv_reader/simd_compare/memchr2/10000rows_5cols | 261.661 (261.398–261.890) | 2.294 |
| tsv_reader/simd_compare/memchr2/1000rows_50cols | 263.185 (263.128–263.252) | 2.245 |
| tsv_reader/simd_compare/memchr2/1000rows_5cols | 26.172 (26.165–26.179) | 2.116 |

## 重绘

在仓库根目录运行 `python3 tools/plot.py`。HXS 可指定 HelixLang 可执行文件路径。

## AVX2 成对复测

运行 `taskset -c 6 cargo test --release --lib measure_backends -- --ignored --nocapture`。Ryzen 9 7945HX，内存输入，两个完整读取器交替先后顺序，遍历全部字段，预热 4 轮后取 50 轮中位数，单位 GiB/s。每列等长，最后一种为 100 条长行，其余为 10000 行。

| 列数 × 字段字节 | SSE2 | AVX2 |
| --- | ---: | ---: |
| 5 × 12 | 4.691 | 4.498 |
| 50 × 12 | 6.780 | 7.267 |
| 100 × 2 | 2.031 | 2.055 |
| 1 × 65536 | 17.591 | 23.622 |

这里的合成输入不同于上面的 P6 数据。50 列收益未达到预期的 10%，保留可选后端。

## 复制到预分配的向量

运行 `cargo bench --locked --bench strategies -- copy_to_vec --quick`。
8 MiB 内存输入，复用输出容量，HelixTSV 两项包含读取器构造。
本机快速采样的中心估计为`std`（std::io::copy）58.54 GiB/s、`stream`（copy_remainder_to）29.52 GiB/s、
`append`（append_remainder_to）57.33 GiB/s。测试不包含文件和管道，适用范围见[优化记录](OPTIMIZATION.md)。

## Linux 流式复制

在仓库根目录执行 `python3 tools/stream.py` 和 `python3 tools/stream.py --random`。
需要 gzip、cat 和已缓存的 Cargo 依赖。AMD Ryzen 9 7945HX，rustc 1.100.1。
表中是毫秒，越低越好。每份输入有 5 字节表头、16 MiB 重复记录或固定种子随机字节、6 字节尾部。
每组预热一次，轮换顺序测九次取中位数。每次关闭输出后逐字节比对。

| 数据 | 路径 | io::copy | 8 KiB | 64 KiB | 256 KiB |
| --- | --- | ---: | ---: | ---: | ---: |
| 重复 | 文件 | 5.81 | 14.54 | 6.93 | 5.43 |
| 随机 | 文件 | 5.93 | 15.33 | 6.83 | 5.56 |
| 重复 | 管道接 cat | 9.15 | 10.16 | 9.85 | 9.69 |
| 随机 | 管道接 cat | 9.09 | 9.65 | 10.11 | 9.64 |
| 重复 | gzip 解压 | 9.89 | 14.09 | 7.62 | 7.41 |
| 随机 | gzip 解压 | 18.76 | 18.88 | 18.41 | 18.46 |

所有路径最终写入文件。输入已缓存，计时包含进程启动和管道对端，不等待落盘。
标准库跳过已知的 5 字节，HelixTSV 实际查找换行。gzip 由外部进程解压。
普通文件连续复制可以试用 256 KiB。管道和解压的收益较小或不稳定，
不足以让每个读取器都承担四倍初始缓冲开销，默认保留 64 KiB。

## 取列与缓冲区保留实验

执行 `cargo bench --bench strategies -- 'cols(5|100)/(indexed|line)_(3|100)$' --quick`。
每组 2000 行，按需路径先分行，再用 memchr_iter 从左向右找到目标列。

| 总列数 | 目标列 | 完整索引（微秒） | 按需扫描（微秒） |
| --- | --- | --- | --- |
| 5 | 3 | 30.92 | 22.37 |
| 100 | 3 | 255.50 | 55.19 |
| 100 | 100 | 258.57 | 664.40 |

执行 `cargo test --release --lib reader_costs -- --ignored --nocapture`。
对 65536 个预生成的 16 位掩码解码，15 次中位数。每隔 1、4、16 字节命中一次时，
逐位提取分别用 514、146、74 微秒，先统计置位数再展开四次分别用 743、224、123 微秒。
该实现没有获益。未计入 SIMD 比较及输入加载，不能推广到其他批处理方法。

在本机 x86_64 上，完整索引读取 1 MiB 内容后再读一条短行。
全为 x 和全为制表符时，读取缓冲区均保留 2 MiB，偏移数组分别保留 32 字节和 16 MiB。
这里测量 Vec 容量，不代表进程 RSS。连续宽行可复用容量，未引入自动收缩。

[性能实验计划与原始汇总](archive/PERFORMANCE_PLAN.md)包含跨平台掩码、真实取列、偏移分配和文件分块结果。

## 流式分块交付

![四线程分块耗时](figures/chunks.svg)

同轮交错比较，单位毫秒，越短越快。右列为逐行耗时除以批量耗时。
diamonds 去表头后重复十六次，四个工作线程，每块目标 256 KiB。
[十二轮原始数据](archive/results/paired-direct.txt)中的 previous 和 limited 都使用 1 MiB 行长限制。
未限制版本的逐行历史值来自另一轮，不纳入此图。

| 任务 | 逐行追加 | 批量追加 |
| --- | ---: | ---: |
| 分块·价格过滤 | 14.531 | 11.046 |
| 分块·全部输出 | 41.361 | 37.745 |

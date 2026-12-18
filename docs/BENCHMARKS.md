# TSV 读取基准

两组 Criterion 基准都测量 HelixTSV。为便于比较历次运行，部分用例沿用 tva_ 前缀。数据在内存中生成，计时不包括文件系统、解压和下游求值。

| 组 | 测量内容 |
| --- | --- |
| tsv_parsing_short、wide | 3000 行，分别为 5 列和 20 列。比较 CSV 解析器、字符串拆分、字节循环、memchr、记录复用与读取器 |
| simd_compare | 1000 或 10000 行，5 或 50 列，对照 memchr2、平台 SIMD 和自动选择 |
| methods | 比较只取行和取行后再拆列的成本 |
| allocation_overhead | 比较记录所有字段位置、用输入中不存在的分隔符和只读行。差值包含扫描和写入偏移量的时间，不能直接当作分配耗时 |

## 逐字段读取

![原生 SSE2 在 5 列时达到 memchr2 的 1.40–1.50 倍，50 列时达到 1.68–1.72 倍](figures/native.svg)

右侧倍数为自动路径吞吐量除以同组 memchr2 吞吐量。原生 x86_64 自动选择 SSE2。相同行数下，50 列输入的相对收益高于 5 列输入。[查看 WASM 对照](#wasm-simd128)。

## 复现

```sh
cargo bench --bench tsv_parse --bench tsv_reader -- --test
cargo bench --bench tsv_parse --bench tsv_reader -- --quick --noplot
cargo bench --bench tsv_reader -- simd_compare --save-baseline before
cargo bench --bench tsv_reader -- simd_compare --baseline before
```

第一条逐项检查能否运行。第二条用于快速测量。后两条分别在修改前后运行，保留同一台机器的 target/criterion 目录。比较时使用相同输入和相同工作量。只查找换行符的用例不能代替完整分列。

## 完整采样

Linux x86_64，AMD Ryzen 9 7945HX，rustc 1.100.1，Criterion 0.8.2，固定逻辑 CPU 6。每项预热 3 秒，解析组目标测量 8 秒，读取器组 5 秒。57 项各 100 个样本。读取错误直接终止，读取器核对行数，分块扫描不再额外消费块末空字段。

```sh
taskset -c 6 cargo bench --bench tsv_parse --bench tsv_reader -- --noplot --save-baseline full
```

时间为每次处理完整输入的微秒数，线性采样用斜率，平坦采样用均值，括号为 95% 置信区间。异常样本按 Criterion 标记计数，未手动剔除。CSV 对照消费记录，部分算法逐字段消费，不能据此直接比较完整命令性能。早期扫描原型的结果见[优化历程](OPTIMIZATION.md)。

### 全部测量

| 用例 | 耗时 µs（95% 区间） | GiB/s | 异常样本数 |
| --- | ---: | ---: | ---: |
| tsv_parsing_short/algo_chunked_reader_sim | 46.802 (46.783–46.819) | 1.512 | 0 |
| tsv_parsing_short/algo_manual_byte_loop | 89.817 (89.476–90.158) | 0.788 | 1 |
| tsv_parsing_short/algo_memchr2_simd_loop | 46.847 (46.840–46.856) | 1.511 | 9 |
| tsv_parsing_short/algo_memchr_inline_loop | 102.768 (102.662–102.861) | 0.689 | 1 |
| tsv_parsing_short/algo_memchr_reused_buffer | 64.783 (64.734–64.837) | 1.093 | 4 |
| tsv_parsing_short/algo_naive_split_collect | 281.651 (281.377–281.941) | 0.251 | 1 |
| tsv_parsing_short/algo_std_split_iter | 107.030 (106.777–107.285) | 0.661 | 1 |
| tsv_parsing_short/csv_crate | 83.621 (83.492–83.764) | 0.846 | 0 |
| tsv_parsing_short/simd_csv_crate | 53.400 (53.368–53.436) | 1.325 | 2 |
| tsv_parsing_short/tsv_record_struct | 94.179 (94.151–94.215) | 0.752 | 4 |
| tsv_parsing_short/tva_for_each_line_then_memchr | 43.596 (43.585–43.608) | 1.624 | 3 |
| tsv_parsing_short/tva_for_each_row_single_pass | 26.411 (26.378–26.446) | 2.680 | 4 |
| tsv_parsing_wide/algo_chunked_reader_sim | 184.938 (184.893–184.994) | 0.604 | 6 |
| tsv_parsing_wide/algo_manual_byte_loop | 105.475 (105.323–105.640) | 1.060 | 3 |
| tsv_parsing_wide/algo_memchr2_simd_loop | 189.543 (188.773–190.253) | 0.590 | 24 |
| tsv_parsing_wide/algo_memchr_inline_loop | 188.256 (188.171–188.346) | 0.594 | 3 |
| tsv_parsing_wide/algo_memchr_reused_buffer | 155.086 (155.035–155.137) | 0.721 | 3 |
| tsv_parsing_wide/algo_naive_split_collect | 537.732 (535.671–541.733) | 0.208 | 1 |
| tsv_parsing_wide/algo_std_split_iter | 181.957 (181.660–182.294) | 0.614 | 2 |
| tsv_parsing_wide/csv_crate | 203.377 (203.321–203.436) | 0.550 | 6 |
| tsv_parsing_wide/simd_csv_crate | 113.472 (113.442–113.507) | 0.985 | 11 |
| tsv_parsing_wide/tsv_record_struct | 228.405 (228.243–228.608) | 0.489 | 0 |
| tsv_parsing_wide/tva_for_each_line_then_memchr | 137.146 (136.962–137.388) | 0.815 | 2 |
| tsv_parsing_wide/tva_for_each_row_single_pass | 78.000 (77.973–78.030) | 1.433 | 5 |
| tsv_reader/allocation_overhead/for_each_line/1000rows_1000cols | 621.355 (621.058–621.742) | 20.654 | 9 |
| tsv_reader/allocation_overhead/for_each_line/1000rows_100cols | 54.292 (54.263–54.334) | 21.940 | 9 |
| tsv_reader/allocation_overhead/for_each_line/1000rows_500cols | 286.263 (286.198–286.330) | 22.237 | 3 |
| tsv_reader/allocation_overhead/with_ends_alloc/1000rows_1000cols | 1781.713 (1772.665–1796.844) | 7.203 | 11 |
| tsv_reader/allocation_overhead/with_ends_alloc/1000rows_100cols | 147.170 (147.143–147.201) | 8.094 | 4 |
| tsv_reader/allocation_overhead/with_ends_alloc/1000rows_500cols | 783.175 (782.940–783.440) | 8.128 | 5 |
| tsv_reader/allocation_overhead/without_ends_alloc/1000rows_1000cols | 637.278 (636.939–637.679) | 20.138 | 9 |
| tsv_reader/allocation_overhead/without_ends_alloc/1000rows_100cols | 54.433 (54.407–54.460) | 21.883 | 6 |
| tsv_reader/allocation_overhead/without_ends_alloc/1000rows_500cols | 290.739 (290.665–290.820) | 21.895 | 4 |
| tsv_reader/methods/for_each_line_legacy/10000rows_50cols | 1659.092 (1658.866–1659.382) | 3.842 | 3 |
| tsv_reader/methods/for_each_line_legacy/10000rows_5cols | 177.241 (177.186–177.310) | 3.386 | 6 |
| tsv_reader/methods/for_each_line_legacy/1000rows_50cols | 162.720 (162.703–162.738) | 3.632 | 2 |
| tsv_reader/methods/for_each_line_legacy/1000rows_5cols | 17.848 (17.844–17.852) | 3.102 | 5 |
| tsv_reader/methods/for_each_line_only/10000rows_50cols | 301.743 (301.660–301.838) | 21.125 | 6 |
| tsv_reader/methods/for_each_line_only/10000rows_5cols | 56.061 (56.035–56.087) | 10.706 | 2 |
| tsv_reader/methods/for_each_line_only/1000rows_50cols | 26.794 (26.784–26.807) | 22.054 | 6 |
| tsv_reader/methods/for_each_line_only/1000rows_5cols | 5.733 (5.731–5.734) | 9.658 | 6 |
| tsv_reader/methods/for_each_line_with_split/10000rows_50cols | 1716.573 (1716.071–1717.213) | 3.713 | 8 |
| tsv_reader/methods/for_each_line_with_split/10000rows_5cols | 188.910 (188.858–188.967) | 3.177 | 3 |
| tsv_reader/methods/for_each_line_with_split/1000rows_50cols | 167.743 (167.724–167.763) | 3.523 | 12 |
| tsv_reader/methods/for_each_line_with_split/1000rows_5cols | 18.391 (18.388–18.394) | 3.011 | 3 |
| tsv_reader/simd_compare/auto/10000rows_50cols | 1624.641 (1624.087–1625.316) | 3.924 | 10 |
| tsv_reader/simd_compare/auto/10000rows_5cols | 184.363 (184.306–184.434) | 3.255 | 7 |
| tsv_reader/simd_compare/auto/1000rows_50cols | 157.335 (157.299–157.373) | 3.756 | 5 |
| tsv_reader/simd_compare/auto/1000rows_5cols | 17.492 (17.470–17.523) | 3.165 | 9 |
| tsv_reader/simd_compare/memchr2/10000rows_50cols | 2730.072 (2728.719–2731.439) | 2.335 | 0 |
| tsv_reader/simd_compare/memchr2/10000rows_5cols | 258.070 (257.794–258.396) | 2.326 | 19 |
| tsv_reader/simd_compare/memchr2/1000rows_50cols | 270.166 (269.972–270.343) | 2.187 | 0 |
| tsv_reader/simd_compare/memchr2/1000rows_5cols | 26.293 (26.239–26.352) | 2.106 | 0 |
| tsv_reader/simd_compare/sse2/10000rows_50cols | 1552.232 (1545.042–1567.331) | 4.107 | 9 |
| tsv_reader/simd_compare/sse2/10000rows_5cols | 174.540 (174.492–174.592) | 3.439 | 6 |
| tsv_reader/simd_compare/sse2/1000rows_50cols | 157.495 (157.375–157.627) | 3.752 | 10 |
| tsv_reader/simd_compare/sse2/1000rows_5cols | 17.282 (17.268–17.297) | 3.204 | 2 |

## WASM SIMD128

运行 `taskset -c 6 sh benches/wasm/run.sh`。Node.js 24.22.2 分别加载基础版和启用 +simd128 的模块。每版先对照逐行字节和字段偏移，再在模块内部生成 10000 行输入。逐字段访问，核对字段总数，交替执行两条路径，各预热 20 次并取随后 100 次吞吐量的中位数。单位为 GiB/s。

![WASM 基础版两条路径接近，启用 SIMD128 后分别达到 1.43 和 1.82 倍](figures/wasm.svg)

| 构建 | 列数 | memchr2 | 自动路径 |
| --- | ---: | ---: | ---: |
| 基础 | 5 | 1.672 | 1.671 |
| 基础 | 50 | 1.985 | 1.985 |
| SIMD128 | 5 | 1.728 | 2.466 |
| SIMD128 | 50 | 1.869 | 3.407 |

基础版两列均调用 memchr2。启用 SIMD128 后，自动路径使用手写扫描器。选择发生在编译时。测试不包含浏览器文件读取和 JS 数据传输。


## 重绘

在仓库根目录运行 `python3 tools/plot.py`。脚本读取本页两张数据表，将 HelixLang 源码和 SVG 写入 `docs/figures/`。默认使用相邻仓库的 `helixlang/target/release/hxs`，也可用环境变量 HXS 指定可执行文件路径。原生和 WASM 采用不同采样方法，倍数只在各自组内比较。

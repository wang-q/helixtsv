# TSV 读取基准

两组 Criterion 基准都测量 HelixTSV。为便于比较历次运行，部分用例沿用 tva_ 前缀。数据在内存中生成，计时不包括文件系统、解压和下游求值。

| 组 | 测量内容 |
| --- | --- |
| tsv_parsing_short/algo_chunked_reader_sim | 47.211 (47.129–47.310) | 1.499 | 10 |
| tsv_parsing_short/algo_manual_byte_loop | 94.671 (94.500–94.861) | 0.748 | 1 |
| tsv_parsing_short/algo_memchr2_simd_loop | 47.233 (47.164–47.323) | 1.499 | 13 |
| tsv_parsing_short/algo_memchr_inline_loop | 93.678 (93.307–94.092) | 0.756 | 10 |
| tsv_parsing_short/algo_memchr_reused_buffer | 62.485 (62.444–62.527) | 1.133 | 5 |
| tsv_parsing_short/algo_naive_split_collect | 284.254 (277.661–292.261) | 0.249 | 10 |
| tsv_parsing_short/algo_std_split_iter | 101.029 (100.874–101.180) | 0.701 | 3 |
| tsv_parsing_short/csv_crate | 83.830 (83.777–83.888) | 0.844 | 4 |
| tsv_parsing_short/simd_csv_crate | 53.197 (53.171–53.229) | 1.331 | 0 |
| tsv_parsing_short/tsv_record_struct | 93.810 (93.780–93.842) | 0.755 | 12 |
| tsv_parsing_short/tva_for_each_line_then_memchr | 44.140 (44.133–44.149) | 1.604 | 5 |
| tsv_parsing_short/tva_for_each_row_single_pass | 42.164 (41.974–42.371) | 1.679 | 14 |
| tsv_parsing_wide/algo_chunked_reader_sim | 184.637 (184.511–184.807) | 0.605 | 10 |
| tsv_parsing_wide/algo_manual_byte_loop | 109.577 (109.442–109.717) | 1.020 | 4 |
| tsv_parsing_wide/algo_memchr2_simd_loop | 186.802 (186.786–186.820) | 0.598 | 2 |
| tsv_parsing_wide/algo_memchr_inline_loop | 183.411 (183.126–183.722) | 0.609 | 8 |
| tsv_parsing_wide/algo_memchr_reused_buffer | 158.947 (158.754–159.337) | 0.703 | 8 |
| tsv_parsing_wide/algo_naive_split_collect | 515.603 (515.057–516.164) | 0.217 | 3 |
| tsv_parsing_wide/algo_std_split_iter | 174.652 (174.318–175.111) | 0.640 | 9 |
| tsv_parsing_wide/csv_crate | 202.962 (202.552–203.661) | 0.551 | 2 |
| tsv_parsing_wide/simd_csv_crate | 113.650 (113.596–113.713) | 0.983 | 5 |
| tsv_parsing_wide/tsv_record_struct | 232.565 (232.476–232.692) | 0.481 | 4 |
| tsv_parsing_wide/tva_for_each_line_then_memchr | 136.333 (136.181–136.553) | 0.820 | 5 |
| tsv_parsing_wide/tva_for_each_row_single_pass | 136.818 (136.778–136.860) | 0.817 | 1 |
| tsv_reader/allocation_overhead/for_each_line/1000rows_1000cols | 621.565 (621.299–621.882) | 20.647 | 8 |
| tsv_reader/allocation_overhead/for_each_line/1000rows_100cols | 54.646 (54.554–54.816) | 21.798 | 11 |
| tsv_reader/allocation_overhead/for_each_line/1000rows_500cols | 286.560 (286.477–286.647) | 22.214 | 6 |
| tsv_reader/allocation_overhead/with_ends_alloc/1000rows_1000cols | 1720.683 (1719.727–1721.823) | 7.458 | 4 |
| tsv_reader/allocation_overhead/with_ends_alloc/1000rows_100cols | 147.099 (147.061–147.143) | 8.098 | 4 |
| tsv_reader/allocation_overhead/with_ends_alloc/1000rows_500cols | 787.699 (787.545–787.867) | 8.081 | 6 |
| tsv_reader/allocation_overhead/without_ends_alloc/1000rows_1000cols | 632.730 (632.406–633.097) | 20.283 | 4 |
| tsv_reader/allocation_overhead/without_ends_alloc/1000rows_100cols | 54.679 (54.579–54.789) | 21.785 | 8 |
| tsv_reader/allocation_overhead/without_ends_alloc/1000rows_500cols | 291.128 (290.683–291.586) | 21.865 | 14 |
| tsv_reader/methods/for_each_line_legacy/10000rows_50cols | 1661.425 (1660.527–1662.689) | 3.837 | 11 |
| tsv_reader/methods/for_each_line_legacy/10000rows_5cols | 177.744 (177.674–177.827) | 3.377 | 4 |
| tsv_reader/methods/for_each_line_legacy/1000rows_50cols | 162.411 (162.378–162.452) | 3.638 | 6 |
| tsv_reader/methods/for_each_line_legacy/1000rows_5cols | 17.856 (17.853–17.859) | 3.101 | 5 |
| tsv_reader/methods/for_each_line_only/10000rows_50cols | 303.760 (303.379–304.221) | 20.985 | 0 |
| tsv_reader/methods/for_each_line_only/10000rows_5cols | 55.929 (55.912–55.948) | 10.731 | 1 |
| tsv_reader/methods/for_each_line_only/1000rows_50cols | 26.678 (26.670–26.685) | 22.151 | 6 |
| tsv_reader/methods/for_each_line_only/1000rows_5cols | 5.731 (5.728–5.735) | 9.661 | 11 |
| tsv_reader/methods/for_each_line_with_split/10000rows_50cols | 1716.978 (1716.652–1717.347) | 3.713 | 2 |
| tsv_reader/methods/for_each_line_with_split/10000rows_5cols | 188.956 (188.904–189.009) | 3.176 | 1 |
| tsv_reader/methods/for_each_line_with_split/1000rows_50cols | 167.684 (167.643–167.733) | 3.524 | 8 |
| tsv_reader/methods/for_each_line_with_split/1000rows_5cols | 18.383 (18.378–18.391) | 3.012 | 6 |
| tsv_reader/simd_compare/auto/10000rows_50cols | 1636.467 (1636.040–1636.938) | 3.895 | 4 |
| tsv_reader/simd_compare/auto/10000rows_5cols | 188.450 (188.212–188.778) | 3.185 | 9 |
| tsv_reader/simd_compare/auto/1000rows_50cols | 158.691 (158.609–158.762) | 3.724 | 12 |
| tsv_reader/simd_compare/auto/1000rows_5cols | 19.113 (19.058–19.160) | 2.897 | 14 |
| tsv_reader/simd_compare/memchr2/10000rows_50cols | 2742.592 (2742.047–2743.175) | 2.324 | 3 |
| tsv_reader/simd_compare/memchr2/10000rows_5cols | 259.407 (259.112–259.750) | 2.314 | 19 |
| tsv_reader/simd_compare/memchr2/1000rows_50cols | 273.120 (272.991–273.264) | 2.164 | 3 |
| tsv_reader/simd_compare/memchr2/1000rows_5cols | 26.297 (26.274–26.324) | 2.105 | 19 |

## WASM SIMD128

运行 `taskset -c 6 sh benches/wasm/run.sh`。Node.js 24.22.2 分别加载基础版和启用 +simd128 的模块。每版先对照逐行字节和字段偏移，再在模块内部生成 10000 行输入。逐字段访问，核对字段总数，交替执行两条路径，各预热 20 次并取随后 100 次吞吐量的中位数。单位为 GiB/s。

![WASM 基础版两条路径接近，启用 SIMD128 后分别达到 1.43 和 1.92 倍](figures/wasm.svg)

| 构建 | 列数 | memchr2 | 自动路径 |
| --- | ---: | ---: | ---: |
| 基础 | 5 | 1.653 | 1.654 |
| 基础 | 50 | 1.971 | 1.969 |
| SIMD128 | 5 | 1.709 | 2.451 |
| SIMD128 | 50 | 1.863 | 3.571 |

基础版两列均调用 memchr2。启用 SIMD128 后，自动路径使用手写扫描器。选择发生在编译时。测试不包含浏览器文件读取和 JS 数据传输。


## 重绘

在仓库根目录运行 `python3 tools/plot.py`。脚本读取本页两张数据表，将 HelixLang 源码和 SVG 写入 `docs/figures/`。默认使用相邻仓库的 `helixlang/target/release/hxs`，也可用环境变量 HXS 指定可执行文件路径。原生和 WASM 采用不同采样方法，倍数只在各自组内比较。

## 顺序遍历复测

相同的内存输入、读取器和字段消费操作，固定逻辑 CPU 6，各 100 个样本。下表单列这一轮测量，上方保留原始基线。

| 场景 | 耗时 µs |
| --- | ---: |
| tsv_parsing_short/borrowed_fields | 26.923 |
| tsv_parsing_short/tva_for_each_row_single_pass | 45.703 |
| tsv_parsing_wide/borrowed_fields | 79.620 |
| tsv_parsing_wide/tva_for_each_row_single_pass | 148.45 |

## P4 读取策略对照

运行 `taskset -c 6 cargo bench --bench strategies -- --warm-up-time 1 --measurement-time 2 --sample-size 50 --noplot`。每组 2000 行，交替 LF 和 CRLF，末行无换行，每 17 行包含一行全空字段。每次测量前逐行比对参考拆分。单位为输入 GiB/s，结果交给 black_box，不解码或计算字段内容。

| 表宽 | 目标 | 全列索引 | 分行后选列 | 旧分行后选列 | 直接内存切片 |
| --- | --- | ---: | ---: | ---: | ---: |
| 5 | 整行 | 4.152 | 6.660 | 5.871 | 7.752 |
| 5 | 第 3 列 | 3.459 | 3.433 | 3.680 | 3.920 |
| 5 | 第 5 列 | 3.464 | 1.845 | 1.919 | 1.730 |
| 100 | 整行 | 6.047 | 21.335 | 33.020 | 70.373 |
| 100 | 第 3 列 | 6.009 | 17.610 | 29.734 | 52.285 |
| 100 | 第 100 列 | 6.003 | 2.267 | 2.330 | 2.434 |

全列索引使用 next_row 的行布局，按列号定位。其他三条路径先找到行尾，再按需搜索到目标字段。直接切片复用调用者已有的整块输入，不承担流式读取器的缓冲复制和位置追踪。末列用例从左向右扫描，没有从行尾反向搜索。仅测单列，不能推断多列随机访问的成本。

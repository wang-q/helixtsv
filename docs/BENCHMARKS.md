# TSV 读取基准

两组 Criterion 基准来自 TVA 的 5cd509f，沿用原测试标识，名称含 tva 的用例现在调用 helixtsv。数据在内存中生成，计时不包括文件系统、解压和下游求值。

| 组 | 测量内容 |
| --- | --- |
| tsv_parsing_short、wide | 3000 行，分别为 5 列和 20 列。比较 CSV 解析器、字符串拆分、字节循环、memchr、记录复用与读取器 |
| simd_compare | 1000 或 10000 行，5 或 50 列，对照 memchr2、平台 SIMD 和自动选择 |
| methods | 比较只取行和取行后再拆列的成本 |
| allocation_overhead | 比较记录所有字段位置、用输入中不存在的分隔符和只读行。差值包含扫描和写入偏移量的时间，不能直接当作分配耗时 |

## 复现

```sh
cargo bench --bench tsv_parse --bench tsv_reader -- --test
cargo bench --bench tsv_parse --bench tsv_reader -- --quick --noplot
cargo bench --bench tsv_reader -- simd_compare --save-baseline before
cargo bench --bench tsv_reader -- simd_compare --baseline before
```

第一条逐项检查能否运行。第二条用于快速测量。后两条分别在修改前后运行，保留同一台机器的 target/criterion 目录。比较时使用相同输入和相同工作量。只查找换行符的用例不能代替完整分列。

## 首次快速测量

HelixTSV c95969f，Linux x86_64，AMD Ryzen 9 7945HX with Radeon Graphics，rustc 1.100.1 (20ddd0171 2026-11-25)。下表取 Criterion 输出区间的中间估计值。快速采样用于复现检查，性能回归判断应使用完整采样。TVA 旧数据见[历史设计记录](../reference/tva/design.md)。

| 用例 | 耗时 | 吞吐量 |
| --- | ---: | ---: |
| tsv_parsing_short/csv_crate | 86.816 µs | 834.86 MiB/s |
| tsv_parsing_short/simd_csv_crate | 53.690 µs | 1.3183 GiB/s |
| tsv_parsing_short/algo_naive_split_collect | 228.14 µs | 317.70 MiB/s |
| tsv_parsing_short/algo_std_split_iter | 105.24 µs | 688.70 MiB/s |
| tsv_parsing_short/algo_manual_byte_loop | 88.695 µs | 817.17 MiB/s |
| tsv_parsing_short/algo_memchr_inline_loop | 99.808 µs | 726.18 MiB/s |
| tsv_parsing_short/algo_memchr_reused_buffer | 63.183 µs | 1.1203 GiB/s |
| tsv_parsing_short/tsv_record_struct | 95.304 µs | 760.51 MiB/s |
| tsv_parsing_short/algo_memchr2_simd_loop | 47.703 µs | 1.4838 GiB/s |
| tsv_parsing_short/algo_chunked_reader_sim | 47.233 µs | 1.4985 GiB/s |
| tsv_parsing_short/tva_for_each_line_then_memchr | 44.962 µs | 1.5742 GiB/s |
| tsv_parsing_short/tva_for_each_row_single_pass | 26.906 µs | 2.6307 GiB/s |
| tsv_parsing_wide/csv_crate | 206.79 µs | 553.41 MiB/s |
| tsv_parsing_wide/simd_csv_crate | 116.20 µs | 984.84 MiB/s |
| tsv_parsing_wide/algo_naive_split_collect | 566.31 µs | 202.08 MiB/s |
| tsv_parsing_wide/algo_std_split_iter | 189.59 µs | 603.62 MiB/s |
| tsv_parsing_wide/algo_manual_byte_loop | 108.95 µs | 1.0257 GiB/s |
| tsv_parsing_wide/algo_memchr_inline_loop | 187.98 µs | 608.78 MiB/s |
| tsv_parsing_wide/algo_memchr_reused_buffer | 159.98 µs | 715.36 MiB/s |
| tsv_parsing_wide/tsv_record_struct | 236.95 µs | 482.97 MiB/s |
| tsv_parsing_wide/algo_memchr2_simd_loop | 188.31 µs | 607.71 MiB/s |
| tsv_parsing_wide/algo_chunked_reader_sim | 186.16 µs | 614.73 MiB/s |
| tsv_parsing_wide/tva_for_each_line_then_memchr | 138.27 µs | 827.65 MiB/s |
| tsv_parsing_wide/tva_for_each_row_single_pass | 78.890 µs | 1.4166 GiB/s |
| tsv_reader/simd_compare/memchr2/1000rows_5cols | 32.986 µs | 1.6785 GiB/s |
| tsv_reader/simd_compare/sse2/1000rows_5cols | 19.178 µs | 2.8871 GiB/s |
| tsv_reader/simd_compare/auto/1000rows_5cols | 19.139 µs | 2.8929 GiB/s |
| tsv_reader/simd_compare/memchr2/10000rows_5cols | 328.44 µs | 1.8274 GiB/s |
| tsv_reader/simd_compare/sse2/10000rows_5cols | 192.37 µs | 3.1200 GiB/s |
| tsv_reader/simd_compare/auto/10000rows_5cols | 194.26 µs | 3.0897 GiB/s |
| tsv_reader/simd_compare/memchr2/1000rows_50cols | 284.90 µs | 2.0741 GiB/s |
| tsv_reader/simd_compare/sse2/1000rows_50cols | 160.20 µs | 3.6886 GiB/s |
| tsv_reader/simd_compare/auto/1000rows_50cols | 160.26 µs | 3.6873 GiB/s |
| tsv_reader/simd_compare/memchr2/10000rows_50cols | 2.7786 ms | 2.2941 GiB/s |
| tsv_reader/simd_compare/sse2/10000rows_50cols | 1.6617 ms | 3.8362 GiB/s |
| tsv_reader/simd_compare/auto/10000rows_50cols | 1.6615 ms | 3.8366 GiB/s |
| tsv_reader/methods/for_each_line_legacy/1000rows_5cols | 17.887 µs | 3.0954 GiB/s |
| tsv_reader/methods/for_each_line_with_split/1000rows_5cols | 18.811 µs | 2.9433 GiB/s |
| tsv_reader/methods/for_each_line_only/1000rows_5cols | 5.9036 µs | 9.3785 GiB/s |
| tsv_reader/methods/for_each_line_legacy/10000rows_5cols | 183.19 µs | 3.2764 GiB/s |
| tsv_reader/methods/for_each_line_with_split/10000rows_5cols | 190.95 µs | 3.1431 GiB/s |
| tsv_reader/methods/for_each_line_only/10000rows_5cols | 57.068 µs | 10.517 GiB/s |
| tsv_reader/methods/for_each_line_legacy/1000rows_50cols | 165.05 µs | 3.5803 GiB/s |
| tsv_reader/methods/for_each_line_with_split/1000rows_50cols | 175.92 µs | 3.3591 GiB/s |
| tsv_reader/methods/for_each_line_only/1000rows_50cols | 27.521 µs | 21.471 GiB/s |
| tsv_reader/methods/for_each_line_legacy/10000rows_50cols | 1.6778 ms | 3.7992 GiB/s |
| tsv_reader/methods/for_each_line_with_split/10000rows_50cols | 1.7880 ms | 3.5652 GiB/s |
| tsv_reader/methods/for_each_line_only/10000rows_50cols | 310.27 µs | 20.545 GiB/s |
| tsv_reader/allocation_overhead/with_ends_alloc/1000rows_100cols | 148.79 µs | 8.0054 GiB/s |
| tsv_reader/allocation_overhead/without_ends_alloc/1000rows_100cols | 57.235 µs | 20.812 GiB/s |
| tsv_reader/allocation_overhead/for_each_line/1000rows_100cols | 54.665 µs | 21.790 GiB/s |
| tsv_reader/allocation_overhead/with_ends_alloc/1000rows_500cols | 796.03 µs | 7.9967 GiB/s |
| tsv_reader/allocation_overhead/without_ends_alloc/1000rows_500cols | 293.77 µs | 21.668 GiB/s |
| tsv_reader/allocation_overhead/for_each_line/1000rows_500cols | 293.15 µs | 21.714 GiB/s |
| tsv_reader/allocation_overhead/with_ends_alloc/1000rows_1000cols | 1.7655 ms | 7.2691 GiB/s |
| tsv_reader/allocation_overhead/without_ends_alloc/1000rows_1000cols | 647.85 µs | 19.809 GiB/s |
| tsv_reader/allocation_overhead/for_each_line/1000rows_1000cols | 639.90 µs | 20.056 GiB/s |

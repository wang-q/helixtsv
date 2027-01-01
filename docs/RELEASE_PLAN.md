# HelixTSV 发布验收

## 0.2.1 范围

保留 0.2 系列兼容性。新增向量追加、修复部分写入后的续传，整行与表头读取不再建立字段索引。
内存分块 split_chunks 和流式 read_chunk 纳入公开接口。验收时检查原始字节、位置、失败重试与并行示例。
实验结论见[性能实验归档](archive/PERFORMANCE_PLAN.md)。以下基线和覆盖率均为历史快照。

## 0.2.0 基线

- [使用指南](GUIDE.md)记录一基列号、位置、行长、分隔符及表头。升级时见 [CHANGELOG](../CHANGELOG.md)。
- [读取器设计](DESIGN.md)和[优化记录](OPTIMIZATION.md)覆盖字段迭代、记录复用、增量扫描和后端选择。
- [性能基线](BENCHMARKS.md)包含 79 组原生测量、WASM 和单独的 AVX2 成对复测。原生主表早于 AVX2 可选后端。
- [随机测试](FUZZ.md)独立运行。固定差分测试比较 8192 组输入。Miri 与 AddressSanitizer 的运行范围见随机测试说明。
- Linux 全功能行覆盖率 96.06%（0.2.0 当时快照），低于 98% 目标。覆盖率包含手动计时测试，不代表其他平台。ARM64 实机性能未测。

## 发布顺序

1. 执行 cargo fmt --check、cargo clippy --all-targets --all-features -- -D warnings、cargo test --locked、cargo test --locked --all-features 和 cargo test --locked --examples。
2. 核对 Rust 1.97.1、严格 rustdoc、WASM 两版。执行 cargo package --locked 后运行 sh tools/consumer.sh，从解包产物测试公开接口。
3. 使用 `cargo release patch` 预演，按实际版本级别替换 patch。核对 README、CHANGELOG 和版本号，获得授权后执行 `cargo release patch --execute`，由 cargo-release 统一提交、发布、打标签并推送。
4. 核对 crates.io 发布包的 .cargo_vcs_info.json 与远端 v版本号 标签指向同一提交，检查 CI 和 GitHub Release。若注册表已成功发布而标签缺失，在已核实的发布提交上使用 `cargo release tag` 预演补签，避免重复发布。

## 持续维护与发布验收

以下是自动化的实施计划和验收标准。首次启用时核对 Actions 日志，配置文件存在不能证明任务已运行。

| 优先级 | 工作 | 验收方法 |
| --- | --- | --- |
| P0 | GitHub Release | cargo release 推送正式版本标签后，用对应 CHANGELOG 段落创建 Release。重跑保留已有说明，不再上传 crate |
| P0 | 版本一致性 | 核对标签、清单、README、最新发布记录和注册表包内提交。任一不符即停止 |
| P0 | Codecov | 保留 LCOV 下载，main 上传报告，核对 README 徽章 |
| P1 | Miri | 每周运行库单元测试，检查 SIMD 访问 |
| P1 | AddressSanitizer | nightly 下六个 fuzz 目标各运行一万次，失败保留输入 |
| P1 | 功能 fuzz | 手动触发后核对六个目标的运行日志 |
| P1 | Dependabot | 独立检查根目录与 fuzz 清单 |
| P1 | 外部消费者 | 解包后分别测试默认配置与 avx2 |
| P1 | API 兼容 | 发版前在候选版本上运行 cargo semver-checks，对比已发布版本并审核破坏性变更 |
| P2 | 性能趋势 | 每周保存 Criterion 快速采样、提交和运行环境。只作趋势参考，发布数据仍按完整基准复测 |
| P2 | 基准配图 | 从表格重建 HXS 和 SVG，检查与仓库一致 |
| P2 | 内部链接 | 检查 README 与 docs 中指向仓库文件的链接，失效时报告来源 |

发布前检查 main 上的 Build 和最近一次定期任务。发布后核对标签、Release 和注册表提交。

Build 使用 OIDC 向 Codecov 上传 main 的 LCOV。首次推送后核对报告对应的提交。
API 检查在候选提交上执行 `cargo semver-checks --all-features`。正式标签工作流
只读注册表，若下载延迟导致验证失败，可在注册表可用后重跑原任务。
本地复核时在对应标签的工作树运行 `python3 tools/release.py v0.2.1 /path/to/helixtsv-0.2.1.crate`，
脚本成功时输出该版说明。

Reader benchmarks 每周在 Linux 运行 `cargo bench --locked --bench tsv_reader -- --quick`，
从 Actions 下载 reader-提交号 归档，先比较 environment.txt 的 CPU 和工具链，
再比较 results.txt 和各场景的估计值。归档受 Actions 保留期限制。
配图检查固定使用 HelixLang v0.3.2 的 Linux 二进制，升级时一起核对校验和与出图差异。

## 每次发布前的交叉检查

按本次变更选择相关组合，记录测试名称、验证平台和未覆盖的路径。历史审核结果见本页末尾。

- [ ] 对照 GUIDE 的行为逐项找到断言，检查覆盖率报告中遗漏的分支对应哪些行为。
- [ ] 在文件切换、跨缓冲区、连续 EOF 和失败重试处检查状态转换，包含空输入和特殊字节。
- [ ] 对相同输入交替使用相关入口，对照独立实现与可用后端的结果、已消费位置和剩余输入。
- [ ] 核对 README 版本要求、示例的实际输出、Rustdoc、GUIDE、CHANGELOG 及基准图表的指标名称和单位。
- [ ] 对照 AGENTS.md 的日常验证与 CI 工作流，检查特性组合和严格 Rustdoc 选项，注明仅在本地执行的项目。

## 分块接口工程验收

| 工作 | 验收方法 |
| --- | --- |
| 流式集成 | 用 read_chunk 替换流水线原型。复测文件、gzip、慢输出、峰值 RSS 与失败退出，独立保留结果 |
| 差分测试 | 按 LF 切分作为参考，验证拼接、块边界、记录计数、超限重试和重复 EOF |
| 模糊测试 | 将分块目标接入独立 fuzz 包和定期任务，核对任意字节和可变容量 |
| 按需访问 | 依据真实窄表与宽表实验决定是否需要新接口 |
| 公开 API | 核对单位、零参数、失败后的消费位置与 Rustdoc 示例 |
| 工具整理 | 删除已替代的分块算法，区分历史原型结果与正式接口复测 |

该轮验收覆盖库和宿主示例，发版操作按上面的发布顺序单独执行。

### WASM 分块验收

运行 `sh benches/wasm/run.sh`。Node 在基础版和 SIMD128 版计时前分别检查
借用分块、跨缓冲区 CRLF、行长超限后的完整前缀、放宽上限重试及切换单行读取。
每次核对原始字节和累计位置。断言失败时终止，避免把错误路径计入基准。

## 分块接口合入后的覆盖率（历史快照）

Linux x86_64，启用 avx2，未排除实验代码。使用 cargo llvm-cov 分两次运行。
手工后端对照需要支持 AVX2 的处理器。下表是当时提交的记录，复测会因源码和测试变化而不同。

| 测量范围 | 行覆盖率 | 未覆盖行 / 总行 | 函数覆盖率 |
| --- | ---: | ---: | ---: |
| 常规全功能测试 | 94.23% | 109 / 1888 | 97.31% |
| 加入手工性能实验 | 98.20% | 34 / 1888 | 100% |

```sh
cargo llvm-cov --locked --all-features --summary-only --show-missing-lines
cargo llvm-cov --locked --all-features --summary-only --show-missing-lines -- --include-ignored
```

常规测试尚未达到 98% 目标。手工计时和容量实验贡献了额外覆盖，
不能替代行为断言。本轮为原样复制补充读写中断、写入端关闭和输入暂不可读后的重试测试。
行覆盖统计不包含其他架构的专用后端，也不等同于分支覆盖。

## 独立审核修复验收（da6611b）

保留公开入口。逐行表头与读取器按物理行对齐，进入数据后不再分类。
多行表头错误回滚到调用前，字节名称按原文匹配。测试数据区井号、空行、
中断重试、单独 CR、非法 UTF-8 和旧回调位置，再核对版本说明、基准术语和 CI。

| 审核编号 | 处理与验证 |
| --- | --- |
| 1、2 | 首文件按物理行分类，数据区保留井号。原有多文件约定和空行回归均通过 |
| 3、4 | 读取失败恢复原始前缀和位置，包括 CRLF。末尾单独 CR 按空行处理 |
| 5 | 字节索引和 column_number_bytes 区分非法字节与替换字符 |
| 6 | 旧入口转发至 for_each_line，回调失败后记录已消费 |
| 7、8、9 | 标明新版接口要求，区分两个 passthrough 示例，基准标签对齐 |
| 10 | Build 与 Pages 检查全特性 Rustdoc，已本地检查工作流语法 |

## 第二次独立审核（4465891）

第 11 项要求逐文件重置注释识别状态。用 tests/audit.rs 对照首文件有无表头时后续各行的返回值，并检查首文件表头保持原样。
修复前复现首文件有表头时三行均返回 false。修复后两组均返回 true、true、false，两种 Hash 模式的多文件组合测试通过。

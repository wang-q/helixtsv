# HelixTSV 仓库工作准则

适用于本仓库的库代码、示例、测试、基准、文档和发布配置。用户明确指定的任务范围优先。

## 语言与协作

- 与用户交流、本文件和 docs 正文使用中文。README、CHANGELOG、代码注释、错误消息、示例输出、Git 提交信息和发布说明使用英文。
- 开始前检查 git status 和相关源码、测试、文档。多步骤工作先列目标、操作和验收方式。涉及格式语义或公开接口取舍时先说明影响。
- 只修改任务涉及的文件，保留用户已有修改。未经授权不改 TVA、HelixExpr 或 HelixLang 的依赖、源码或发布配置。
- 优先使用标准库和已有依赖。增加运行、开发或 fuzz 依赖前，说明现有方案的限制并征得同意。保持 fuzz 独立于正式库。
- 行为变更先写能复现的测试，确认旧实现失败，再修实现。发现错误时保留具体输入、预期行为与验证结果。禁止静默吞掉 I/O 错误。

## 项目边界与源码导航

HelixTSV 是 Rust 流式字节读取库。宿主负责文件打开、解压、类型推断、筛选表达式和输出策略。示例展示组合方法，避免将命令行策略写入库。

| 位置 | 职责 |
| --- | --- |
| src/lib.rs | 公开导出与 README 文档测试 |
| src/reader.rs | 缓冲区、表头读取、行长限制、位置追踪和后端分派 |
| src/record.rs | Row、借用行、持有记录、字段范围与迭代器 |
| src/header.rs | 表头模式、列名索引、表头写出 |
| src/simd/ | 平台搜索器和匹配位置迭代 |
| tests/、examples/ | 外部调用契约与可运行示例 |
| benches/、fuzz/ | 性能对照、WASM 运行检查和随机输入 |
| tools/ | 打包消费者验证和基准图生成 |

## 数据与接口约定

- 以 docs/GUIDE.md 作为调用者行为说明。公开列号从 1 开始，位置和字段字节范围从 0 开始，区间右端不包含在内。字段缺失、空字段和解码失败分别测试。
- 保持原始字节语义。覆盖非 UTF-8、空行、尾空列、CRLF 跨块、无末尾换行和连续 EOF。流式分隔符不能是 CR 或 LF。
- 不允许直接修改列名导致索引失效。重名列计入实际宽度，名称查找取最后一次出现的位置。
- 借用数据不得跨越读取器的下一次可变操作。顺序消费优先使用迭代器，跨行保存时再复制所需数据。避免在热循环逐列分配字符串。
- 保持短读取和缓冲区搬移后的偏移有效。检查行长边界、放宽限制后重试、表头消耗和原样复制。原样复制只计字节，不推算记录数。
- 修改公开 API 时检查下游调用、示例、README、Rustdoc、GUIDE 和 CHANGELOG。破坏性变化写明迁移方法，不把内部字段和后端选择暴露给调用者。

## 状态与接口审核

- 新增状态时说明它属于哪批输入、哪个文件、记录或缓冲区，何时初始化、重置，失败后保留什么。不要用跨文件保存的值推断当前文件的读取阶段。
- 语义相同的入口优先共用实现。需要独立实现时，用同一输入对照返回值、位置和剩余数据，在 GUIDE 说明有意保留的差异。
- 错误测试除错误类型外，还要核对已消费输入、已写输出、位置和下一次调用的结果。允许重试时验证没有重复或遗漏。
- 身份判断、比较和索引用原始字节。有损解码仅用于展示，测试不同字节显示为同一文本的情况。
- 复核测试时分别检查代码行、公开语义、状态转换和接口一致性。优先组合会互相影响的条件，例如跨块短读后重试、切换文件后遇到空行。

## SIMD 与内存安全

- 安全接口封装平台指令。unsafe 限于确有必要的内部实现，逐处用英文 SAFETY 注释说明指令集前提、有效范围、对齐和生命周期依据。
- x86_64 默认走 SSE2。avx2 feature 还须通过运行时检测，检测失败回退 SSE2。不得给通用发行包全局添加 target-cpu=native 或强制 AVX2。
- aarch64 和 wasm32 分别核对 NEON、SIMD128。WASM 基础版也必须能构建运行。只在剩余字节足够时做向量加载，尾部不得越界。
- 改搜索器时用简单拆分、memchr2 和可用的目标后端对照。验证每个向量位置、宽度前后一字节、短读取和超长行。区分交叉编译、实际运行和性能测量。

## 日常验证

在仓库根目录执行。提交前修正本次改动引入的警告，无法执行的检查说明原因。

```sh
cargo fmt --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked
cargo test --locked --all-features
cargo test --locked --examples
RUSTDOCFLAGS="-D warnings" cargo doc --locked --all-features --no-deps
```

- 最低 Rust 版本以 Cargo.toml 的 rust-version 为准，同步检查 .github/workflows/build.yml。提交 Cargo.lock，避免无关依赖升级。
- 公开行为的回归放在 tests/，私有实现细节放模块单元测试。仅参数不同的用例可以共用测试逻辑，失败信息要指出输入和后端。独立行为分别命名，不为减少行数合并不同断言。
- 使用 cargo llvm-cov --locked --all-features --summary-only --show-missing-lines 检查缺口。报告平台、特性和遗漏路径，不删除有效断言或排除源码来抬高覆盖率。
- 修改平台代码时运行 sh benches/wasm/run.sh 和相应架构测试。内存检查注明工具链和执行范围。随机测试方法见 docs/FUZZ.md，发现差异后提炼最小确定性回归样例。

## 基准与文档
传输、扫描算法或公开接口改动前，先核对本地参考实现、测试和基准，记录适用边界与验收方法，再实施。

- 使用 docs/BENCHMARKS.md 的命令复测。先校验输出，再比较同一输入、字段访问方式和编译参数。记录 CPU、工具链、样本数及计时范围。同一 CPU 上的对照分开运行。
- 区分仅分行、字段定位、完整读取和宿主端到端开销。快速采样仅供探索。历史实验和取舍写入 docs/OPTIMIZATION.md，现行架构写入 docs/DESIGN.md。
- 基准表为图表数据源。修改数据后执行 python3 tools/plot.py，核对 docs/figures 下的 HXS 和 SVG。检查标签、比例、单位及 README 引图，禁止手改生成结果。
- Markdown 使用 LF。同步更新有关联的说明，检查旧路径、失效链接和已过期的默认值。README 中 Rust 示例必须通过文档测试。

## Git 与发布

- 普通任务收尾检查 git status、git diff --cached --check 和暂存文件清单。一次提交只处理一个主题，英文标题与正文空一行，用 git commit -F 提交。未经授权不推送、不改写历史、不移动已有标签。
- 不提交 target、临时实验、生成语料或崩溃产物。保留正式测试、基准源码和文档配图。
- 以 docs/RELEASE_PLAN.md 为发布清单。先运行 cargo package --locked，再运行 sh tools/consumer.sh 验证解包产物。cargo publish --locked --dry-run 仅用于预检。
- 沿用 TVA 和 HelixLang 的 cargo-release 流程。按版本级别执行 cargo release patch 或 cargo release minor 预演，核对 release.toml 对 README 和 CHANGELOG 的替换、包版本、提交及标签计划。
- 远端检查通过并取得发版授权后，在同一命令后加 --execute。禁止单独使用 cargo publish 正式发版。普通推送权限不等于注册表发布授权。
- 发布后逐项验证 crates.io 版本、下载包中 .cargo_vcs_info.json 的提交、远端 v版本号 标签解引用后的提交、GitHub Release、Pages 和 CI。Git 标签与 GitHub Release 分别检查。
- 若发布部分成功，先查注册表和远端实际状态，只补缺失步骤。缺标签时从包内提交核准源码，在该提交上预演 cargo release tag，确认后补发标签。禁止重复上传或用当前分支头替代已发布提交。

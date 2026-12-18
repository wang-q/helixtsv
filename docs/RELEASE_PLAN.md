# 0.2.0 发布验收

- [使用指南](GUIDE.md)记录一基列号、位置、行长、分隔符及表头。升级时见 [CHANGELOG](../CHANGELOG.md)。
- [读取器设计](DESIGN.md)和[优化记录](OPTIMIZATION.md)覆盖字段迭代、记录复用、增量扫描和后端选择。
- [性能基线](BENCHMARKS.md)包含 79 组原生测量、WASM 和单独的 AVX2 成对复测。原生主表早于 AVX2 可选后端。
- [随机测试](FUZZ.md)独立运行。固定差分测试比较 8192 组输入。Miri 此前在旧 nightly 上对位置与记录做过 9 项检查，未覆盖新增 AVX2。
- Linux 全功能行覆盖率 96.06%，低于 98% 目标。覆盖率包含手动计时测试，不代表其他平台。ARM64 实机性能未测。

## 发布顺序

1. 执行 cargo fmt --check、cargo clippy --all-targets --all-features -- -D warnings、cargo test --locked、cargo test --locked --all-features 和 cargo test --locked --examples。
2. 核对 Rust 1.97.1、严格 rustdoc、WASM 两版。执行 cargo package --locked 后运行 sh tools/consumer.sh，从解包产物测试公开接口。
3. 使用 `cargo release patch` 预演，按实际版本级别替换 patch。核对 README、CHANGELOG 和版本号，获得授权后执行 `cargo release patch --execute`，由 cargo-release 统一提交、发布、打标签并推送。
4. 核对 crates.io 发布包的 .cargo_vcs_info.json 与远端 v版本号 标签指向同一提交，检查 CI 和 GitHub Release。若注册表已成功发布而标签缺失，在已核实的发布提交上使用 `cargo release tag` 预演补签，避免重复发布。

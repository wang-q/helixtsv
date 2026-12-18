# 0.2.0 发布验收

- [使用指南](GUIDE.md)记录一基列号、位置、行长、分隔符及表头。升级时见 [CHANGELOG](../CHANGELOG.md)。
- [读取器设计](DESIGN.md)和[优化记录](OPTIMIZATION.md)覆盖字段迭代、记录复用、增量扫描和后端选择。
- [性能基线](BENCHMARKS.md)包含 79 组原生测量、WASM 和单独的 AVX2 成对复测。原生主表早于 AVX2 可选后端。
- [随机测试](FUZZ.md)独立运行。固定差分测试比较 8192 组输入。Miri 此前在旧 nightly 上对位置与记录做过 9 项检查，未覆盖新增 AVX2。
- Linux 全功能行覆盖率 96.06%，低于 98% 目标。覆盖率包含手动计时测试，不代表其他平台。ARM64 实机性能未测。

## 发布顺序

1. 执行 cargo fmt --check、cargo clippy --all-targets --all-features -- -D warnings、cargo test --locked、cargo test --locked --all-features 和 cargo test --locked --examples。
2. 核对 Rust 1.97.1、严格 rustdoc、WASM 两版。执行 cargo package --locked 后运行 sh tools/consumer.sh，从解包产物测试公开接口。
3. 执行 cargo publish --locked --dry-run。核对提交与远端 CI，通过后执行已授权的注册表发布，确认版本可下载。

# 读取行为的随机对照

独立的 fuzz 包使用 libfuzzer-sys，正式库不依赖它。从仓库根目录运行以下命令。

```sh
cargo install cargo-fuzz --version 0.13.2 --locked --root "$PWD/target/fuzz-tools"
export PATH="$PWD/target/fuzz-tools/bin:$PATH"
for name in reader differential record header streaming; do
    cargo fuzz run --sanitizer none "$name" -- -runs=10000 -max_len=512 || exit 1
done
```

reader 对照逐行拆分，differential 对照自动路径和 memchr2，record 核对持有记录和字段范围，header 核对四种表头模式的剩余输入，streaming 检查超限重试及位置。此配置验证功能，不启用内存检查器。每个目标的本地语料可复用，不提交生成文件。行为差异应缩成 tests 下可重复的回归测试。

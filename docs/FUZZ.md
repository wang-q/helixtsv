# 读取行为的随机对照

独立的 fuzz 包使用 libfuzzer-sys，正式库不依赖它。从仓库根目录运行以下命令。

```sh
cargo install cargo-fuzz --version 0.13.2 --locked --root "$PWD/target/fuzz-tools"
export PATH="$PWD/target/fuzz-tools/bin:$PATH"
for name in reader differential record header streaming chunks; do
    cargo fuzz run --sanitizer none "$name" -- -runs=10000 -max_len=512 || exit 1
done
```

reader 对照逐行拆分，differential 对照自动路径和 memchr2，record 核对持有记录和字段范围，header 核对四种表头模式的剩余输入，streaming 检查超限重试及位置。此配置验证功能，不启用内存检查器。每个目标的本地语料可复用，不提交生成文件。行为差异应缩成 tests 下可重复的回归测试。

## 每周检查

在 Actions 选择 TSV behavior checks 也可以手动运行。功能测试沿用上面的命令。
内存检查使用带 Miri 的 nightly，安装 cargo-fuzz 后在仓库根目录执行。

```sh
for name in reader differential record header streaming chunks; do
    cargo +nightly fuzz run --sanitizer address "$name" -- -runs=10000 -max_len=512 || exit 1
done
MIRIFLAGS="-Ctarget-feature=+avx2" cargo +nightly miri test --locked --lib --all-features
```

Miri 在 x86_64 上启用 AVX2，跳过标记为 ignored 的手工计时测试。
若 fuzz 失败，从对应任务下载 crashes-none 或 crashes-address，使用相同检查器和目标重放输入。

chunks 对照原始输入检查借用切片、流式块、累计位置和超限后的重试。

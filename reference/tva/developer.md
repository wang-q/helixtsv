# TVA 历史摘录

来源为 TVA 5cd509f 的 docs/developer.md。保留原始命令、路径与测量值，仅供追溯。

### 1. TsvRow 迭代器支持

**现状**: 命令中常见模式：

```rust
for col_idx in 0..row.field_count() {
let bytes = row.get_bytes(col_idx + 1).unwrap_or(b"");
// ...
}
```

**建议**: 为 `TsvRow` 添加字段迭代器：

```rust
impl TsvRow {
    pub fn iter_fields(&self) -> impl Iterator<Item=&[u8]> + '_ {
        // 返回字段迭代器，简化循环代码
    }
}
```

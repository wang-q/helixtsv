# 读取 TSV

HelixTSV 从实现 `std::io::Read` 的输入流读取字节。文件、内存切片和解压后的流都可以交给 `TsvReader::new`。读取器自己管理缓冲区。需要控制初始容量时用 `with_capacity`，传入 0 时按 1 字节处理。

## 按列取值

[README 的例子](../README.md)逐行取出第二列和第一列。调用 `next_row(b'\t')` 时，先用 `?` 传播读取错误，再用 `while let Some(row)` 处理数据。只有成功读到流末才应结束循环。

`Row::get_bytes` 从 1 计数。下表中的转义序列表示实际字节。

| 输入 | 第 1 列 | 第 2 列 | 第 3 列 |
| --- | --- | --- | --- |
| `A\tB\n` | A | B | 缺列 |
| `A\t\n` | A | 空 | 缺列 |
| `\tB\t` | 空 | B | 空 |
| `\n` | 空 | 缺列 | 缺列 |

空字段返回 `Some(&[])`，缺列和第 0 列返回 `None`。空输入没有记录。LF 和 CRLF 都能结束一行，文件末尾可以省略换行。字段可以包含无效 UTF-8。调用方自行决定何时解码、如何解释空值和数字。

文件末尾没有 LF 时，逐行接口仍会去掉末尾的一个 CR。行内的 CR 保留。需要逐字节还原输入时使用 read_chunk 或原样复制。

分隔符是单个字节。双引号作为普通数据保留，不能保护其中的制表符或换行符。有引号转义或跨行单元格的数据应先用相应格式的解析器读取。

## 先读表头

没有表头时直接读数据。需要表头时，先调用一次 `read_header_mode`，再从同一个读取器取数据。模式位于 `helixtsv::header::HeaderMode`。

| 模式 | HeaderInfo.lines() | HeaderInfo.column_names_line() |
| --- | --- | --- |
| FirstLine | 空 | 第一行 |
| LinesN(n) | 开头至多 n 行，包含空行 | 无 |
| HashLines | 以 # 开头的注释行 | 无 |
| HashLines1 | 以 # 开头的注释行 | 注释之后的列名行 |

两种模式都跳过开头的空行。HashLines 还跳过注释之间及之后的空行。HashLines1 遇到第一条注释后，紧随注释段的空行就是列名行。此时 has_column_names() 为 true，column_count() 为 Some(0)。普通数据中的空行仍有一个空字段。

例如输入依次为 `#run 7`、`gene\tdepth`、`ABC\t12`。选 HashLines 时，下一条记录为 gene 和 depth。选 HashLines1 时，下一条记录为 ABC 和 12。没有注释、首行非空时，HashLines1 直接把首行当作列名。LinesN(0) 返回 None 并保留全部输入，短文件可能只返回部分表头。

逐行接口 `HeaderHandler::process_first_line` 接收去掉行尾的字节。首文件按上表处理，返回 true 表示已捕获或跳过，进入数据区后以 # 开头的行仍是数据。调用 end_of_file 后保留首文件表头，后续文件的 FirstLine 和 LinesN 保留所有行。两种 Hash 模式逐文件跳过前导空行和开头注释。HashLines 还跳过注释间及紧随其后的空行。HashLines1 从注释后的第一条非注释行开始保留数据，即使该行为空。首文件是否有表头不影响这些规则。

`read_header_mode` 暂存已读表头原始字节。I/O 错误或超限时恢复调用前的位置与输入，可直接重试。Hash 模式跳过空行时也识别文件末尾单独的 CR。

列名按原始字节匹配。无效 UTF-8 名称用 `column_number_bytes` 查询。column_names_list 用替换字符显示非法字节，不应据此反查列号。

多文件处理时，每个流各建一个读取器。需要按名称组合数据时，先核对列名、重复列和顺序，再决定是否重排或拒绝输入。是否输出注释、是否只写一次列名由调用方决定。

## 按处理方式选择接口

| 需求 | 接口 |
| --- | --- |
| 逐行决定何时停止 | next_row |
| 逐行执行相同的列操作 | for_each_row |
| 只检查整行字节 | for_each_line |
| 处理完表头后原样复制余下字节 | copy_remainder_to |

若输出为 `Vec<u8>`，用 `reader.append_remainder_to(&mut out)?` 直接追加，保留已有内容。读取失败时，已追加的字节计入位置，重试时继续用同一个向量。返回值仅统计本次追加量。整段数据需要能放进内存。文件或管道输出仍用 `copy_remainder_to`。

回调返回读取或写入错误时应向上传播。整行接口交付的内容已经去掉行尾，逐行重新写出时需要自行补换行。

`TsvRow` 借用当前行和字段位置。下一次读取前结束借用。只保留一个键时，复制对应字段即可。要保存整条记录，可用 `TsvRecord::from_row` 复制当前行并持有数据。若只遍历当前行，可以用 `row.iter()` 或 `for field in &row` 顺序借用字段，无需构造字段字符串数组。

[读取器设计](DESIGN.md)解释字段位置及缓冲区的复用方式。
按列名访问时，Header::column_number 的结果可以直接传给 Row::get_bytes。

重复列名和空名称都占用实际列。column_count 返回列数，column_number 对重名列返回最后一次出现的位置。

重复保存记录时，可先创建 TsvRecord::new()，每次调用 saved.copy_from_row(&row) 复用已分配的字节和偏移缓冲区。

## 位置与行长

在取下一行之前保存 `let (offset, records) = reader.position();`。offset 是已经消费的原始字节数，包含换行符，不含预读数据。records 是已解析的记录数，包含表头与跳过的空行。下一条记录序号为 records + 1。成功调用 copy_remainder_to 只增加字节数，原样复制不拆行。若复制中途出错，字节位置只推进到写入端已接收的位置。再次调用会从未写出的第一个字节继续，返回值仅统计本次复制。写入端的缓冲区由调用方刷新。

`row.field_range(2)` 返回第二列在行内的零基字节范围，右端不含分隔符。加上 offset 即为输入流中的位置。空列范围起止相同，缺列返回 None。多字节字符的字节偏移与显示列号可能不同。

默认不限制行长。`reader.set_max_line_len(Some(4096))` 将每行内容限制为 4096 字节，含分隔符，不含 LF 或 CRLF。零上限只接受空行。超限返回 InvalidData，游标停留在该行开头。可调整限制或用 None 取消限制后重读。限制不缩小已有缓冲区，也不约束原样复制。

## x86_64 后端选择

默认使用 SSE2。依赖方可用 features = ["avx2"] 启用运行时选择，创建读取器时检测一次，缺少 AVX2 时继续用 SSE2。AVX2 入口覆盖整个扫描循环，每次加载 32 字节，其余字节逐个检查。通用发行包不设置全局 target-cpu=native 或 +avx2。TVA 接入后建议用 select、filter 和 stats 的代表性文件对比整条命令，分别检查窄表、宽表以及压缩输入。

流式读取器拒绝 CR 和 LF 作为字段分隔符，返回 InvalidInput 且不消费输入。Header::column_names() 返回只读列名。需要更换列名时重新构造 Header。

## 少量取列与内存

宽表只取靠前的列时，可在 for_each_line 回调内用
`line.split(|&b| b == b'\t').nth(2)` 取第三列。多列随机访问或取靠后的列时，
优先用 next_row 建立索引。[取列实验](BENCHMARKS.md)测量了 memchr_iter 版本。
读取器复用长行的字节和字段偏移容量。处理不可信输入时可预先设置行长上限，
上限按原始内容字节计算，字段索引另占内存。

## 按完整记录分块

内存输入用 `split_chunks(data, n)`，最多返回 n 个借用切片，0 按 1 处理。
空输入返回空列表。切点向后对齐到 LF 之后，长行可能使块数减少。
流式输入用 `reader.read_chunk(&mut buf, target)?`，清空并复用 buf，
累积到至少 target 字节或 EOF。目标必须大于零。返回实际字节数，零表示 EOF。
两者均保留全部原始字节。先处理一次表头，分块前保存 position() 作为起点。
流式目标不限制单行大小，需要限制时另设 set_max_line_len。
读取失败时 buf 含本次已消费的完整行，位置停在失败行开头。
先处理这些字节再重试，下次调用会清空 buf。目标为零时返回 InvalidInput，保留原缓冲区。

### 在同一输入中切换读取方式

先调用一次 read_header，再保存 position()，即可得到第一个数据块的起始字节和已读记录数。
read_chunk 成功后可以继续调用 next_row 或 next_row_memchr2。两者从块末尾的下一条记录开始。
若只需原样保留剩余数据，调用 copy_remainder_to。复制只更新字节位置，
因此复制后的记录计数不包含原样输出的部分。

### 流式复制示例

`cargo run --quiet --example chunk_copy < input.tsv > output.tsv` 逐块原样输出。
示例先写出 read_chunk 已交付的完整行，再检查读取结果。Interrupted 可以立即重试。
WouldBlock 应由宿主等待输入就绪，示例直接返回错误。写入失败时停止，不能重读已消费的块。

即使底层每次只返回一个字节，读取器仍会保留未结束的行。若连续两次收到
Interrupted，第二次可能没有交付任何完整行。只有成功返回 Ok(0) 才表示流已结束。

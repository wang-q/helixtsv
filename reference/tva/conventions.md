# TVA 历史摘录

来源为 TVA 5cd509f 的 docs/conventions.md。保留原始命令、路径与测量值，仅供追溯。

## Header Handling

Headers are the column name rows in data files. Different commands have different header processing
requirements, but parameter naming should remain consistent.

**Quick Selection:**

- Need column names for field references? Use `--header` (standard TSV) or `--header-hash1` (TSV
  with comments).
- Just skip header lines? Use `--header-lines N` (first N lines) or `--header-hash` (comment lines
  only).

**Header Detection Modes** (mutually exclusive):

- **Modes that provide column names** (`header_args_with_columns()`):
    - `--header` / `-H`: **FirstLine** mode
        - Takes the first line as column names.
        - Simplest mode for standard TSV files.
        - `lines` is empty, `column_names_line` is the first line.
    - `--header-hash1`: **HashLines1** mode
        - Takes consecutive `#` lines plus the next line as header.
        - **Graceful degradation**: If no `#` lines exist, uses the first line as column names (
          behaves like `--header`).
        - `lines` contains only `#` lines (empty if no `#` lines); column names line is stored
          separately.

Commands using these modes: `append`, `bin`, `blank`, `fill`, `filter`, `join`, `longer`, `nl`,
`reverse`, `select`, `stats`, `uniq`, `wider`.

- **Modes that don't provide column names** (`header_args()`):
    - `--header-lines N`: **LinesN** mode
        - Takes up to N lines as header (fewer if file is shorter).
        - Does not extract column names.
        - `lines` contains up to n lines, `column_names_line` is None.
    - `--header-hash`: **HashLines** mode
        - Takes all consecutive `#` lines as header (metadata only).
        - No column names line is extracted.
        - `lines` contains `#` lines, `column_names_line` is None.

Commands using these modes: `check`, `slice`, `sort`.

**Library Implementation:**

- Use `TsvReader::read_header_mode(mode)` to read headers.
- Returns `HeaderInfo { lines, column_names_line }` where:
    - `lines`: all header lines read from input
    - `column_names_line`: the line containing column names (None if mode doesn't provide column
      names)
- Mode behavior:
    - `FirstLine`: `lines` is empty, `column_names_line` is the first line
    - `LinesN(n)`: `lines` contains up to n lines read, `column_names_line` is None
    - `HashLines`: `lines` contains all consecutive `#` lines, `column_names_line` is None
    - `HashLines1`: `lines` contains only `#` lines (empty if no `#` lines), `column_names_line` is
      the column names line

**Special Commands:**

- `split`: Uses `--header-in-out` (input has header, output writes header, default) or
  `--header-in-only` (input has header, output does not write header). `--header` is an alias for
  `--header-in-out`.
- `keep-header`: Uses `--lines N` / `-n` to specify number of header lines (default: 1)
- `sample`: Uses simple `--header` / `-H` flag (treats first line as header)
- `transpose`: Does not support header modes (processes all lines as data)

**Multi-file Header Behavior:**

- When using multiple input files with header mode enabled, the header from the first file is read
  and written to output.
- Headers from subsequent files are skipped.

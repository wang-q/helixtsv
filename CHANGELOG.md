# Change Log

## Unreleased - ReleaseDate

### Fixed

- Split `Header` column names on the encoded delimiter bytes before lossy display so invalid UTF-8 bytes cannot appear as extra columns.

## 0.2.1 - 2026-12-18

### Added

- Split in-memory TSV into borrowed slices with `split_chunks`, or stream complete records into a reusable buffer with `TsvReader::read_chunk`. Both preserve original line endings and a final unterminated record.
- Append unread bytes directly to an existing vector with `TsvReader::append_remainder_to`. If a read fails, the bytes already appended stay in the vector and the next call resumes where it stopped.
- Look up columns by exact bytes with `Header::column_number_bytes`, including names that contain invalid UTF-8.

### Fixed

- Preserve lines beginning with `#` once data starts. In both hash modes, `HeaderHandler` now detects leading comments independently for each file while retaining the first file's header.
- Align blank-line handling across header readers, including a lone carriage return at EOF. Restore the input and reader position if a multi-line header read fails.
- Keep distinct column names separate even when lossy UTF-8 conversion would display them identically.
- Resume `copy_remainder_to` at the first unwritten byte after a partial write and an error.
- Make `for_each_line_legacy` consume the current line on callback failure, matching `for_each_line`.

### Performance

- Scan whole lines and headers without building a field index, including on binary input.
- Copy batches of complete records in `read_chunk` while respecting configured line limits.

## 0.2.0 - 2026-12-18

- Reject CR and LF in streaming field separators. Replace public Header.column_names with the read-only column_names() accessor.
- Add opt-in AVX2 scanning with runtime SSE2 fallback on x86_64.
- Track consumed bytes and parsed records, expose field ranges and support optional line length limits.
- Iterate over borrowed rows and reuse owned records with copy_from_row. Preserve scan progress across short reads.
- Count duplicate and unnamed columns in Header::column_count.

- Use one-based Row::get_bytes instead of TsvRecord::get. Replace Header::get_index with Header::column_number and remove manual increments.
- Use TsvRow::as_line and field_count instead of raw fields. An empty row has one empty field.
- Select SIMD internally. Use next_row instead of architecture-specific unsafe functions.
- Preserve input on LinesN(0), normalize zero buffer capacity and propagate header I/O failures. Consume a final unterminated header exactly once.
- Minimum supported Rust version is 1.97.1.

## 0.1.0

Initial GitHub release.

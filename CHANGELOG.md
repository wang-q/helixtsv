# Change Log

## Unreleased - ReleaseDate

- Stop header detection at data, count physical blank lines and restore input on header errors.
- Reset hash comment detection for each file while preserving the first header.
- Match column names by exact bytes with Header::column_number_bytes.
- Align legacy callback consumption with for_each_line.
- Add split_chunks and TsvReader::read_chunk for record-aligned input.
- Add TsvReader::append_remainder_to for direct, resumable vector output.
- Scan whole lines and headers without building a field index for binary data.
- Resume raw copies after partial writes without dropping or duplicating bytes.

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

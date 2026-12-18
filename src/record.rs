//! High-performance, zero-copy TSV record.
//!
//! Designed to mimic `csv::ByteRecord` but specialized for TSV (no quotes, fixed delimiter).

use std::fmt;

/// A trait for abstracting over different row representations (e.g., owned TsvRecord, borrowed TsvRow, or split string slices).
///
/// This allows functions (like filter evaluation) to work on any data structure that provides field access.
pub trait Row {
    /// Get the bytes of the field at 1-based index `idx`.
    /// Returns `None` if `idx` is 0 or out of bounds.
    fn get_bytes(&self, idx: usize) -> Option<&[u8]>;

    /// Get the string content of the field at 1-based index `idx`.
    /// Returns `None` if `idx` is 0, out of bounds, or if the field is not valid UTF-8.
    fn get_str(&self, idx: usize) -> Option<&str> {
        let b = self.get_bytes(idx)?;
        std::str::from_utf8(b).ok()
    }
}

/// A lightweight, zero-copy view into a TSV row.
///
/// This struct holds references to the line data and an array of field end positions (delimiters).
/// It does not own the data.
pub struct TsvRow<'a, 'b> {
    pub(crate) line: &'a [u8],
    pub(crate) ends: &'b [usize],
}

impl<'a, 'b> TsvRow<'a, 'b> {
    /// Returns the number of fields in this row.
    ///
    /// An empty line contains one empty field.
    pub fn field_count(&self) -> usize {
        self.ends.len()
    }
    /// Return the byte range within this line for a one-based field number.
    pub fn field_range(&self, column: usize) -> Option<std::ops::Range<usize>> {
        let i = column.checked_sub(1)?;
        let end = *self.ends.get(i)?;
        Some(if i == 0 { 0 } else { self.ends[i - 1] + 1 }..end)
    }
    /// Borrow the row without its line terminator.
    pub fn as_line(&self) -> &[u8] {
        self.line
    }
}

impl<'a, 'b> Row for TsvRow<'a, 'b> {
    fn get_bytes(&self, idx: usize) -> Option<&[u8]> {
        if idx == 0 {
            return None;
        }
        if self.line.is_empty() {
            return if idx == 1 { Some(&[]) } else { None };
        }

        let i = idx - 1;
        if i > self.ends.len() {
            return None;
        }

        let start = if idx == 1 { 0 } else { self.ends[idx - 2] + 1 };

        // Fix for when ends includes the last field end (like TsvRecord does)
        // If start > self.line.len(), it means previous field ended at line end or past it.
        // TsvRecord pushes line.len() as last end.
        // If line="a\tb", len=3. ends=[1, 3].
        // Field 1: start=0.
        // Field 2: start=ends[0]+1=2.
        // Field 3: start=ends[1]+1=4. > line.len().
        if start > self.line.len() {
            return None;
        }

        let end = if i < self.ends.len() {
            self.ends[i]
        } else {
            self.line.len()
        };

        if start > end {
            return None;
        }
        Some(&self.line[start..end])
    }
}

/// A wrapper for `&[&str]` to implement `Row` trait.
/// This is useful for tests or when working with already split strings.
pub struct StrSliceRow<'a> {
    pub fields: &'a [&'a str],
}

impl<'a> Row for StrSliceRow<'a> {
    fn get_bytes(&self, idx: usize) -> Option<&[u8]> {
        if idx == 0 {
            return None;
        }
        self.fields.get(idx - 1).map(|s| s.as_bytes())
    }

    fn get_str(&self, idx: usize) -> Option<&str> {
        if idx == 0 {
            return None;
        }
        self.fields.get(idx - 1).copied()
    }
}

/// A single TSV record stored as raw bytes.
///
/// Unlike `csv::ByteRecord`, this struct assumes TSV format (no escaping, no quotes).
/// It stores the entire line contiguously and a list of field end positions.
#[derive(Clone, Eq)]
pub struct TsvRecord {
    /// All fields in this record, stored contiguously.
    /// For TSV, this is just the raw line (excluding the newline).
    line: Vec<u8>,
    /// The ending index of each field in `line`.
    /// E.g., for "a\tb\tc", line is "a\tb\tc", ends are [1, 3, 5].
    /// Field 0: 0..1 ("a")
    /// Field 1: 2..3 ("b")
    /// Field 2: 4..5 ("c")
    ends: Vec<usize>,
}

impl PartialEq for TsvRecord {
    fn eq(&self, other: &TsvRecord) -> bool {
        if self.len() != other.len() {
            return false;
        }
        self.iter().zip(other.iter()).all(|(a, b)| a == b)
    }
}

impl fmt::Debug for TsvRecord {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "TsvRecord(")?;
        f.debug_list()
            .entries(self.iter().map(|b| String::from_utf8_lossy(b)))
            .finish()?;
        write!(f, ")")?;
        Ok(())
    }
}

impl Default for TsvRecord {
    #[inline]
    fn default() -> TsvRecord {
        TsvRecord::new()
    }
}

impl TsvRecord {
    /// Create a new empty `TsvRecord`.
    #[inline]
    pub fn new() -> TsvRecord {
        TsvRecord {
            line: Vec::new(),
            ends: Vec::new(),
        }
    }

    /// Create a new empty `TsvRecord` with capacity.
    #[inline]
    pub fn with_capacity(line_cap: usize, fields_cap: usize) -> TsvRecord {
        TsvRecord {
            line: Vec::with_capacity(line_cap),
            ends: Vec::with_capacity(fields_cap),
        }
    }

    /// Clear the record.
    #[inline]
    pub fn clear(&mut self) {
        self.line.clear();
        self.ends.clear();
    }

    /// Parse a line into this record.
    ///
    /// This replaces the current content.
    /// The line should NOT contain the trailing newline.
    #[inline]
    pub fn parse_line(&mut self, line: &[u8], delimiter: u8) {
        self.clear();
        self.line.extend_from_slice(line);

        // Scan for delimiters
        // Using memchr_iter for speed
        for pos in memchr::memchr_iter(delimiter, &self.line) {
            self.ends.push(pos);
        }
        // Push the end of the last field
        self.ends.push(self.line.len());
    }

    /// Create a TsvRecord from a TsvRow without re-scanning.
    ///
    /// This copies the data from the row into owned storage.
    /// Use this when you need to store records (e.g., for sorting or transposing).
    #[inline]
    pub fn from_row(row: &TsvRow<'_, '_>) -> Self {
        Self {
            line: row.line.to_vec(),
            ends: row.ends.to_vec(),
        }
    }

    /// Returns the number of fields.
    #[inline]
    pub fn len(&self) -> usize {
        self.ends.len()
    }

    /// Returns true if empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Get the field at index `i`.
    #[inline]
    fn get(&self, i: usize) -> Option<&[u8]> {
        if i >= self.ends.len() {
            return None;
        }
        let end = self.ends[i];
        let start = if i == 0 { 0 } else { self.ends[i - 1] + 1 };
        Some(&self.line[start..end])
    }

    /// Iterator over fields.
    #[inline]
    pub fn iter(&self) -> TsvRecordIter<'_> {
        TsvRecordIter {
            record: self,
            pos: 0,
        }
    }

    /// Access the underlying line buffer directly.
    #[inline]
    pub fn as_line(&self) -> &[u8] {
        &self.line
    }
}

impl Row for TsvRecord {
    fn get_bytes(&self, idx: usize) -> Option<&[u8]> {
        if idx == 0 {
            return None;
        }
        self.get(idx - 1)
    }
}

pub struct TsvRecordIter<'a> {
    record: &'a TsvRecord,
    pos: usize,
}

impl<'a> Iterator for TsvRecordIter<'a> {
    type Item = &'a [u8];

    fn next(&mut self) -> Option<Self::Item> {
        if self.pos < self.record.len() {
            let item = self.record.get(self.pos);
            self.pos += 1;
            item
        } else {
            None
        }
    }
}

/// Sequential access to borrowed fields, including trailing empty fields.
pub struct Fields<'a> {
    line: &'a [u8],
    ends: std::slice::Iter<'a, usize>,
    start: usize,
}
impl<'a> Iterator for Fields<'a> {
    type Item = &'a [u8];
    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let end = *self.ends.next()?;
        let field = &self.line[self.start..end];
        self.start = end + 1;
        Some(field)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.ends.size_hint()
    }
}
impl ExactSizeIterator for Fields<'_> {}
impl std::iter::FusedIterator for Fields<'_> {}
impl TsvRow<'_, '_> {
    /// Iterate over the fields without copying or decoding bytes.
    pub fn iter(&self) -> Fields<'_> {
        Fields {
            line: self.line,
            ends: self.ends.iter(),
            start: 0,
        }
    }
}
impl<'a> IntoIterator for &'a TsvRow<'_, '_> {
    type Item = &'a [u8];
    type IntoIter = Fields<'a>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl TsvRecord {
    /// Replace this record while reusing its byte and offset buffers.
    pub fn copy_from_row(&mut self, row: &TsvRow<'_, '_>) {
        self.clear();
        self.line.extend_from_slice(row.line);
        self.ends.extend_from_slice(row.ends);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_basic() {
        let mut rec = TsvRecord::new();
        rec.parse_line(b"a\tb\tc", b'\t');
        assert_eq!(rec.len(), 3);
        assert_eq!(rec.get(0), Some(b"a".as_slice()));
        assert_eq!(rec.get(1), Some(b"b".as_slice()));
        assert_eq!(rec.get(2), Some(b"c".as_slice()));
    }

    #[test]
    fn test_parse_empty_fields() {
        let mut rec = TsvRecord::new();
        rec.parse_line(b"\t\t", b'\t');
        assert_eq!(rec.len(), 3);
        assert_eq!(rec.get(0), Some(b"".as_slice()));
        assert_eq!(rec.get(1), Some(b"".as_slice()));
        assert_eq!(rec.get(2), Some(b"".as_slice()));
    }

    #[test]
    fn test_tsv_row() {
        let line = b"a\tb\tc";
        let ends = vec![1, 3, 5];
        let row = TsvRow { line, ends: &ends };

        assert_eq!(row.get_bytes(1), Some(b"a".as_slice()));
        assert_eq!(row.get_bytes(2), Some(b"b".as_slice()));
        assert_eq!(row.get_bytes(3), Some(b"c".as_slice()));
        assert_eq!(row.get_bytes(0), None);
        assert_eq!(row.get_bytes(4), None);

        assert_eq!(row.get_str(1), Some("a"));
        assert_eq!(row.get_str(2), Some("b"));
    }

    #[test]
    fn test_str_slice_row() {
        let fields = vec!["a", "b", "c"];
        let row = StrSliceRow { fields: &fields };

        assert_eq!(row.get_bytes(1), Some(b"a".as_slice()));
        assert_eq!(row.get_bytes(2), Some(b"b".as_slice()));
        assert_eq!(row.get_bytes(3), Some(b"c".as_slice()));
        assert_eq!(row.get_bytes(0), None);
        assert_eq!(row.get_bytes(4), None);

        assert_eq!(row.get_str(1), Some("a"));
    }

    #[test]
    fn test_tsv_record_eq() {
        let mut rec1 = TsvRecord::new();
        rec1.parse_line(b"a\tb", b'\t');

        let mut rec2 = TsvRecord::new();
        rec2.parse_line(b"a\tb", b'\t');

        let mut rec3 = TsvRecord::new();
        rec3.parse_line(b"a\tc", b'\t');

        assert_eq!(rec1, rec2);
        assert_ne!(rec1, rec3);
    }

    #[test]
    fn test_tsv_record_debug() {
        let mut rec = TsvRecord::new();
        rec.parse_line(b"a\tb", b'\t');
        let debug_str = format!("{:?}", rec);
        assert!(debug_str.contains("TsvRecord"));
        assert!(debug_str.contains("\"a\""));
        assert!(debug_str.contains("\"b\""));
    }

    #[test]
    fn test_tsv_record_clear() {
        let mut rec = TsvRecord::new();
        rec.parse_line(b"a\tb", b'\t');
        assert!(!rec.is_empty());
        rec.clear();
        assert!(rec.is_empty());
        assert_eq!(rec.len(), 0);
    }

    #[test]
    fn test_tsv_record_iter() {
        let mut rec = TsvRecord::new();
        rec.parse_line(b"a\tb\tc", b'\t');
        let fields: Vec<&[u8]> = rec.iter().collect();
        assert_eq!(fields, vec![b"a", b"b", b"c"]);
    }

    #[test]
    fn test_tsv_record_row_trait() {
        let mut rec = TsvRecord::new();
        rec.parse_line(b"a\tb", b'\t');
        assert_eq!(rec.get_bytes(1), Some(b"a".as_slice()));
        assert_eq!(rec.get_bytes(2), Some(b"b".as_slice()));
        assert_eq!(rec.get_bytes(3), None);
    }

    #[test]
    fn test_tsv_row_get_bytes_out_of_bounds() {
        let _line = b"a\tb\tc";
        let _ends = [1, 3, 5];

        let row = TsvRow {
            line: b"a\tb\tc",
            ends: &[1, 3, 5],
        };

        // L66-67: start > self.line.len()
        // idx=4 -> i=3. ends[2]=5. start=6. line.len()=5.
        // wait, get_bytes checks i > self.ends.len() first.
        // i=3, ends.len()=3. 3 > 3 is false.
        // start = ends[2] + 1 = 6.
        // 6 > 5 (line.len()). returns None.
        assert_eq!(row.get_bytes(4), None);
    }

    #[test]
    fn test_str_slice_row_get_str_out_of_bounds() {
        let fields = vec!["a", "b", "c"];
        let row = StrSliceRow { fields: &fields };

        // L88-89: idx == 0
        assert_eq!(row.get_str(0), None);

        // Out of bounds
        assert_eq!(row.get_str(4), None);
    }

    #[test]
    fn test_tsv_record_partial_eq_length_mismatch() {
        // L114-115: self.len() != other.len()
        let mut r1 = TsvRecord::new();
        // Manually constructing fields is hard because push logic isn't public or simple?
        // Let's use parse_line which is available.
        r1.parse_line(b"a", b'\t');

        let mut r2 = TsvRecord::new();
        r2.parse_line(b"a\tb", b'\t');

        assert_ne!(r1, r2);
    }

    #[test]
    fn test_tsv_record_default() {
        // L133-136: Default implementation
        let r: TsvRecord = Default::default();
        assert!(r.is_empty());
    }

    #[test]
    fn test_with_capacity() {
        let rec = TsvRecord::with_capacity(100, 10);
        assert!(rec.is_empty());
        assert_eq!(rec.len(), 0);
        assert_eq!(rec.line.capacity(), 100);
        assert_eq!(rec.ends.capacity(), 10);
    }

    #[test]
    fn test_parse_replaces_content() {
        let mut rec = TsvRecord::new();
        rec.parse_line(b"a\tb", b'\t');
        assert_eq!(rec.len(), 2);
        assert_eq!(rec.get(0), Some(b"a".as_slice()));

        rec.parse_line(b"c\td\te", b'\t');
        assert_eq!(rec.len(), 3);
        assert_eq!(rec.get(0), Some(b"c".as_slice()));
        assert_eq!(rec.get(2), Some(b"e".as_slice()));
    }

    #[test]
    fn test_parse_no_delimiters() {
        let mut rec = TsvRecord::new();
        rec.parse_line(b"abc", b'\t');
        assert_eq!(rec.len(), 1);
        assert_eq!(rec.get(0), Some(b"abc".as_slice()));
    }

    #[test]
    fn test_tsv_row_empty_line() {
        let line = b"";
        let ends: Vec<usize> = vec![];
        let row = TsvRow { line, ends: &ends };

        assert_eq!(row.get_bytes(1), Some(b"".as_slice()));
        assert_eq!(row.get_bytes(2), None);
    }

    #[test]
    fn test_get_str_invalid_utf8() {
        let mut rec = TsvRecord::new();
        // Invalid UTF-8 sequence: 0xFF
        rec.parse_line(b"a\t\xFF", b'\t');

        assert_eq!(rec.get_bytes(2), Some(b"\xFF".as_slice()));
        assert_eq!(rec.get_str(2), None);
    }

    #[test]
    fn test_row_trait_edge_cases() {
        let mut rec = TsvRecord::new();
        rec.parse_line(b"a\tb", b'\t');

        // idx = 0 is invalid
        assert_eq!(rec.get_bytes(0), None);
        assert_eq!(rec.get_str(0), None);

        // idx > len is invalid
        assert_eq!(rec.get_bytes(3), None);
    }

    #[test]
    fn test_tsv_row_complex_ends() {
        // Construct TsvRow manually to simulate complex scenarios
        // line: "a\tb\tc"
        // ends: [1, 3, 5] (standard)
        let line = b"a\tb\tc";
        let ends = vec![1, 3, 5];
        let row = TsvRow { line, ends: &ends };

        // Check bounds logic
        // idx 4 -> i=3. ends.len()=3. i > ends.len() is false.
        // start = ends[2]+1 = 6. > line.len() (5). Should return None.
        assert_eq!(row.get_bytes(4), None);
    }
}

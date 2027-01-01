use helixtsv::{
    header::{build_suffix, write_header, Header},
    HeaderMode::*,
    TsvReader,
};
#[test]
fn duplicate_names_keep_width() {
    let h = Header::from_column_names(b"x|x||".to_vec(), '|');
    assert_eq!(h.column_count(), Some(4));
    assert_eq!(h.column_number("x"), Some(2));
    assert_eq!(h.column_names_list().unwrap(), ["x", "x", "", ""]);
}
#[test]
fn comments_names_and_suffix() {
    let mut r = TsvReader::with_capacity(&b"#run\r\nname|value\r\nA|2"[..], 1);
    let info = r.read_header_mode(HashLines1).unwrap().unwrap();
    assert_eq!(info.column_names_line(), Some(&b"name|value"[..]));
    let h = Header::from_info(info, '|');
    assert!(h.has_column_names());
    assert_eq!(h.column_number("value"), Some(2));
    let mut out = vec![];
    write_header(&mut out, &h, Some(&build_suffix(&["new", "more"], b'|'))).unwrap();
    assert_eq!(out, b"#run\nname|value|new|more\n");
    assert_eq!(r.read_header().unwrap().unwrap(), b"A|2");
}
#[test]
fn comments_alone() {
    let mut r = TsvReader::new(&b"#a\n#b"[..]);
    let h = Header::from_info(r.read_header_mode(HashLines).unwrap().unwrap(), '\t');
    assert!(!h.has_column_names());
    assert_eq!(h.column_count(), None);
    assert_eq!(h.column_names_list(), None);
    let mut out = vec![];
    write_header(&mut out, &h, Some(b"suffix")).unwrap();
    assert_eq!(out, b"#a\n#b\n");
}
#[test]
fn empty_names() {
    let mut r = TsvReader::new(&b"\n"[..]);
    for h in [
        Header::from_column_names(vec![], '|'),
        Header::from_info(r.read_header_mode(FirstLine).unwrap().unwrap(), '|'),
    ] {
        assert_eq!(h.column_count(), Some(0));
        assert!(h.column_names_list().unwrap().is_empty());
    }
}
#[test]
fn short_writer() {
    let h = Header::from_column_names(b"ab".to_vec(), '|');
    assert!(write_header(&mut &mut [0u8; 2][..], &h, None).is_err());
}
#[test]
fn names_and_index_agree() {
    let h = Header::from_column_names(b"x|y".to_vec(), '|');
    assert_eq!(h.column_names(), Some(&b"x|y"[..]));
    assert_eq!(h.column_number("y"), Some(2));
}
#[test]
fn replacement_delimiter_tracks_byte_boundaries() {
    let h = Header::from_column_names(b"a\xffb".to_vec(), '\u{FFFD}');
    assert_eq!(h.column_count(), Some(1));
    assert_eq!(h.column_names_list().unwrap(), ["a\u{FFFD}b"]);
    assert_eq!(h.column_number_bytes(b"a\xffb"), Some(1));

    let h = Header::from_column_names(b"a\xef\xbf\xbdb".to_vec(), '\u{FFFD}');
    assert_eq!(h.column_count(), Some(2));
    assert_eq!(h.column_names_list().unwrap(), ["a", "b"]);
    assert_eq!(h.column_number_bytes(b"a"), Some(1));
    assert_eq!(h.column_number_bytes(b"b"), Some(2));
}

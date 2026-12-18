use helixtsv::{
    header::{Header, HeaderConfig, HeaderHandler},
    HeaderMode::*,
    TsvReader,
};
use std::io::{self, ErrorKind, Read};
#[test]
fn late_hash_is_data() {
    for config in [
        HeaderConfig::new().enabled().hash_lines(),
        HeaderConfig::new().enabled().hash_lines1(),
    ] {
        let mut h = HeaderHandler::new(config);
        assert!(h.process_first_line(b"#a").unwrap());
        h.process_first_line(b"name").unwrap();
        let before = h.header().unwrap().to_vec();
        assert!(!h.process_first_line(b"#late").unwrap());
        assert_eq!(h.header().unwrap(), before);
    }
}
#[test]
fn terminal_cr_is_blank() {
    for mode in [HashLines, HashLines1] {
        let mut r = TsvReader::new(&b"\r"[..]);
        assert!(r.read_header_mode(mode).unwrap().is_none());
        assert_eq!(r.position(), (1, 1));
    }
}
#[test]
fn names_do_not_collide() {
    let h = Header::from_column_names(b"\xef\xbf\xbd\t\xff".to_vec(), '\t');
    assert_eq!(h.column_number("�"), Some(1));
    assert_eq!(h.column_count(), Some(2));
}
#[test]
fn retry_header() {
    struct Source(u8);
    impl Read for Source {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.0 += 1;
            let data: &[u8] = match self.0 {
                1 => b"#a\r\n#b",
                2 => return Err(ErrorKind::WouldBlock.into()),
                3 => b"\nn\nx\n",
                _ => b"",
            };
            buf[..data.len()].copy_from_slice(data);
            Ok(data.len())
        }
    }
    for mode in [LinesN(2), HashLines, HashLines1] {
        let mut r = TsvReader::new(Source(0));
        assert!(r.read_header_mode(mode).is_err());
        assert_eq!(r.position(), (0, 0));
        let h = r.read_header_mode(mode).unwrap().unwrap();
        assert_eq!(h.lines(), [b"#a".to_vec(), b"#b".to_vec()]);
    }
}
#[test]
fn legacy_advances() {
    for input in [b"a\n".as_slice(), b"a"] {
        let mut r = TsvReader::new(input);
        r.for_each_line_legacy(|_| Err(ErrorKind::BrokenPipe.into()))
            .unwrap_err();
        assert_eq!(r.position(), (input.len() as u64, 1));
    }
}

#[test]
fn empty_name_after_comment_and_exact_bytes() {
    let mut h = HeaderHandler::new(HeaderConfig::new().enabled().hash_lines1());
    assert!(h.process_first_line(b"#").unwrap());
    assert!(h.process_first_line(b"").unwrap());
    assert!(!h.process_first_line(b"name").unwrap());
    assert_eq!(h.header().unwrap(), b"#\n");
    let h = Header::from_column_names(b"\xff\t\xfe\t\xff".to_vec(), '\t');
    assert_eq!(h.column_number_bytes(b"\xff"), Some(3));
    assert_eq!(h.column_number_bytes(b"\xfe"), Some(2));
    assert_eq!(h.column_number("�"), None);
}
#[test]
fn failed_header_restores_original_line_endings() {
    let input = b"\n#x\r\n#long\n";
    let mut r = TsvReader::with_capacity(input.as_slice(), 1);
    r.set_max_line_len(Some(2));
    assert!(r.read_header_mode(HashLines).is_err());
    assert_eq!(r.position(), (0, 0));
    let mut raw = Vec::new();
    r.copy_remainder_to(&mut raw).unwrap();
    assert_eq!(raw, input);
}

#[test]
fn hash_prefix_is_local_to_each_file() {
    for columns in [true, false] {
        for with_header in [true, false] {
            let config = HeaderConfig::new().enabled();
            let mut h = HeaderHandler::new(if columns {
                config.hash_lines1()
            } else {
                config.hash_lines()
            });
            if with_header {
                assert!(h.process_first_line(b"#c").unwrap());
                assert_eq!(h.process_first_line(b"cols").unwrap(), columns);
            } else {
                assert!(h.process_first_line(b"").unwrap());
            }
            let saved = h.header().map(Vec::from);
            assert_eq!(saved.is_some(), with_header);
            for (lines, expected) in [
                (["", "#x", "d"], [true, true, false]),
                (["#x", "", "#y"], [true, !columns, !columns]),
                (["d", "", "#x"], [false; 3]),
                (["", "", "#x"], [true; 3]),
                (["", "#x", "d"], [true, true, false]),
            ] {
                h.end_of_file();
                assert_eq!(
                    lines.map(|s| h.process_first_line(s.as_bytes()).unwrap()),
                    expected,
                    "columns={columns}, with_header={with_header}, {lines:?}"
                );
                assert_eq!(h.header(), saved.as_deref());
            }
        }
    }
}

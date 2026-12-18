//! Copy complete TSV records while preserving the original line endings.
use helixtsv::TsvReader;
use std::io::{self, Read, Write};

fn copy(input: impl Read, mut output: impl Write) -> io::Result<()> {
    let mut reader = TsvReader::new(input);
    let mut block = Vec::new();
    loop {
        let result = reader.read_chunk(&mut block, 256 * 1024);
        // Even a failed read may have delivered complete records.
        output.write_all(&block)?;
        match result {
            Ok(0) => return output.flush(),
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
}

fn main() -> io::Result<()> {
    copy(io::stdin().lock(), io::stdout().lock())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct InterruptedOnce(u8);

    impl Read for InterruptedOnce {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.0 += 1;
            let data: &[u8] = match self.0 {
                1 => b"first\r\nsecond\r",
                2 => return Err(io::ErrorKind::Interrupted.into()),
                3 => b"\n\xff\tlast",
                _ => b"",
            };
            buf[..data.len()].copy_from_slice(data);
            Ok(data.len())
        }
    }

    #[test]
    fn interrupted_after_complete_prefix() {
        let mut out = Vec::new();
        copy(InterruptedOnce(0), &mut out).unwrap();
        assert_eq!(out, b"first\r\nsecond\r\n\xff\tlast");
    }

    #[test]
    fn short_output_stops_copy() {
        let mut out = [0; 3];
        let error = copy(&b"first\nsecond"[..], &mut out[..]).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::WriteZero);
        assert_eq!(&out, b"fir");
    }
}

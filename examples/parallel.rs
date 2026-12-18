//! Count records in parallel over a file already loaded into memory.
use helixtsv::{split_chunks, TsvReader};
use std::{io, thread};

fn count(data: &[u8]) -> io::Result<u64> {
    thread::scope(|s| {
        let jobs: Vec<_> = split_chunks(data, 4)
            .into_iter()
            .map(|part| {
                s.spawn(move || {
                    let mut reader = TsvReader::new(part);
                    reader.for_each_line(|_| Ok(()))?;
                    Ok(reader.position().1)
                })
            })
            .collect();
        jobs.into_iter().map(|job| job.join().unwrap()).sum()
    })
}
fn main() -> io::Result<()> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or(io::ErrorKind::InvalidInput)?;
    println!("{}", count(&std::fs::read(path)?)?);
    Ok(())
}
#[test]
fn final_record() {
    assert_eq!(count(b"a\r\n\nlast").unwrap(), 3);
}

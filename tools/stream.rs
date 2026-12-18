//! Linux benchmark helper. Run through tools/stream.py.
use std::fs::File;
use std::io::{self, Read};
use std::os::fd::AsFd;

fn main() -> io::Result<()> {
    let mut args = std::env::args().skip(1);
    let capacity: usize = args.next().unwrap().parse().unwrap();
    let mut input = File::from(io::stdin().as_fd().try_clone_to_owned()?);
    let mut output = File::from(io::stdout().as_fd().try_clone_to_owned()?);
    if capacity == 0 {
        input.read_exact(&mut [0; 5])?;
        io::copy(&mut input, &mut output)?;
    } else {
        let mut reader = helixtsv::TsvReader::with_capacity(input, capacity * 1024);
        reader.read_header()?;
        reader.copy_remainder_to(&mut output)?;
    }
    Ok(())
}

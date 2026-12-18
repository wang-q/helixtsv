use helixtsv::{Row, TsvReader};
use std::io::{self, BufRead, Read, Write};
use std::sync::mpsc::sync_channel;
use std::thread;

fn process(input: impl Read, mut out: impl Write, min: u64) -> io::Result<u64> {
    let mut sum = 0;
    TsvReader::new(input).for_each_row(9, |r| {
        let price = r
            .get_str(7)
            .and_then(|s| s.parse::<u64>().ok())
            .ok_or(io::ErrorKind::InvalidData)?;
        sum += price;
        if price >= min {
            out.write_all(r.as_line())?;
            out.write_all(b"\n")?;
        }
        Ok(())
    })?;
    Ok(sum)
}
fn block(r: &mut impl BufRead, size: usize) -> io::Result<Vec<u8>> {
    let mut v = Vec::with_capacity(size + 256);
    r.take(size as u64).read_to_end(&mut v)?;
    if v.len() == size && !v.ends_with(b"\n") {
        let n = r.take(1 << 20).read_until(10, &mut v)?;
        if n == 1 << 20 && !v.ends_with(b"\n") {
            return Err(io::ErrorKind::InvalidData.into());
        }
    }
    Ok(v)
}
fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let mode = &args[1];
    let workers = mode
        .strip_prefix("pool")
        .filter(|s| !s.is_empty())
        .unwrap_or("4")
        .parse::<usize>()
        .unwrap();
    assert!(workers > 0);
    let size = args[2].parse::<usize>().unwrap() * 1024;
    let min = args[3].parse().unwrap();
    let mut input = io::BufReader::with_capacity(65536, io::stdin().lock());
    let mut output = io::BufWriter::with_capacity(65536, io::stdout().lock());
    let work = |v: Vec<u8>| -> io::Result<_> {
        let mut out = vec![];
        let sum = process(v.as_slice(), &mut out, min)?;
        Ok((sum, out))
    };
    let mut total = 0;
    if mode == "serial" {
        total = process(input, &mut output, min)?;
    } else {
        let mut accept = |result: io::Result<(u64, Vec<u8>)>| -> io::Result<()> {
            let (sum, out) = result?;
            total += sum;
            output.write_all(&out)
        };
        if mode == "batch" {
            loop {
                let mut jobs = vec![];
                for _ in 0..workers {
                    let v = block(&mut input, size)?;
                    if v.is_empty() {
                        break;
                    }
                    jobs.push(v);
                }
                if jobs.is_empty() {
                    break;
                }
                thread::scope(|s| -> io::Result<()> {
                    let handles: Vec<_> =
                        jobs.into_iter().map(|v| s.spawn(move || work(v))).collect();
                    for h in handles {
                        accept(h.join().unwrap())?;
                    }
                    Ok(())
                })?;
            }
        } else {
            thread::scope(|s| -> io::Result<()> {
                let mut lanes = vec![];
                for _ in 0..workers {
                    let (tx, rx) = sync_channel(1);
                    let (done, results) = sync_channel(1);
                    s.spawn(move || {
                        for v in rx {
                            if done.send(work(v)).is_err() {
                                break;
                            }
                        }
                    });
                    lanes.push((tx, results));
                }
                let mut sent = 0;
                let mut received = 0;
                loop {
                    let v = block(&mut input, size)?;
                    if v.is_empty() {
                        break;
                    }
                    if sent - received == workers {
                        accept(lanes[received % workers].1.recv().unwrap())?;
                        received += 1;
                    }
                    lanes[sent % workers].0.send(v).unwrap();
                    sent += 1;
                }
                for i in received..sent {
                    accept(lanes[i % workers].1.recv().unwrap())?;
                }
                Ok(())
            })?;
        }
    }
    output.flush()?;
    eprintln!("{total}");
    Ok(())
}

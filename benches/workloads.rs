use helixtsv::{Row, TsvReader};
use std::{hint::black_box, time::Instant};

fn measure<T: PartialEq>(name: &str, expected: &T, mut run: impl FnMut() -> T) {
    let mut times = vec![];
    for i in 0..10 {
        let start = Instant::now();
        let out = black_box(run());
        let elapsed = start.elapsed();
        assert!(&out == expected, "{name}");
        if i != 0 {
            times.push(elapsed);
        }
    }
    times.sort();
    println!("{name} {:?}", times[4]);
}

fn project(data: &[u8], cols: &[usize], method: &str) -> Vec<Option<Vec<u8>>> {
    let mut result = Vec::new();
    let mut r = TsvReader::new(data);
    let mut ends = Vec::new();
    let last = *cols.iter().max().unwrap();
    let mut emit = |v: Option<&[u8]>| {
        result.push(v.map(<[u8]>::to_vec));
    };
    if method == "full" {
        r.for_each_row(9, |row| {
            for &c in cols {
                emit(row.get_bytes(c));
            }
            Ok(())
        })
        .unwrap();
    } else {
        r.for_each_line(|line| {
            ends.clear();
            let mut it = memchr::memchr_iter(9, line).chain([line.len()]);
            if method == "prefix" {
                ends.extend(it.by_ref().take(last));
            }
            for &c in cols {
                if method == "repeat" {
                    emit(line.split(|b| *b == 9).nth(c - 1));
                    continue;
                }
                if method == "lazy" && ends.len() < c {
                    ends.extend(it.by_ref().take(c - ends.len()));
                }
                emit(
                    ends.get(c - 1)
                        .map(|&end| &line[if c == 1 { 0 } else { ends[c - 2] + 1 }..end]),
                );
            }
            Ok(())
        })
        .unwrap();
    }
    result
}

fn projections(name: &str, data: &[u8], width: usize) {
    for cols in [&[2, 5][..], &[width, 2, width][..]] {
        let reference = project(data, cols, "repeat");
        for method in ["full", "prefix", "lazy", "repeat"] {
            measure(&format!("{name} {cols:?} {method}"), &reference, || {
                project(data, cols, method)
            });
        }
    }
}

fn chunks(data: &[u8], count: usize) -> Vec<usize> {
    let mut cuts = vec![0];
    for i in 1..count {
        let pos = data.len() * i / count;
        cuts.push(memchr::memchr(10, &data[pos..]).map_or(data.len(), |j| pos + j + 1));
    }
    cuts.push(data.len());
    std::thread::scope(|s| {
        let jobs: Vec<_> = cuts
            .windows(2)
            .map(|p| {
                s.spawn(move || {
                    let mut lengths = vec![];
                    TsvReader::new(&data[p[0]..p[1]])
                        .for_each_line(|l| {
                            lengths.push(l.len());
                            Ok(())
                        })
                        .unwrap();
                    lengths
                })
            })
            .collect();
        jobs.into_iter()
            .flat_map(|job| job.join().unwrap())
            .collect()
    })
}

fn main() {
    if let Some(path) = std::env::var_os("DIAMONDS_DATA") {
        host(&std::fs::read(path).unwrap());
        return;
    }
    if let Some(path) = std::env::var_os("GFF_DATA") {
        biology(path);
    }
    projections("edge", b"\t\t\tx\t\r\n\nlast", 5);
    for (width, len) in [(5, 4), (100, 4), (100, 64), (1000, 4)] {
        let row = vec!["x".repeat(len); width].join("\t") + "\n";
        projections(
            &format!("{width}x{len}"),
            row.repeat(1000).as_bytes(),
            width,
        );
    }
    if let Some(path) = std::env::var_os("TSV_DATA") {
        let data = std::fs::read(path).unwrap();
        projections("real", &data, 10);
        let data = data.repeat(8);
        #[cfg(all(target_os = "linux", target_pointer_width = "64"))]
        mapped(&data);
        let reference = chunks(&data, 1);
        for count in [1, 2, 4] {
            measure(&format!("threads {count}"), &reference, || {
                chunks(&data, count)
            });
        }
    }
    for count in [1, 2, 4] {
        assert_eq!(
            chunks(b"\nabc\r\n012345678901234567890123456789\nz", count),
            [0, 3, 30, 1]
        );
    }
}

fn filtered<R: std::io::Read>(input: R, rate: usize, narrow: bool, limit: usize) -> Vec<usize> {
    let mut small = Vec::new();
    let mut wide = Vec::new();
    let mut result = Vec::new();
    let mut row = 0;
    TsvReader::new(input)
        .for_each_line(|line| {
            row += 1;
            if row % 100 >= rate {
                return Ok(());
            }
            let iter = memchr::memchr_iter(9, line).chain([line.len()]);
            let last = if narrow && line.len() <= limit && u32::try_from(line.len()).is_ok() {
                small.clear();
                small.extend(iter.map(|i| i as u32));
                small.iter().rev().nth(1).map(|i| *i as usize)
            } else {
                wide.clear();
                wide.extend(iter);
                wide.iter().rev().nth(1).copied()
            };
            result.push(line.len() - last.map_or(0, |i| i + 1));
            Ok(())
        })
        .unwrap();
    result
}

fn biology(path: std::ffi::OsString) {
    let bytes = std::fs::read(path).unwrap();
    let mut data = Vec::new();
    for l in bytes
        .split(|&b| b == 10)
        .take_while(|l| !l.starts_with(b"##FASTA"))
    {
        if !l.starts_with(b"#") && l.iter().filter(|&&b| b == 9).count() == 8 {
            data.extend_from_slice(l);
            data.push(10);
        }
    }
    assert!(!data.is_empty());
    let data = data.repeat(16);
    projections("gff", &data, 9);
    for rate in [1, 50, 100] {
        let expected: Vec<_> = data
            .split_inclusive(|&b| b == 10)
            .enumerate()
            .filter(|(i, _)| (i + 1) % 100 < rate)
            .map(|(_, l)| l[..l.len() - 1].rsplit(|&b| b == 9).next().unwrap().len())
            .collect();
        for (name, narrow, limit) in [
            ("native", false, 0),
            ("u32", true, usize::MAX),
            ("fallback", true, 128),
        ] {
            measure(&format!("filter {rate} {name}"), &expected, || {
                filtered(data.as_slice(), rate, narrow, limit)
            });
        }
    }
}

// Linux-only microbenchmark on a private anonymous copy of the input.
#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
fn mapped(data: &[u8]) {
    use std::{
        ffi::c_void,
        io::{Seek, Write},
        os::fd::AsRawFd,
    };
    unsafe extern "C" {
        fn mmap(
            addr: *mut c_void,
            len: usize,
            prot: i32,
            flags: i32,
            fd: i32,
            offset: i64,
        ) -> *mut c_void;
        fn munmap(addr: *mut c_void, len: usize) -> i32;
    }
    let path = std::env::temp_dir().join(format!("helixtsv-{}", std::process::id()));
    let mut file = std::fs::File::options()
        .create_new(true)
        .read(true)
        .write(true)
        .open(&path)
        .unwrap();
    std::fs::remove_file(path).unwrap();
    file.write_all(data).unwrap();
    let expected = filtered(data, 100, false, 0);
    measure("memory TSV", &expected, || filtered(data, 100, false, 0));
    measure("file TSV", &expected, || {
        file.rewind().unwrap();
        filtered(&file, 100, false, 0)
    });
    measure("mapping TSV", &expected, || {
        // SAFETY: Private read-only mapping covers the unlinked file, which remains
        // unchanged until the borrowed slice is consumed and the mapping released.
        unsafe {
            let ptr = mmap(std::ptr::null_mut(), data.len(), 1, 2, file.as_raw_fd(), 0);
            assert_ne!(ptr as isize, -1);
            let result = filtered(
                std::slice::from_raw_parts(ptr.cast(), data.len()),
                100,
                false,
                0,
            );
            assert_eq!(munmap(ptr, data.len()), 0);
            result
        }
    });
}

fn partition(data: &[u8], n: usize) -> Vec<&[u8]> {
    assert!(n > 0);
    let mut result = Vec::new();
    let mut start = 0;
    for i in 1..n {
        let at = data.len() / n * i;
        if at <= start {
            continue;
        }
        let end = if data[at - 1] == 10 {
            at
        } else if let Some(k) = memchr::memchr(10, &data[at..]) {
            at + k + 1
        } else {
            break;
        };
        result.push(&data[start..end]);
        start = end;
    }
    if start < data.len() {
        result.push(&data[start..]);
    }
    result
}

fn prices(data: &[u8], threshold: u64) -> (u64, Vec<u8>) {
    let mut sum = 0;
    let mut out = Vec::new();
    TsvReader::new(data)
        .for_each_row(9, |r| {
            let price = std::str::from_utf8(r.get_bytes(7).unwrap())
                .unwrap()
                .parse::<u64>()
                .unwrap();
            sum += price;
            if price >= threshold {
                out.extend_from_slice(r.as_line());
                out.push(10);
            }
            Ok(())
        })
        .unwrap();
    (sum, out)
}

fn host(data: &[u8]) {
    for sample in [
        b"".as_slice(),
        b"\nabc\r\n012345678901234567890123456789\nz",
        data,
    ] {
        for n in [1, 2, 4, 16] {
            let parts = partition(sample, n);
            assert!(parts.len() <= n && parts.iter().all(|p| !p.is_empty()));
            assert!(parts.iter().rev().skip(1).all(|p| p.ends_with(b"\n")));
            assert_eq!(parts.concat(), sample);
        }
    }
    let body = &data[memchr::memchr(10, data).unwrap() + 1..];
    let mut rowset = body.to_vec();
    if !rowset.ends_with(b"\n") {
        rowset.push(10);
    }
    for copies in [1, 8] {
        let bytes = rowset.repeat(copies);
        for threshold in [u64::MAX, 15000, 0] {
            let expected = prices(&bytes, threshold);
            println!(
                "input {} output {} sum {}",
                bytes.len(),
                expected.1.len(),
                expected.0
            );
            for n in [1, 2, 4] {
                measure(&format!("host {copies} {threshold} {n}"), &expected, || {
                    if n == 1 {
                        return prices(&bytes, threshold);
                    }
                    std::thread::scope(|s| {
                        let jobs: Vec<_> = partition(&bytes, n)
                            .into_iter()
                            .map(|part| s.spawn(move || prices(part, threshold)))
                            .collect();
                        let pieces: Vec<_> = jobs.into_iter().map(|j| j.join().unwrap()).collect();
                        let mut out = Vec::with_capacity(pieces.iter().map(|p| p.1.len()).sum());
                        let mut total = 0;
                        for (sum, bytes) in pieces {
                            total += sum;
                            out.extend(bytes);
                        }
                        (total, out)
                    })
                });
            }
        }
    }
}

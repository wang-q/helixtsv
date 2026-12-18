use criterion::{criterion_group, criterion_main, Criterion, Throughput};
use helixtsv::{Row, TsvReader};
use std::hint::black_box;

fn scan(data: &[u8], method: &str, col: usize, mut emit: impl FnMut(&[u8])) {
    if method == "indexed" {
        let mut reader = TsvReader::new(data);
        reader
            .for_each_row(9, |r| {
                emit(if col == 0 {
                    r.as_line()
                } else {
                    r.get_bytes(col).unwrap()
                });
                Ok(())
            })
            .unwrap();
        return;
    }
    let mut visit = |line: &[u8]| {
        if col == 0 {
            emit(line);
            return;
        }
        let mut start = 0;
        for (i, end) in memchr::memchr_iter(9, line).chain([line.len()]).enumerate() {
            if i + 1 == col {
                emit(&line[start..end]);
                return;
            }
            start = end + 1;
        }
        panic!("missing column");
    };
    if method == "slice" {
        let mut start = 0;
        for end in memchr::memchr_iter(10, data) {
            let line = &data[start..end];
            visit(line.strip_suffix(b"\r").unwrap_or(line));
            start = end + 1;
        }
        if start < data.len() {
            visit(data[start..].strip_suffix(b"\r").unwrap_or(&data[start..]));
        }
    } else {
        let mut reader = TsvReader::new(data);
        let callback = |line: &[u8]| {
            visit(line);
            Ok(())
        };
        if method == "line" {
            reader.for_each_line(callback)
        } else {
            reader.for_each_line_legacy(callback)
        }
        .unwrap();
    }
}
fn compare(c: &mut Criterion) {
    for cols in [5, 100] {
        let mut data = Vec::new();
        for i in 0..2000 {
            for j in 1..=cols {
                if j > 1 {
                    data.push(9);
                }
                if i % 17 != 0 {
                    data.extend(format!("r{i}c{j}").bytes());
                }
            }
            if i != 1999 {
                if i % 2 == 0 {
                    data.push(13);
                }
                data.push(10);
            }
        }
        let mut g = c.benchmark_group(format!("cols{cols}"));
        g.throughput(Throughput::Bytes(data.len() as u64));
        for col in [0, 3, cols] {
            let expected: Vec<_> = data
                .split(|b| *b == 10)
                .map(|x| {
                    let x = x.strip_suffix(b"\r").unwrap_or(x);
                    if col == 0 {
                        x
                    } else {
                        x.split(|b| *b == 9).nth(col - 1).unwrap()
                    }
                })
                .collect();
            for method in ["indexed", "line", "legacy", "slice"] {
                let mut i = 0;
                scan(&data, method, col, |x| {
                    assert_eq!(x, expected[i]);
                    i += 1;
                });
                assert_eq!(i, 2000);
                g.bench_function(format!("{method}_{col}"), |b| {
                    b.iter(|| {
                        scan(black_box(&data), method, col, |x| {
                            black_box(x);
                        })
                    })
                });
            }
        }
    }
}
fn copy_to_vec(c: &mut Criterion) {
    let data: Vec<u8> = (0..8 * 1024 * 1024).map(|i| (i % 251) as u8).collect();
    let mut group = c.benchmark_group("copy_to_vec");
    group.throughput(Throughput::Bytes(data.len() as u64));
    for method in ["std", "stream", "append"] {
        let mut out = Vec::with_capacity(data.len());
        let mut run = || {
            out.clear();
            let mut input = black_box(data.as_slice());
            let n = match method {
                "std" => std::io::copy(&mut input, &mut out),
                "stream" => TsvReader::new(input).copy_remainder_to(&mut out),
                "append" => TsvReader::new(input).append_remainder_to(&mut out),
                _ => unreachable!(),
            }
            .unwrap();
            black_box(&out);
            n
        };
        assert_eq!(run(), data.len() as u64);
        group.bench_function(method, |b| b.iter(&mut run));
        assert_eq!(out, data);
    }
}
criterion_group!(benches, compare, copy_to_vec);
criterion_main!(benches);

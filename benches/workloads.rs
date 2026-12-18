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

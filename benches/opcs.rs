#![forbid(unsafe_code)]

use criterion::{Criterion, criterion_group, criterion_main};
use opcs_core::{Category, Classification, Code, check_sequence};
use std::hint::black_box;

fn benchmarks(c: &mut Criterion) {
    for input in ["H22.9", "H229", "H22.x"] {
        c.bench_function(&format!("Code::parse/{input}"), |b| {
            b.iter(|| Code::parse(black_box(input)))
        });
    }
    c.bench_function("Category::parse", |b| {
        b.iter(|| Category::parse(black_box("O55")))
    });
    let codes =
        ["O55.1", "Y76.7", "Z94.2", "E07.8", "H68.1"].map(|s| s.parse().expect("benchmark code"));
    c.bench_function("check_sequence", |b| {
        b.iter(|| check_sequence(black_box(&codes)))
    });
    let rows: String = (0..1000)
        .map(|n| format!("A{n:03}\tSynthetic title {n}\n"))
        .collect();
    let release = Classification::from_reader(rows.as_bytes()).expect("synthetic rows");
    c.bench_function("Classification::from_reader/1000", |b| {
        b.iter(|| Classification::from_reader(black_box(rows.as_bytes())))
    });
    c.bench_function("Classification::search/1000", |b| {
        b.iter(|| release.search(black_box("title 12")))
    });
    let categories: Vec<_> = (0..100)
        .map(|n| Category::parse(&format!("A{n:02}")).expect("synthetic category"))
        .collect();
    c.bench_function("Classification::codes_in/100-categories", |b| {
        b.iter(|| {
            black_box(&categories)
                .iter()
                .map(|&category| release.codes_in(category).count())
                .sum::<usize>()
        })
    });
}

criterion_group!(benches, benchmarks);
criterion_main!(benches);

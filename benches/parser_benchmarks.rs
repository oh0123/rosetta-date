use criterion::{Criterion, criterion_group, criterion_main};
use rosetta_date::parse;
use std::hint::black_box;

fn bench_unix_timestamp(c: &mut Criterion) {
    c.bench_function("parse unix timestamp", |b| {
        b.iter(|| parse(black_box("1620021848429")))
    });
}

fn bench_rfc3339(c: &mut Criterion) {
    c.bench_function("parse rfc3339", |b| {
        b.iter(|| parse(black_box("2021-05-01T01:17:02.604456Z")))
    });
}

fn bench_natural_language(c: &mut Criterion) {
    c.bench_function("parse natural language", |b| {
        b.iter(|| parse(black_box("2 hours ago")))
    });
}

fn bench_multi_language(c: &mut Criterion) {
    c.bench_function("parse spanish date", |b| {
        b.iter(|| parse(black_box("29 de agosto de 2023")))
    });
    c.bench_function("parse chinese date", |b| {
        b.iter(|| parse(black_box("2014年04月08日11时25分18秒")))
    });
}

criterion_group!(
    benches,
    bench_unix_timestamp,
    bench_rfc3339,
    bench_natural_language,
    bench_multi_language
);
criterion_main!(benches);

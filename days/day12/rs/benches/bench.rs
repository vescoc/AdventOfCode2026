use std::hint;

use criterion::{Criterion, criterion_group, criterion_main};

use day12 as day;

const INPUT: &str = include_str!("../../input");

pub fn criterion_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("day12");
    group.bench_function("part 1", |b| {
        b.iter(|| hint::black_box(day::part_1(hint::black_box(INPUT))));
    });

    #[cfg(feature = "lazy")]
    group.bench_function("part 1 lazy", |b| {
        b.iter(|| hint::black_box(day::lazy::part_1(hint::black_box(INPUT))));
    });

    #[cfg(feature = "eager")]
    group.bench_function("part 1 eager", |b| {
        b.iter(|| hint::black_box(day::eager::part_1(hint::black_box(INPUT))));
    });

    group.finish();
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);

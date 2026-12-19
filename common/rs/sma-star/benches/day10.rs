use std::hint;

use criterion::Criterion;

#[allow(clippy::module_inception, reason = "IDC")]
#[path = "../tests/day10.rs"]
mod day10;

#[allow(clippy::wildcard_imports)]
use day10::*;

pub fn criterion_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("day10");
    group.sample_size(10);

    if false {
        let (region, shelters, distances, wh) = sma_star_region(ROBOTS_3_1_INPUT);
        group.bench_function("robots_3_1", |b| {
            b.iter(|| {
                hint::black_box(sma_star_n::<{ 1024 * 8 }, 3, 2000>(
                    &region, &shelters, &distances, wh,
                ))
            });
        });
    }

    if true {
        let (region, shelters, distances, wh) = sma_star_region(ROBOTS_3_2_INPUT);
        group.bench_function("robots_3_2", |b| {
            b.iter(|| {
                hint::black_box(sma_star_n::<{ 1024 * 8 }, 3, 2000>(
                    &region, &shelters, &distances, wh,
                ))
            });
        });
    }

    if false {
        let (region, shelters, distances, wh) = sma_star_region(ROBOTS_4_1_INPUT);
        group.bench_function("robots_4_1", |b| {
            b.iter(|| {
                hint::black_box(sma_star_n::<{ 1024 * 8 }, 4, 2000>(
                    &region, &shelters, &distances, wh,
                ))
            });
        });
    }

    if false {
        let (region, shelters, distances, wh) = sma_star_region(ROBOTS_4_2_INPUT);
        group.bench_function("robots_4_2", |b| {
            b.iter(|| {
                hint::black_box(sma_star_n::<{ 1024 * 8 }, 4, 2000>(
                    &region, &shelters, &distances, wh,
                ))
            });
        });
    }

    if false {
        let (region, shelters, distances, wh) = sma_star_region(ROBOTS_12_1_INPUT);
        group.bench_function("robots_12_1", |b| {
            b.iter(|| {
                hint::black_box(sma_star_n::<{ 1024 * 8 }, 12, 2000>(
                    &region, &shelters, &distances, wh,
                ))
            });
        });
    }
}

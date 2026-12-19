use criterion::{criterion_group, criterion_main};

mod day10;
mod simple;

criterion_group!(
    benches,
    simple::criterion_benchmark,
    day10::criterion_benchmark,
);
criterion_main!(benches);

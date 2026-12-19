use criterion::Criterion;

use sma_star::{Graph, search};

/// # Panics
pub fn simple1() {
    struct Simple;

    impl Graph for Simple {
        type State = usize;
        type Cost = usize;

        fn successors(&self, state: &Self::State, mut emit: impl FnMut(Self::State, usize)) {
            match state {
                0 => {
                    emit(1, 13);
                    emit(2, 2);
                    emit(3, 19);
                }
                1 => {
                    emit(3, 5);
                }
                2 => {
                    emit(3, 7);
                }
                3 => {
                    emit(1, 11);
                }
                _ => unreachable!(),
            }
        }
    }

    let h = |id: &usize| usize::from(*id == 3);
    assert_eq!(
        search::<7, 3, _, _, _>(&Simple, 0, h, |id| *id == 3, 4),
        Some(9)
    );
}

/// # Panics
pub fn simple2() {
    struct Simple;

    impl Graph for Simple {
        type State = &'static str;
        type Cost = usize;

        fn successors(&self, state: &Self::State, mut emit: impl FnMut(Self::State, usize)) {
            match *state {
                "S" => {
                    emit("A", 4);
                    emit("B", 3);
                    emit("C", 5);
                }
                "A" => {
                    emit("S", 4);
                    emit("G", 2);
                }
                "B" => {
                    emit("S", 3);
                    emit("G", 2);
                }
                "C" => {
                    emit("S", 5);
                    emit("G", 1);
                }
                _ => {}
            }
        }
    }

    let h = |id: &&str| match *id {
        "S" => 3,
        "A" | "G" => 0,
        "B" => 2,
        "C" => 1,
        _ => unreachable!(),
    };
    assert_eq!(
        search::<7, 3, _, _, _>(&Simple, "S", h, |id| *id == "G", 3),
        Some(5)
    );
}

pub fn criterion_benchmark(c: &mut Criterion) {
    c.bench_function("simple::simple1", |b| {
        b.iter(simple1);
    });
    c.bench_function("simple::simple2", |b| {
        b.iter(simple2);
    });
}

use core::fmt::Write as _;

use super::String;

type Vars<K, V> = heapless::index_map::FnvIndexMap<K, V, 1024>;

use z3::ast::{Int, Real};
use z3::{SatResult, Solver};

use super::{Instruction, Point2D, parse_instruction};

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_2(data: &str) -> String {
    let mut vars = Vars::new();
    for instruction in data.lines().map(|line| {
        let (_, instruction) = parse_instruction(line).expect("invalid instruction");
        instruction
    }) {
        match instruction {
            Instruction::At(id, _) => {
                vars.entry(id)
                    .or_insert_with(|| (Real::fresh_const(id), Real::fresh_const(id)))
                    .unwrap();
            }
            Instruction::From(id, _, from) => {
                vars.entry(id)
                    .or_insert_with(|| (Real::fresh_const(id), Real::fresh_const(id)))
                    .unwrap();
                vars.entry(from)
                    .or_insert_with(|| (Real::fresh_const(from), Real::fresh_const(from)))
                    .unwrap();
            }
            Instruction::Between(id, a, b) => {
                vars.entry(id)
                    .or_insert_with(|| (Real::fresh_const(id), Real::fresh_const(id)))
                    .unwrap();
                vars.entry(a)
                    .or_insert_with(|| (Real::fresh_const(a), Real::fresh_const(a)))
                    .unwrap();
                vars.entry(b)
                    .or_insert_with(|| (Real::fresh_const(b), Real::fresh_const(b)))
                    .unwrap();
            }
        }
    }

    let solver = Solver::new();
    for instruction in data.lines().map(|line| {
        let (_, instruction) = parse_instruction(line).expect("invalid instruction");
        instruction
    }) {
        match instruction {
            Instruction::At(id, Point2D(x, y)) => {
                let id = &vars[id];

                solver.assert(Real::eq(&id.0, Real::from_int(&Int::from_i64(x))));
                solver.assert(Real::eq(&id.1, Real::from_int(&Int::from_i64(y))));
            }
            Instruction::From(id, Point2D(dx, dy), from) => {
                let id = &vars[id];
                let from = &vars[from];

                solver.assert(Real::eq(
                    &id.0,
                    &from.0 + Real::from_int(&Int::from_i64(dx)),
                ));
                solver.assert(Real::eq(
                    &id.1,
                    &from.1 + Real::from_int(&Int::from_i64(dy)),
                ));
            }
            Instruction::Between(id, a, b) => {
                let id = &vars[id];
                let a = &vars[a];
                let b = &vars[b];

                solver.assert(Real::eq(
                    &id.0,
                    (&a.0 + &b.0) / Real::from_int(&Int::from_i64(2)),
                ));
                solver.assert(Real::eq(
                    &id.1,
                    (&a.1 + &b.1) / Real::from_int(&Int::from_i64(2)),
                ));
            }
        }
    }

    assert!(SatResult::Sat == solver.check(), "no solutions");

    let x = &vars["X"];
    let solution = solver
        .solutions([&x.0, &x.1], true)
        .next()
        .unwrap()
        .map(|value| {
            let (den, num) = value.as_rational().unwrap();
            den / num
        });

    let mut result = String::new();
    write!(&mut result, "{},{}", solution[0], solution[1]).unwrap();

    result
}

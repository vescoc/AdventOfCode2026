#![no_std]

type Vec<T> = heapless::Vec<T, 1024>;

use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{i64 as parse_i64, one_of};
use nom::{IResult, Parser};

#[derive(Debug, Copy, Clone)]
enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}

impl Condition {
    fn eval(self, acc: i64) -> bool {
        match self {
            Condition::LessThan(value) => acc < value,
            Condition::GreaterThan(value) => acc > value,
        }
    }
}

#[derive(Debug, Copy, Clone)]
enum Statement {
    Plus(i64),
    Minus(i64),
}

impl Statement {
    fn eval(self, acc: i64) -> i64 {
        match self {
            Statement::Plus(value) => acc + value,
            Statement::Minus(value) => value - acc,
        }
    }
}

fn parse_plus(input: &str) -> IResult<&str, Statement> {
    let (input, _) = tag("acc + ")(input)?;
    let (input, value) = parse_i64(input)?;

    Ok((input, Statement::Plus(value)))
}

fn parse_minus(input: &str) -> IResult<&str, Statement> {
    let (input, value) = parse_i64(input)?;
    let (input, _) = tag(" - acc")(input)?;

    Ok((input, Statement::Minus(value)))
}

fn parse_line(input: &str) -> IResult<&str, (Statement, Option<Condition>)> {
    let (input, _) = tag("acc = ")(input)?;
    let (input, statement) = alt((parse_plus, parse_minus)).parse(input)?;

    let (input, condition) = if input.is_empty() {
        (input, None)
    } else {
        let (input, _) = tag(" if acc ")(input)?;
        let (input, c) = one_of("<>")(input)?;
        let (input, _) = tag(" ")(input)?;
        let (input, value) = parse_i64(input)?;

        let condition = if c == '<' {
            Condition::LessThan(value)
        } else {
            Condition::GreaterThan(value)
        };

        (input, Some(condition))
    };

    Ok((input, (statement, condition)))
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_1(data: &str) -> i64 {
    data.lines()
        .map(|line| parse_line(line).expect("invalid input line").1)
        .fold(2026, |acc, (statement, condition)| {
            if condition.is_none_or(|condition| condition.eval(acc)) {
                statement.eval(acc)
            } else {
                acc
            }
        })
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_2(data: &str) -> i64 {
    fn calc(deltas: &[(i64, i64)], target: i64) -> i64 {
        deltas
            .iter()
            .map(|&(start, count)| if target >= start { count } else { 0 })
            .sum()
    }

    let mut deltas = Vec::new();
    deltas
        .extend_from_slice(&[(i64::MIN, 1), (i64::MAX, -1)])
        .unwrap();
    for instruction in data
        .lines()
        .map(|line| parse_line(line).expect("invalid input line").1)
    {
        match instruction {
            (Statement::Plus(x), Some(Condition::LessThan(y))) => {
                let k = calc(&deltas, y - 1);
                for (start, _) in &mut deltas {
                    if *start < y {
                        *start = x.saturating_add(*start);
                    }
                }
                deltas.extend_from_slice(&[(y, k), (y + x, -k)]).unwrap();
            }
            (Statement::Plus(x), Some(Condition::GreaterThan(y))) => {
                let k = calc(&deltas, y);
                for (start, _) in &mut deltas {
                    if *start > y {
                        *start = x.saturating_add(*start);
                    }
                }
                deltas
                    .extend_from_slice(&[(y + 1, -k), (y + 1 + x, k)])
                    .unwrap();
            }
            (Statement::Plus(x), None) => {
                for (start, _) in &mut deltas {
                    *start = x.saturating_add(*start);
                }
            }
            (Statement::Minus(x), Some(Condition::LessThan(y))) => {
                let k = calc(&deltas, y - 1);
                for (start, count) in &mut deltas {
                    if *start < y {
                        *start = (x + 1).saturating_sub(*start);
                        *count = -*count;
                    }
                }
                deltas.extend_from_slice(&[(y, k), (x - y + 1, k)]).unwrap();
            }
            (Statement::Minus(x), Some(Condition::GreaterThan(y))) => {
                let k = calc(&deltas, y);
                for (start, count) in &mut deltas {
                    if *start > y {
                        *start = (x + 1).saturating_sub(*start);
                        *count = -*count;
                    }
                }
                deltas
                    .extend_from_slice(&[(y + 1, -k), (x - y + x, -k)])
                    .unwrap();
            }
            (Statement::Minus(x), None) => {
                for (start, count) in &mut deltas {
                    *start = (x + 1).saturating_sub(*start);
                    *count = -*count;
                }
            }
        }
    }

    calc(&deltas, 2026)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r"acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(INPUT), 3545);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(INPUT), 40);
    }
}

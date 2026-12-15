#![no_std]

extern crate alloc;

use core::range::RangeInclusive;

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

    fn range_eval(
        self,
        RangeInclusive { start, last }: RangeInclusive<i64>,
    ) -> Option<RangeInclusive<i64>> {
        let result = match self {
            Condition::LessThan(value) => RangeInclusive {
                start,
                last: last.min(value - 1),
            },
            Condition::GreaterThan(value) => RangeInclusive {
                start: start.max(value + 1),
                last,
            },
        };
        (!result.is_empty()).then_some(result)
    }

    fn range_eval_inv(
        self,
        RangeInclusive { start, last }: RangeInclusive<i64>,
    ) -> Option<RangeInclusive<i64>> {
        let result = match self {
            Condition::LessThan(value) => RangeInclusive {
                start: start.max(value),
                last,
            },
            Condition::GreaterThan(value) => RangeInclusive {
                start,
                last: last.min(value),
            },
        };
        (!result.is_empty()).then_some(result)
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

    fn range_eval_inv(
        self,
        RangeInclusive {
            mut start,
            mut last,
        }: RangeInclusive<i64>,
    ) -> RangeInclusive<i64> {
        match self {
            Statement::Plus(value) => {
                start -= value;
                last -= value;
            }
            Statement::Minus(value) => {
                let (s, l) = (value - last, value - start);
                start = s;
                last = l;
            }
        }

        RangeInclusive { start, last }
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

fn dedup_to_by<T>(
    src: &mut [T],
    dst: &mut [T],
    mut same_bucket: impl FnMut(&mut T, &mut T) -> bool,
) -> usize
where
    T: Copy,
{
    let mut k = 0;
    let mut i = 0;
    let mut j = 1;

    let len = src.len();
    while j < len {
        // SAFETY: j < src.len()
        let (pre, post) = unsafe { src.split_at_mut_unchecked(j) };

        // SAFETY: pre.len() == j > i
        let p = unsafe { pre.get_unchecked_mut(i) };
        for x in post {
            if !same_bucket(x, p) {
                break;
            }
            j += 1;
        }

        dst[k] = *p;
        k += 1;

        i = j;
        j = i + 1;
    }

    if i < len {
        dst[k] = src[i];
        k += 1;
    }

    k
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

fn new_vec<const SIZE: usize>() -> alloc::boxed::Box<[RangeInclusive<i64>]> {
    let mut vec = alloc::boxed::Box::<[RangeInclusive<i64>]>::new_zeroed_slice(SIZE);
    for v in &mut vec {
        v.write(RangeInclusive {
            start: 0,
            last: 0,
        });
    }

    // SAFETY: initialized
    unsafe { core::mem::transmute(vec) }
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_2(data: &str) -> i64 {
    const SIZE: usize = 120_000;

    let mut ranges = new_vec::<SIZE>();
    ranges[0] = RangeInclusive {
        start: 2026,
        last: 2026,
    };
    let mut scratch = new_vec::<SIZE>();
    
    let mut ranges_len = 1;

    for (statement, condition) in data
        .lines()
        .rev()
        .map(|line| parse_line(line).expect("invalid input line").1)
    {
        if let Some(condition) = condition {
            ranges_len = ranges
                .iter()
                .take(ranges_len)
                .flat_map(|&range| {
                    [
                        condition.range_eval_inv(range),
                        condition.range_eval(statement.range_eval_inv(range)),
                    ]
                    .into_iter()
                    .flatten()
                })
                .zip(&mut scratch) // danger!!!
                .map(|(data, range)| *range = data)
                .count();

            assert!(ranges_len < scratch.len(), "SCRATCH FULL!");

            scratch[..ranges_len]
                .sort_unstable_by(|p, x| p.start.cmp(&x.start).then(p.last.cmp(&x.last)));

            ranges_len = dedup_to_by(&mut scratch[..ranges_len], &mut ranges, |x, p| {
                if p.last + 1 >= x.start {
                    // overlapping
                    p.last = p.last.max(x.last);
                    true
                } else {
                    false
                }
            });
        } else {
            for range in &mut ranges[..ranges_len] {
                *range = statement.range_eval_inv(*range);
            }
        }
    }

    ranges
        .into_iter()
        .take(ranges_len)
        .map(|RangeInclusive { start, last }| last - start + 1)
        .sum()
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

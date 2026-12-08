// #![no_std]

use std::collections::HashMap;

pub mod z3;

use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{alpha1, one_of, u64 as parse_u64};
use nom::{IResult, Parser};

type Point2D = (i64, i64);

#[derive(Debug, Copy, Clone)]
enum Instruction<'a> {
    At(&'a str, Point2D),
    From(&'a str, Point2D, &'a str),
    Between(&'a str, &'a str, &'a str),
}

impl<'a> Instruction<'a> {
    #[must_use]
    pub fn id(&self) -> &'a str {
        match self {
            Instruction::At(id, ..) | Instruction::From(id, ..) | Instruction::Between(id, ..) => id,
        }
    }
}

fn parse_id(input: &str) -> IResult<&str, &str> {
    alpha1(input)
}

fn parse_signed(input: &str) -> IResult<&str, i64> {
    let (input, sign) = {
        if let Ok((input, sign)) = one_of::<_, _, nom::error::Error<&str>>("-+")(input) {
            (input, if sign == '-' { -1 } else { 1 })
        } else {
            (input, 1)
        }
    };
    let (input, value) = parse_u64(input)?;

    Ok((input, value.cast_signed() * sign))
}

fn parse_point2d(input: &str) -> IResult<&str, Point2D> {
    let (input, x) = parse_signed(input)?;
    let (input, _) = tag(",")(input)?;
    let (input, y) = parse_signed(input)?;

    Ok((input, (x, y)))
}

fn parse_at<'a>(id: &'a str) -> impl Fn(&'a str) -> IResult<&'a str, Instruction<'a>> {
    |input| {
        let (input, _) = tag("at ")(input)?;
        let (input, point) = parse_point2d(input)?;

        Ok((input, Instruction::At(id, point)))
    }
}

fn parse_from<'a>(id: &'a str) -> impl Fn(&'a str) -> IResult<&'a str, Instruction<'a>> {
    |input| {
        let (input, point) = parse_point2d(input)?;
        let (input, _) = tag(" from ")(input)?;
        let (input, from) = parse_id(input)?;

        Ok((input, Instruction::From(id, point, from)))
    }
}

fn parse_between<'a>(id: &'a str) -> impl Fn(&'a str) -> IResult<&'a str, Instruction<'a>> {
    |input| {
        let (input, _) = tag("between ")(input)?;
        let (input, a) = parse_id(input)?;
        let (input, _) = tag(" and ")(input)?;
        let (input, b) = parse_id(input)?;

        Ok((input, Instruction::Between(id, a, b)))
    }
}

fn parse_instruction(input: &str) -> IResult<&str, Instruction<'_>> {
    let (input, id) = parse_id(input)?;
    let (input, _) = tag(" is ")(input)?;
    alt((parse_at(id), parse_from(id), parse_between(id))).parse(input)
}

fn get_location<'a>(
    memory: &mut HashMap<&'a str, Point2D>,
    instructions: &HashMap<&'a str, Instruction<'a>>,
    target: &'a str,
) -> Point2D {
    if let Some(result) = memory.get(target) {
        return *result;
    }

    let value = match instructions.get(target) {
        Some(Instruction::At(_, value)) => *value,
        Some(Instruction::From(_, (dx, dy), from)) => {
            let (x, y) = get_location(memory, instructions, from);

            (x + dx, y + dy)
        }
        Some(Instruction::Between(_, a, b)) => {
            let (ax, ay) = get_location(memory, instructions, a);
            let (bx, by) = get_location(memory, instructions, b);

            (ax.midpoint(bx), ay.midpoint(by))
        }
        _ => unreachable!("cannot find '{target}'"),
    };

    memory.insert(target, value);

    value
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_1(data: &str) -> Point2D {
    let instructions = data
        .lines()
        .map(|line| {
            let (_, instruction) = parse_instruction(line).expect("invalid instruction");
            (instruction.id(), instruction)
        })
        .collect::<HashMap<_, _>>();
    
    let mut memory = HashMap::with_capacity(1024);
    get_location(&mut memory, &instructions, "SHOVEL")
}

pub use z3::part_2;

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(INPUT), (10185, 13797));
    }
}

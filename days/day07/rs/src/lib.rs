#![no_std]

use core::ops;
use core::fmt::Write as _;

type String = heapless::String<32>;
type Exprs<T> = heapless::Vec<T, 1000>;
type Memory<K, V> = heapless::index_map::FnvIndexMap<K, V, 1024>;
type Instructions<K, V> = heapless::index_map::FnvIndexMap<K, V, 1024>;

#[cfg(feature = "z3")]
pub mod z3;

use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{alpha1, one_of, u64 as parse_u64};
use nom::{IResult, Parser};

use expr::{Expr, Num};

type Float = f32;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Point2D<N>(N, N);

impl Num<Float> for Point2D<Float> {
    fn is_eq(&self, Point2D(x, y): &Self) -> bool {
        (self.0 - *x).abs() < 1e-6 && (self.1 - *y).abs() < 1e-6
    }
}

impl ops::AddAssign<Point2D<Float>> for Point2D<Float> {
    fn add_assign(&mut self, Point2D(x, y): Self) {
        self.0 += x;
        self.1 += y;
    }
}

impl ops::SubAssign<Point2D<Float>> for Point2D<Float> {
    fn sub_assign(&mut self, Point2D(x, y): Self) {
        self.0 -= x;
        self.1 -= y;
    }
}

impl ops::MulAssign<Float> for Point2D<Float> {
    fn mul_assign(&mut self, k: Float) {
        self.0 *= k;
        self.1 *= k;
    }
}

impl ops::DivAssign<Float> for Point2D<Float> {
    fn div_assign(&mut self, k: Float) {
        self.0 /= k;
        self.1 /= k;
    }
}

impl ops::Mul<Point2D<Float>> for Float {
    type Output = Point2D<Float>;

    fn mul(self, Point2D(x, y): Point2D<Float>) -> Self::Output {
        Point2D(self * x, self * y)
    }
}

impl ops::Div<Float> for Point2D<Float> {
    type Output = Self;

    fn div(self, k: Float) -> Self::Output {
        Point2D(self.0 / k, self.1 / k)
    }
}

impl ops::Mul<Float> for Point2D<Float> {
    type Output = Self;

    fn mul(self, k: Float) -> Self::Output {
        Point2D(self.0 * k, self.1 * k)
    }
}

#[derive(Debug, Copy, Clone)]
enum Instruction<'a> {
    At(&'a str, Point2D<i64>),
    From(&'a str, Point2D<i64>, &'a str),
    Between(&'a str, &'a str, &'a str),
}

impl<'a> Instruction<'a> {
    #[must_use]
    pub fn id(&self) -> &'a str {
        match self {
            Instruction::At(id, ..) | Instruction::From(id, ..) | Instruction::Between(id, ..) => {
                id
            }
        }
    }
}

impl<'a> From<Instruction<'a>> for Expr<&'a str, Float, Point2D<Float>, 16> {
    #[expect(clippy::cast_precision_loss, reason = "IDC")]
    fn from(instruction: Instruction<'a>) -> Self {
        match instruction {
            Instruction::At(id, Point2D(x, y)) => {
                Expr::new(&[(id, 1.0)], Point2D(x as Float, y as Float))
            }
            Instruction::From(id, Point2D(x, y), from) => {
                Expr::new(&[(id, 1.0), (from, -1.0)], Point2D(x as Float, y as Float))
            }
            Instruction::Between(id, a, b) => {
                Expr::new(&[(id, -2.0), (a, 1.0), (b, 1.0)], Point2D(0.0, 0.0))
            }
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

fn parse_point2d(input: &str) -> IResult<&str, Point2D<i64>> {
    let (input, x) = parse_signed(input)?;
    let (input, _) = tag(",")(input)?;
    let (input, y) = parse_signed(input)?;

    Ok((input, Point2D(x, y)))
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
    memory: &mut Memory<&'a str, Point2D<i64>>,
    instructions: &Instructions<&'a str, Instruction<'a>>,
    target: &'a str,
) -> Point2D<i64> {
    if let Some(result) = memory.get(target) {
        return *result;
    }

    let value = match instructions.get(target) {
        Some(Instruction::At(_, value)) => *value,
        Some(Instruction::From(_, Point2D(dx, dy), from)) => {
            let Point2D(x, y) = get_location(memory, instructions, from);

            Point2D(x + dx, y + dy)
        }
        Some(Instruction::Between(_, a, b)) => {
            let Point2D(ax, ay) = get_location(memory, instructions, a);
            let Point2D(bx, by) = get_location(memory, instructions, b);

            Point2D(ax.midpoint(bx), ay.midpoint(by))
        }
        _ => unreachable!("cannot find '{target}'"),
    };

    memory.insert(target, value).unwrap();

    value
}

pub use part_1_r as part_1;
pub use part_2_expr as part_2;

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_1_r(data: &str) -> String {
    let mut instructions = Instructions::new();
    for line in data.lines() {
        let instruction = parse_instruction(line).expect("invalid instruction line").1;
        instructions.insert(instruction.id(), instruction).unwrap();
    }

    let mut memory = Memory::new();
    let Point2D(x, y) = get_location(&mut memory, &instructions, "SHOVEL");

    let mut result = String::new();
    write!(&mut result, "{x},{y}").unwrap();

    result
}

fn solve_expr(data: &str, target: &str) -> String {
    let mut exprs = Exprs::new();
    for line in data.lines() {
        let instruction = parse_instruction(line).expect("invalid instruction line").1;
        let expr: Expr<_, _, _, _> = instruction.into();
        exprs.push(expr).unwrap();
    }

    expr::reduce(&mut exprs);

    let Point2D(x, y) = exprs
        .iter()
        .filter_map(Expr::solution)
        .find_map(|(id, Point2D(x, y))| {
            if id == target {
                Some(Point2D(x, y))
            } else {
                None
            }
        })
        .unwrap();

    let mut result = String::new();
    write!(&mut result, "{x},{y}").unwrap();

    result
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_1_expr(data: &str) -> String {
    solve_expr(data, "SHOVEL")
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_2_expr(data: &str) -> String {
    solve_expr(data, "X")
}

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
        assert_eq!(part_1(INPUT), "10185,13797");
    }

    #[test]
    fn test_part_1_r_vs_expr() {
        assert_eq!(part_1_r(INPUT), part_1_expr(INPUT));
    }

    #[cfg(all(feature = "input", feature = "z3"))]
    #[test]
    fn test_part_2_z3_vs_expr() {
        let input = include_str!("../../input");
        
        assert_eq!(z3::part_2(input), part_2_expr(input));
    }
}

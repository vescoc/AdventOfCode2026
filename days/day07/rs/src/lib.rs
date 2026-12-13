#![no_std]

use core::fmt::{Debug, Write as _};
use core::hash::Hash;
use core::ops;

type String = heapless::String<32>;
type Var = heapless::String<6>;
type Exprs<T> = heapless::Vec<T, 1000>;
type Memory<K, V> = heapless::index_map::FnvIndexMap<K, V, 1024>;
type Instructions<K, V> = heapless::index_map::FnvIndexMap<K, V, 1024>;
type Vars<K, V> = heapless::index_map::FnvIndexMap<K, V, 1024>;

#[cfg(feature = "z3")]
pub mod z3;

use nom::IResult;
use nom::bytes::complete::tag;
use nom::character::complete::{alpha1, one_of, u64 as parse_u64};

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
enum Instruction<ID> {
    At(ID, Point2D<i64>),
    From(ID, Point2D<i64>, ID),
    Between(ID, ID, ID),
}

impl<ID> Instruction<ID>
where
    ID: Copy,
{
    #[must_use]
    pub fn id(&self) -> ID {
        match self {
            Instruction::At(id, ..) | Instruction::From(id, ..) | Instruction::Between(id, ..) => {
                *id
            }
        }
    }
}

impl<ID> From<Instruction<ID>> for Expr<ID, Float, Point2D<Float>, 16>
where
    ID: Eq + Hash,
    ID: Copy,
    ID: Debug,
{
    #[expect(clippy::cast_precision_loss, reason = "IDC")]
    fn from(instruction: Instruction<ID>) -> Self {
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

trait IdParser {
    type Output<'l>: Copy;

    fn parse<'a>(&mut self, id: &'a str) -> Self::Output<'a>;
}

struct VarsIdParser(u16, Vars<Var, u16>);

impl IdParser for VarsIdParser {
    type Output<'l> = u16;

    fn parse<'a>(&mut self, id: &'a str) -> Self::Output<'a> {
        let Self(c, vs) = self;

        *vs.entry(id.try_into().unwrap())
            .or_insert_with(|| {
                *c += 1;
                *c
            })
            .unwrap()
    }
}

fn parse_id<'a, P: IdParser>(id_parser: &mut P, input: &'a str) -> IResult<&'a str, P::Output<'a>> {
    let (input, id) = alpha1(input)?;
    Ok((input, id_parser.parse(id)))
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

fn parse_at<'a, P>(
    _: &mut P,
    id: P::Output<'a>,
    input: &'a str,
) -> IResult<&'a str, Instruction<P::Output<'a>>>
where
    P: IdParser,
    P::Output<'a>: Copy,
{
    let (input, _) = tag("at ")(input)?;
    let (input, point) = parse_point2d(input)?;

    Ok((input, Instruction::At(id, point)))
}

fn parse_from<'a, P>(
    id_parser: &mut P,
    id: P::Output<'a>,
    input: &'a str,
) -> IResult<&'a str, Instruction<P::Output<'a>>>
where
    P: IdParser,
    P::Output<'a>: Copy,
{
    let (input, point) = parse_point2d(input)?;
    let (input, _) = tag(" from ")(input)?;
    let (input, from) = parse_id(id_parser, input)?;

    Ok((input, Instruction::From(id, point, from)))
}

fn parse_between<'a, P>(
    id_parser: &mut P,
    id: P::Output<'a>,
    input: &'a str,
) -> IResult<&'a str, Instruction<P::Output<'a>>>
where
    P: IdParser,
    P::Output<'a>: Copy,
{
    let (input, _) = tag("between ")(input)?;
    let (input, a) = parse_id(id_parser, input)?;
    let (input, _) = tag(" and ")(input)?;
    let (input, b) = parse_id(id_parser, input)?;

    Ok((input, Instruction::Between(id, a, b)))
}

fn parse_instruction<'a, P>(
    id_parser: &mut P,
    input: &'a str,
) -> IResult<&'a str, Instruction<P::Output<'a>>>
where
    P: IdParser,
    P::Output<'a>: Copy,
{
    let (input, id) = parse_id(id_parser, input)?;
    let (input, _) = tag(" is ")(input)?;

    if let Ok((input, instruction)) = parse_at(id_parser, id, input) {
        return Ok((input, instruction));
    }

    if let Ok((input, instruction)) = parse_from(id_parser, id, input) {
        return Ok((input, instruction));
    }

    parse_between(id_parser, id, input)
}

fn get_location<'a, P>(
    memory: &mut Memory<P::Output<'a>, Point2D<i64>>,
    instructions: &Instructions<P::Output<'a>, Instruction<P::Output<'a>>>,
    target: P::Output<'a>,
) -> Point2D<i64>
where
    P: IdParser,
    P::Output<'a>: Eq + Hash + Debug,
{
    if let Some(result) = memory.get(&target) {
        return *result;
    }

    let value = match instructions.get(&target) {
        Some(Instruction::At(_, value)) => *value,
        Some(Instruction::From(_, Point2D(dx, dy), from)) => {
            let Point2D(x, y) = get_location::<P>(memory, instructions, *from);

            Point2D(x + dx, y + dy)
        }
        Some(Instruction::Between(_, a, b)) => {
            let Point2D(ax, ay) = get_location::<P>(memory, instructions, *a);
            let Point2D(bx, by) = get_location::<P>(memory, instructions, *b);

            Point2D(ax.midpoint(bx), ay.midpoint(by))
        }
        _ => unreachable!("cannot find '{target:?}'"),
    };

    memory.insert(target, value).unwrap();

    value
}

pub use part_1_r as part_1;
pub use part_2_expr as part_2;

fn parse_instructions(data: &str, target: &str, mut add: impl FnMut(Instruction<u16>)) -> u16 {
    let mut vars = VarsIdParser(0u16, Vars::new());
    for line in data.lines() {
        add(parse_instruction(&mut vars, line)
            .expect("invalid instruction line")
            .1);
    }

    vars.1[target]
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_1_r(data: &str) -> String {
    let mut instructions = Instructions::new();
    let target = parse_instructions(data, "SHOVEL", |instruction: Instruction<u16>| {
        instructions.insert(instruction.id(), instruction).unwrap();
    });

    let mut memory = Memory::new();
    let Point2D(x, y) = get_location::<VarsIdParser>(&mut memory, &instructions, target);

    let mut result = String::new();
    write!(&mut result, "{x},{y}").unwrap();

    result
}

fn solve_expr(data: &str, target: &str) -> String {
    let mut exprs = Exprs::new();
    let target = parse_instructions(data, target, |instruction: Instruction<u16>| {
        exprs.push(instruction.into()).unwrap();
    });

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

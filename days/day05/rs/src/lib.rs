#![no_std]

type Vec<T> = heapless::Vec<T, 16>;
type Deque<T> = heapless::Deque<T, { 1024 * 4 }>;

use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::u64 as parse_u64;
use nom::sequence::delimited;
use nom::{IResult, Parser};

use numset::Set;

#[derive(Debug, Copy, Clone)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replaces(u64, u64),
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, value: u64) -> u64 {
        match self {
            Button::Append(n) => value * 10 + n,
            Button::Multiply(n) => value * n,
            Button::Divide(n) => value / n,
            Button::Replaces(v1, v2) => replaces_instances(*v1, *v2, value),
            Button::Octal => to_octal(value),
            Button::Backspace => value / 10,
        }
    }
}

fn replaces_instances(v1: u64, v2: u64, mut value: u64) -> u64 {
    if value == 0 {
        if v1 == 0 {
            return v2;
        }
        return 0;
    }

    let mut mul = 1;
    let mut result = 0;
    while value > 0 {
        let digit = value % 10;
        value /= 10;

        result += if digit == v1 { v2 } else { digit } * mul;
        mul *= 10;
    }

    result
}

fn to_octal(mut value: u64) -> u64 {
    let mut mul = 1;
    let mut result = 0;
    while value > 0 {
        let digit = value % 8;
        value /= 8;

        result += digit * mul;
        mul *= 10;
    }

    result
}

fn parse_append(part: &str) -> IResult<&str, Button> {
    let (input, value) = parse_u64(part)?;

    Ok((input, Button::Append(value)))
}

fn parse_multiply(part: &str) -> IResult<&str, Button> {
    let (input, _) = tag("*")(part)?;
    let (input, value) = parse_u64(input)?;

    Ok((input, Button::Multiply(value)))
}

fn parse_divide(part: &str) -> IResult<&str, Button> {
    let (input, _) = tag("/")(part)?;
    let (input, value) = parse_u64(input)?;

    Ok((input, Button::Divide(value)))
}

fn parse_replaces(part: &str) -> IResult<&str, Button> {
    let (input, value1) = parse_u64(part)?;
    let (input, _) = tag("->")(input)?;
    let (input, value2) = parse_u64(input)?;

    Ok((input, Button::Replaces(value1, value2)))
}

fn parse_octal(part: &str) -> IResult<&str, Button> {
    let (input, _) = tag("oct").parse(part)?;
    Ok((input, Button::Octal))
}

fn parse_backspace(part: &str) -> IResult<&str, Button> {
    let (input, _) = tag("bksp").parse(part)?;
    Ok((input, Button::Backspace))
}

fn parse_button(part: &str) -> IResult<&str, Button> {
    delimited(
        tag("["),
        alt((
            // parsing order is important
            parse_multiply,
            parse_divide,
            parse_replaces,
            parse_append,
            parse_octal,
            parse_backspace,
        )),
        tag("]"),
    )
    .parse(part)
}

#[expect(clippy::cast_possible_truncation, reason = "values are <= 10000")]
fn push_buttons(
    buttons: &[Button],
    cut_check: impl Fn(u64) -> bool,
    level_check: impl Fn(usize) -> bool,
) -> u64 {
    let mut numbers = [0u128; { 10000usize.div_ceil(core::mem::size_of::<u128>() * 8) }];

    let mut queue = Deque::new();
    queue.push_back((0, 0)).unwrap();
    while let Some((level, value)) = queue.pop_front() {
        for button in buttons {
            let value = button.apply(value);
            if cut_check(value) && numbers.insert(value as usize) && level_check(level + 1) {
                queue.push_back((level + 1, value)).unwrap();
            }
        }
    }

    numbers.elements().map(|value| value as u64).sum()
}

fn solve(data: &str, cut_check: impl Fn(u64) -> bool, level_check: impl Fn(usize) -> bool) -> u64 {
    let buttons = data
        .split_ascii_whitespace()
        .map(|part| parse_button(part).expect("invalid input data").1)
        .collect::<Vec<_>>();

    push_buttons(&buttons, cut_check, level_check)
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_1(data: &str) -> u64 {
    solve(data, |_| true, |level| level <= 2)
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_2(data: &str) -> u64 {
    solve(data, |value| value <= 9999, |_| true)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r"[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(INPUT), 4268);
    }

    #[test]
    #[expect(clippy::unreadable_literal, reason = "spec")]
    fn test_part_2() {
        assert_eq!(part_2(INPUT), 35332647);
    }

    #[test]
    fn test_to_octal() {
        assert_eq!(to_octal(123), 173);
        assert_eq!(to_octal(173), 255);
    }

    #[test]
    fn test_replaces_instances() {
        assert_eq!(replaces_instances(1, 8, 101), 808);
        assert_eq!(replaces_instances(0, 8, 0), 8);
    }
}

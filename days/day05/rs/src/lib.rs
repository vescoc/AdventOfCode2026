#![no_std]

type Vec<T> = heapless::Vec<T, 16>;
type Set<T> = heapless::index_set::FnvIndexSet<T, { 1024 * 16 }>;
type Deque<T> = heapless::Deque<T, { 1024 * 4 }>;

use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::u64 as parse_u64;
use nom::sequence::delimited;
use nom::{IResult, Parser};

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

fn push_buttons<const LEVELS: usize, const CUT: u64>(
    buttons: &[Button],
    initial_value: u64,
) -> u64 {
    let mut numbers = Set::new();

    let mut queue = Deque::new();
    queue.push_back((0, initial_value)).unwrap();
    while let Some((level, value)) = queue.pop_front() {
        for button in buttons {
            let value = button.apply(value);
            if value <= CUT && numbers.insert(value).unwrap() && level + 1 < LEVELS {
                queue.push_back((level + 1, value)).unwrap();
            }
        }
    }

    numbers.into_iter().sum()
}

fn solve<const LEVELS: usize, const CUT: u64>(data: &str) -> u64 {
    let buttons = data
        .split_ascii_whitespace()
        .map(|part| parse_button(part).expect("invalid input data").1)
        .collect::<Vec<_>>();

    push_buttons::<LEVELS, CUT>(&buttons, 0)
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_1(data: &str) -> u64 {
    solve::<3, { u64::MAX }>(data)
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_2(data: &str) -> u64 {
    solve::<{ usize::MAX }, 9999>(data)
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

#![no_std]

type String = heapless::String<1024>;

fn parse_input(data: &str) -> (&str, usize, usize) {
    data.lines().fold(
        ("", 0, 0),
        |(mut seed, mut password_start, mut password_length), line| {
            let (t, v) = line.split_once(": ").expect("invalid input line");
            if t == "Seed" {
                seed = v;
            } else if t == "Password start" {
                password_start = v.parse().expect("invalid password start");
            } else if t == "Password length" {
                password_length = v.parse().expect("invalid password length");
            } else {
                unreachable!("invalid input");
            }

            (seed, password_start, password_length)
        },
    )
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_1(data: &str) -> String {
    solve::<0>(data)
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
#[expect(clippy::unreadable_literal, reason = "spec")]
pub fn part_2(data: &str) -> String {
    solve::<100000000000000>(data)
}

fn solve<const DELTA: u64>(data: &str) -> String {
    let (seed, password_start, password_length) = parse_input(data);

    let seed = seed.as_bytes();

    let seed_len = seed.len() as u64;

    #[expect(
        clippy::cast_possible_truncation,
        reason = "final result is < seed.len(), a valid usize"
    )]
    let index = |mut i: u64| {
        while i >= seed_len {
            let l = i - seed_len;
            let n = ((1 + 8 * l).isqrt() - 1) / 2;
            i = 2 * n + n * (n + 1) / 2 - l;
        }

        i as usize
    };

    let mut result = String::new();
    for i in 0..password_length {
        result
            .push(char::from(
                seed[index(DELTA + i as u64 + password_start as u64 - 1)],
            ))
            .unwrap();
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r"Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(INPUT), "dceacbed");
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(INPUT), "edebcaac");
    }
}

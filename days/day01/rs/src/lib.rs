#![no_std]

use core::cmp::Reverse;

fn solve<S, K>(data: &str, sort_key: S) -> u64
where
    S: FnMut(&(u64, u64)) -> K,
    K: Ord,
{
    let mut id_max = usize::MIN;
    let mut ids = [(0u64, u64::MIN); 1000];
    for line in data.lines() {
        let value = line.parse::<usize>().expect("invalid id");

        id_max = id_max.max(value);

        let (id, count) = &mut ids[value];
        *id = value as u64;
        *count += 1;
    }

    ids[..=id_max].sort_unstable_by_key(sort_key);

    ids.iter()
        .skip_while(|(_, count)| *count == 0)
        .take(3)
        .map(|(id, _)| *id)
        .product()
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_1(data: &str) -> u64 {
    solve(data, |(_, count)| Reverse(*count))
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_2(data: &str) -> u64 {
    solve(data, |(_, count)| *count)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";
    #[test]
    #[expect(clippy::unreadable_literal, reason = "spec")]
    fn test_part_1() {
        assert_eq!(part_1(INPUT), 186276);
    }

    #[test]
    #[expect(clippy::unreadable_literal, reason = "spec")]
    fn test_part_2() {
        assert_eq!(part_2(INPUT), 193050);
    }
}

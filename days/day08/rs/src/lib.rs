#![no_std]

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
#[allow(clippy::cast_possible_truncation)]
pub fn part_1(_data: &str) -> u32 {
    todo!()
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
#[allow(clippy::cast_possible_truncation)]
pub fn part_2(_data: &str) -> i64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r"";

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(INPUT), 42);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(INPUT), 42);
    }
}

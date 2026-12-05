#![no_std]

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_1(_data: &str) -> u64 {
    todo!()
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_2(_data: &str) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r"";

    #[test]
    #[allow(clippy::unreadable_literal)]
    fn test_part_1() {
        assert_eq!(part_1(INPUT), 42);
    }

    #[test]
    #[allow(clippy::unreadable_literal)]
    fn test_part_2() {
        assert_eq!(part_2(INPUT), 42);
    }
}

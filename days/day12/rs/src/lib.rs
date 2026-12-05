#![no_std]

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[allow(clippy::cast_possible_truncation)]
#[must_use]
pub fn part_1(_data: &str) -> usize {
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
}

#![no_std]

#[cfg(feature = "rayon")]
use rayon::prelude::*;

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_1(data: &str) -> u64 {
    let grid = data.as_bytes().trim_ascii();
    let width = grid
        .iter()
        .position(|tile| *tile == b'\n')
        .expect("invalid input data");
    let height = (grid.len() + 1) / (width + 1);

    #[cfg(feature = "rayon")]
    let i = grid.par_chunks(width + 1);

    #[cfg(not(feature = "rayon"))]
    let i = grid.chunks(width + 1);

    i.enumerate()
        .take(height - 1)
        .map(|(y, row)| {
            row.iter()
                .enumerate()
                .take(width - 1)
                .map(|(x, tile)| {
                    if *tile == b'#' {
                        (1..(width - x).min(height - y))
                            .filter(|l| {
                                [(x + l, y), (x, y + l), (x + l, y + l)]
                                    .iter()
                                    .all(|(x, y)| grid[y * (width + 1) + x] == b'#')
                            })
                            .count() as u64
                    } else {
                        0
                    }
                })
                .sum::<u64>()
        })
        .sum()
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_2(data: &str) -> u64 {
    let grid = data.as_bytes().trim_ascii();
    let width = grid
        .iter()
        .position(|tile| *tile == b'\n')
        .expect("invalid input data");
    let height = (grid.len() + 1) / (width + 1);

    let is_tree = |(x, y): (usize, usize), (dx, dy)| {
        matches!(
            (x.checked_add_signed(dx), y.checked_add_signed(dy)),
            (Some(x), Some(y)) if x < width && y < height && grid[y * (width + 1) + x] == b'#',
        )
    };

    #[cfg(feature = "rayon")]
    let i = grid.par_chunks(width + 1);

    #[cfg(not(feature = "rayon"))]
    let i = grid.chunks(width + 1);

    i.enumerate()
        .map(|(a_index, row)| {
            row.iter()
                .take(width)
                .enumerate()
                .map(|(a_x_index, tile)| {
                    if *tile == b'#' {
                        let index = a_index * (width + 1) + a_x_index;
                        let (a_x, a_y) = (index % (width + 1), index / (width + 1));

                        grid.chunks(width + 1)
                            .enumerate()
                            .skip(a_index)
                            .map(|(b_index, row)| {
                                row.iter()
                                    .enumerate()
                                    .take(width)
                                    .skip(a_x + 1)
                                    .filter(|&(b_x_index, tile)| {
                                        if *tile == b'#' {
                                            let index = b_index * (width + 1) + b_x_index;
                                            let (b_x, b_y) =
                                                (index % (width + 1), index / (width + 1));

                                            let (dx, dy) = (
                                                (b_x - a_x).cast_signed(),
                                                (b_y - a_y).cast_signed(),
                                            );

                                            is_tree((a_x, a_y), (-dy, dx))
                                                && is_tree((b_x, b_y), (-dy, dx))
                                        } else {
                                            false
                                        }
                                    })
                                    .count() as u64
                            })
                            .sum()
                    } else {
                        0u64
                    }
                })
                .sum::<u64>()
        })
        .sum::<u64>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1_1() {
        assert_eq!(
            part_1(
                r"#...#
.....
.....
.....
#...#"
            ),
            1,
        );
    }

    #[test]
    fn test_part_1_2() {
        assert_eq!(
            part_1(
                r".#..#
.....
.....
.#..#
.....
"
            ),
            1,
        );
    }

    #[test]
    fn test_part_1_3() {
        assert_eq!(
            part_1(
                r".....
.....
.##..
.##..
....."
            ),
            1,
        );
    }

    #[test]
    fn test_part_1_4() {
        assert_eq!(
            part_1(
                r"#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            1,
        );
    }

    #[test]
    fn test_part_1_5() {
        assert_eq!(
            part_1(
                r"#..#
.##.
.##.
#..#"
            ),
            2,
        );
    }

    #[test]
    fn test_part_1_6() {
        assert_eq!(
            part_1(
                r"#...#
.....
..#.#
.....
#.#.#"
            ),
            2,
        );
    }

    #[test]
    fn test_part_1_7() {
        assert_eq!(
            part_1(
                r"#...#..
.......
..#...#
.......
#...#..
.......
..#...#"
            ),
            2,
        );
    }

    #[test]
    fn test_part_1_8() {
        assert_eq!(
            part_1(
                r".##..
.##.#
.....
#.##.
..##."
            ),
            2,
        );
    }

    #[test]
    fn test_part_1_9() {
        assert_eq!(
            part_1(
                r"#.#.#
.....
#.#.#
.....
#.#.#
"
            ),
            5,
        );
    }

    #[test]
    fn test_part_1_10() {
        assert_eq!(
            part_1(
                r"#####
#####
#####
#####
#####"
            ),
            30,
        );
    }

    #[test]
    fn test_part_2_1() {
        assert_eq!(
            part_2(
                r"#...#
.....
.....
.....
#...#"
            ),
            1,
        );
    }

    #[test]
    fn test_part_2_2() {
        assert_eq!(
            part_2(
                r".#...
....#
.....
#....
...#."
            ),
            1,
        );
    }

    #[test]
    fn test_part_2_3() {
        assert_eq!(
            part_2(
                r"..#..
.....
#...#
.....
..#.."
            ),
            1,
        );
    }

    #[test]
    fn test_part_2_4() {
        assert_eq!(
            part_2(
                r"....#..
.......
#......
.......
......#
.......
..#....
"
            ),
            1,
        );
    }

    #[test]
    fn test_part_2_5() {
        assert_eq!(
            part_2(
                r"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
            ),
            6,
        );
    }

    #[test]
    fn test_part_2_6() {
        assert_eq!(
            part_2(
                r"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            ),
            6,
        );
    }

    #[test]
    fn test_part_2_7() {
        assert_eq!(
            part_2(
                r"#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            5,
        );
    }

    #[test]
    fn test_part_2_8() {
        assert_eq!(
            part_2(
                r"#######
#######
#######
#######
#######
#######
#######"
            ),
            196,
        );
    }
}

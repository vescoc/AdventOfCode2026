#![no_std]

use core::fmt;
use core::ops;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Direction(u8);

impl Direction {
    const NONE: Direction = Direction(0b0000);
    const ALL: Direction = Direction(0b1111);
    const UP: Direction = Direction(0b0001);
    const DOWN: Direction = Direction(0b0010);
    const LEFT: Direction = Direction(0b0100);
    const RIGHT: Direction = Direction(0b1000);
}

impl fmt::Debug for Direction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        write!(f, "0b{:04b}", self.0)
    }
}

impl Default for Direction {
    fn default() -> Self {
        Direction::NONE
    }
}

impl Direction {
    fn len(self) -> u32 {
        self.0.count_ones()
    }

    fn time_to_print(self) -> u64 {
        if self == Direction::UP | Direction::DOWN {
            2
        } else if self == Direction::LEFT | Direction::RIGHT {
            3
        } else if self == Direction::RIGHT | Direction::DOWN {
            5
        } else if self == Direction::LEFT | Direction::DOWN {
            7
        } else if self == Direction::UP | Direction::RIGHT {
            11
        } else if self == Direction::UP | Direction::LEFT {
            13
        } else {
            0
        }
    }

    fn next(self, (mut x, mut y): (usize, usize)) -> (usize, usize) {
        if self & Direction::LEFT != Direction::NONE {
            x -= 1;
        }
        if self & Direction::RIGHT != Direction::NONE {
            x += 1;
        }
        if self & Direction::UP != Direction::NONE {
            y -= 1;
        }
        if self & Direction::DOWN != Direction::NONE {
            y += 1;
        }

        (x, y)
    }

    fn reverse(self) -> Self {
        if self & Direction::LEFT != Direction::NONE {
            return Direction::RIGHT;
        }
        if self & Direction::RIGHT != Direction::NONE {
            return Direction::LEFT;
        }
        if self & Direction::UP != Direction::NONE {
            return Direction::DOWN;
        }
        Direction::UP
    }
}

impl ops::BitOr for Direction {
    type Output = Self;

    fn bitor(self, Direction(other): Self) -> Self {
        Self(self.0 | other)
    }
}

impl ops::BitXor for Direction {
    type Output = Self;

    fn bitxor(self, Direction(other): Self) -> Self {
        Self(self.0 ^ other)
    }
}

impl ops::Not for Direction {
    type Output = Self;

    fn not(self) -> Self {
        Self(!self.0)
    }
}

impl ops::BitAnd for Direction {
    type Output = Self;

    fn bitand(self, Direction(other): Self) -> Self {
        Self(self.0 & other)
    }
}

fn get_current_mut(
    mainboard: &mut [Direction],
    (width, height): (usize, usize),
    index: usize,
) -> (&mut Direction, (Direction, Direction, Direction, Direction)) {
    let (x, y) = (index % width, index / width);

    let [pre, row, post] = mainboard
        .get_disjoint_mut([
            y.checked_sub_signed(1).unwrap_or_default() * width..y * width,
            y * width..(y + 1) * width,
            (y + 1).min(height) * width..(y + 2).min(height) * width,
        ])
        .unwrap();

    let (a, r) = row.split_at_mut(x);

    let (current, r) = r.split_first_mut().unwrap();

    let up = pre.get_mut(x);
    let down = post.get_mut(x);
    let left = a.last_mut();
    let right = r.first_mut();

    (
        current,
        (
            up.copied().unwrap_or_default(),
            down.copied().unwrap_or_default(),
            left.copied().unwrap_or_default(),
            right.copied().unwrap_or_default(),
        ),
    )
}

fn get_current(
    mainboard: &[Direction],
    (width, height): (usize, usize),
    index: usize,
) -> (Direction, (Direction, Direction, Direction, Direction)) {
    let (x, y) = (index % width, index / width);

    let current = mainboard[y * width + x];

    let up = if y > 0 {
        mainboard[(y - 1) * width + x]
    } else {
        Direction::NONE
    };
    let down = if y + 1 < height {
        mainboard[(y + 1) * width + x]
    } else {
        Direction::NONE
    };
    let left = if x > 0 {
        mainboard[y * width + x - 1]
    } else {
        Direction::NONE
    };
    let right = if x + 1 < width {
        mainboard[y * width + x + 1]
    } else {
        Direction::NONE
    };

    (current, (up, down, left, right))
}

fn neighbours_connections(
    current: Direction,
    (up, down, left, right): (Direction, Direction, Direction, Direction),
) -> (Direction, Direction) {
    let neighbours = [
        (up, Direction::UP, Direction::DOWN),
        (down, Direction::DOWN, Direction::UP),
        (left, Direction::LEFT, Direction::RIGHT),
        (right, Direction::RIGHT, Direction::LEFT),
    ]
    .iter()
    .fold(Direction::NONE, |acc, (d, o, i)| {
        if *d & *i == Direction::NONE {
            acc
        } else {
            acc | (current & *o)
        }
    });

    let connections = [
        (up, Direction::UP),
        (down, Direction::DOWN),
        (left, Direction::LEFT),
        (right, Direction::RIGHT),
    ]
    .iter()
    .fold(Direction::NONE, |acc, (a, b)| {
        if a.len() == 2 && neighbours & *b != Direction::NONE {
            acc | *b
        } else {
            acc
        }
    });

    (neighbours, connections)
}

fn parse_mainboard(mainboard: &mut [Direction], data: &str) -> (usize, (usize, usize)) {
    let (mut width, mut height) = (0, 0);
    let len = data
        .as_bytes()
        .trim_ascii()
        .iter()
        .chain(b"\n")
        .enumerate()
        .filter_map(|(index, tile)| match tile {
            b'#' => Some(Direction::NONE),
            b'.' => Some(Direction::ALL),
            b'|' => Some(Direction::UP | Direction::DOWN),
            b'-' => Some(Direction::LEFT | Direction::RIGHT),
            b'F' => Some(Direction::RIGHT | Direction::DOWN),
            b'7' => Some(Direction::LEFT | Direction::DOWN),
            b'L' => Some(Direction::UP | Direction::RIGHT),
            b'J' => Some(Direction::UP | Direction::LEFT),
            b'\n' => {
                if height == 0 {
                    width = index;
                }
                height += 1;
                None
            }
            _ => unreachable!(),
        })
        .zip(mainboard)
        .map(|(direction, tile)| *tile = direction)
        .count();
    (len, (width, height))
}

fn cost(mainboard: &[Direction], (width, _): (usize, usize)) -> u64 {
    mainboard
        .iter()
        .enumerate()
        .map(|(index, direction)| {
            let (x, y) = (index % width, index / width);
            Direction::time_to_print(*direction) * (1 + x as u64 * 1000 + y as u64)
        })
        .sum()
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_1(data: &str) -> u64 {
    let mut mainboard = [Direction::NONE; 20000];
    let (len, (width, height)) = parse_mainboard(&mut mainboard, data);

    loop {
        let mut changed = false;
        for index in 0..len {
            let (current, udlr) = get_current_mut(&mut mainboard, (width, height), index);
            if current.len() <= 2 {
                continue;
            }

            let (neighbours, connections) = neighbours_connections(*current, udlr);

            let new_current = if connections.len() == 2 {
                connections
            } else {
                neighbours
            };

            if *current != new_current {
                *current = new_current;
                changed = true;
            }
        }

        if !changed {
            break;
        }
    }

    cost(&mainboard[..len], (width, height))
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_2(data: &str) -> u64 {
    let mut mainboard = [Direction::NONE; 20000];
    let (len, (width, height)) = parse_mainboard(&mut mainboard, data);

    loop {
        let mut changed = false;
        for index in 0..len {
            let (current, udlr) = get_current(&mainboard, (width, height), index);
            if current.len() <= 2 {
                continue;
            }

            let (neighbours, connections) = neighbours_connections(current, udlr);

            let new_current = if connections.len() == 2 {
                connections
            } else {
                // exclude connections that form a cycle
                let bad_connection = if connections.len() == 1 && neighbours.len() > 2 {
                    let (current_x, current_y) = (index % width, index / width);

                    let mut xy = connections.next((current_x, current_y));
                    let mut source_direction = connections.reverse();
                    loop {
                        let direction = mainboard[xy.1 * width + xy.0];
                        if direction.len() != 2 {
                            break;
                        }

                        let direction = direction & !source_direction;

                        xy = direction.next(xy);

                        source_direction = direction.reverse();
                    }

                    match (
                        current_x.checked_signed_diff(xy.0),
                        current_y.checked_signed_diff(xy.1),
                    ) {
                        (Some(1), Some(0)) => Direction::LEFT,
                        (Some(-1), Some(0)) => Direction::RIGHT,
                        (Some(0), Some(1)) => Direction::UP,
                        (Some(0), Some(-1)) => Direction::DOWN,
                        (Some(0), Some(0)) => unreachable!(),
                        _ => Direction::NONE,
                    }
                } else {
                    Direction::NONE
                };

                neighbours & !bad_connection
            };

            let current = &mut mainboard[index];
            if *current != new_current {
                *current = new_current;
                changed = true;
            }
        }

        if !changed {
            break;
        }
    }

    cost(&mainboard[..len], (width, height))
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT_1: &str = r"...#..
......
F...F.
L..7..
......
...#..";

    const INPUT_2: &str = r"F-7
|#|
L-J";

    const INPUT_3: &str = r"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[test]
    #[expect(clippy::unreadable_literal, reason = "spec")]
    fn test_part_1_1() {
        assert_eq!(part_1(INPUT_1), 290521);
    }

    #[test]
    fn test_part_1_2() {
        assert_eq!(part_1(INPUT_2), 50104);
    }

    #[test]
    #[expect(clippy::unreadable_literal, reason = "spec")]
    fn test_part_1_3() {
        assert_eq!(part_1(INPUT_3), 1853455);
    }

    #[test]
    #[expect(clippy::unreadable_literal, reason = "spec")]
    fn test_part_2_1() {
        assert_eq!(part_2(INPUT_1), 662985);
    }

    #[test]
    #[expect(clippy::unreadable_literal, reason = "spec")]
    fn test_part_2_2() {
        assert_eq!(part_2(INPUT_3), 2663193);
    }
}

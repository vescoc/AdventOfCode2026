#![no_std]

extern crate alloc;

use hashbrown::HashMap;

use core::cmp::Reverse;

use heapless::Vec;

type Set<T, const SIZE: usize> = heapless::index_set::FnvIndexSet<T, SIZE>;
type Deque<T> = heapless::Deque<T, 1024>;
type Heap<T> = alloc::collections::BinaryHeap<T>;
type Visited<K, V> = HashMap<K, V>;

const DIRECTIONS: &[(isize, isize)] = &[(-1, 0), (1, 0), (0, -1), (0, 1)];

const MAX_N_ROBOTS: usize = 12;

fn parse_region(
    region: &mut [u8],
    data: &str,
    mut add_robot: impl FnMut((usize, usize)),
    mut add_shelter: impl FnMut((usize, usize)),
) -> (usize, (usize, usize)) {
    let (mut width, mut height) = (0, 0);
    let region_len = data
        .as_bytes()
        .iter()
        .chain(b"\n")
        .enumerate()
        .filter_map(|(index, tile)| match tile {
            b'@' => {
                assert_ne!(width, 0, "robots on first row!");

                add_robot(((index - height) % width, (index - height) / width));

                Some(b'.')
            }
            b'S' => {
                assert_ne!(width, 0, "shelter on first row!");

                add_shelter(((index - height) % width, (index - height) / width));

                Some(b'.')
            }
            b'.' | b'#' => Some(*tile),
            b'\n' => {
                if width == 0 {
                    width = index;
                }
                height += 1;

                None
            }
            _ => unreachable!(),
        })
        .zip(region)
        .map(|(value, tile)| {
            *tile = value;
        })
        .count();

    (region_len, (width, height))
}

#[expect(clippy::cast_possible_truncation, reason = "max 50x50 grid")]
fn bfs_region(data: &str) -> u64 {
    let mut region = [0; { 100 * 100 }];
    let mut robots = Vec::<_, MAX_N_ROBOTS>::new();
    let mut shelters = Set::<_, { MAX_N_ROBOTS.next_power_of_two() }>::new();

    let (_, (width, height)) = parse_region(
        &mut region,
        data,
        |(x, y)| {
            robots.push((x as u8, y as u8)).unwrap();
        },
        |(x, y)| {
            shelters.insert((x as u8, y as u8)).unwrap();
        },
    );

    // assume distinct sub-regions
    robots
        .into_iter()
        .map(|(x, y)| {
            let mut queue = Deque::new();
            queue.push_back(((x, y), 0)).unwrap();

            region[y as usize * width + x as usize] = b'v';

            while let Some(((x, y), steps)) = queue.pop_front() {
                if shelters.contains(&(x, y)) {
                    return steps;
                }

                for (dx, dy) in DIRECTIONS {
                    match ((x as usize).checked_add_signed(*dx), (y as usize).checked_add_signed(*dy)) {
                        (Some(x), Some(y)) if x < width && y < height => {
                            let tile = &mut region[y * width + x];
                            match tile {
                                b'#' | b'v' => {}
                                b'.' => {
                                    *tile = b'v';
                                    queue.push_back(((x as u8, y as u8), steps + 1)).unwrap();
                                }
                                _ => unreachable!("invalid tile: '{}'", *tile as char),
                            }
                        }
                        _ => {}
                    }
                }
            }

            unreachable!("cannot find shelter for robot: {:?}", (x, y))
        })
        .sum()
}

fn a_star_region(data: &str) -> u64 {
    let mut region = [0; { 100 * 100 }];
    let mut robots = Set::<_, { MAX_N_ROBOTS.next_power_of_two() }>::new();
    let mut shelters = Vec::<_, MAX_N_ROBOTS>::new();

    let (_, (width, height)) = parse_region(
        &mut region,
        data,
        |(x, y)| {
            robots.insert((x as u8, y as u8)).unwrap();
        },
        |(x, y)| {
            shelters.push((x as u8, y as u8)).unwrap();
        },
    );

    let mut distances = [u16::MAX; { 100 * 100 }];

    // assume distinct sub-regions
    let mut shelter2robot = Vec::<_, MAX_N_ROBOTS>::new();
    for robot in shelters.iter().map(|&(x, y)| {
        let mut robot = None;

        let mut queue = Deque::new();
        queue.push_back(((x, y), 0)).unwrap();

        region[y as usize * width + x as usize] = b'v';
        distances[y as usize * width + x as usize] = 0;

        while let Some(((x, y), steps)) = queue.pop_front() {
            if robots.contains(&(x, y)) {
                robot = Some((x, y));
            }

            distances[y as usize * width + x as usize] = steps;

            for (dx, dy) in DIRECTIONS {
                match ((x as usize).checked_add_signed(*dx), (y as usize).checked_add_signed(*dy)) {
                    (Some(x), Some(y)) if x < width && y < height => {
                        let tile = &mut region[y * width + x];
                        match tile {
                            b'#' | b'v' => {}
                            b'.' => {
                                *tile = b'v';
                                queue.push_back(((x as u8, y as u8), steps + 1)).unwrap();
                            }
                            _ => unreachable!("invalid tile: '{}'", *tile as char),
                        }
                    }
                    _ => {}
                }
            }
        }

        robot.expect("cannot find robot")
    }) {
        shelter2robot.push(robot).unwrap();
    }

    let h = |positions: &[(u8, u8)]| -> u16 {
        positions
            .iter()
            .map(|(x, y)| distances[*y as usize * width + *x as usize])
            .max()
            .unwrap()
    };

    let initial_cost = h(&shelter2robot);

    let mut visited = Visited::new();
    visited.reserve(200_000);
    visited.insert(shelter2robot.clone(), 0);

    let mut heap = Heap::new();
    heap.reserve(60_000);
    heap.push(Reverse((initial_cost, 0, shelter2robot)));

    while let Some(Reverse((cost, steps, robots))) = heap.pop() {
        if cost == steps {
            return steps as u64;
        }

        if steps > visited[&robots] {
            continue;
        }

        for (dx, dy) in DIRECTIONS {
            let mut new_robots = Vec::<_, MAX_N_ROBOTS>::new();
            for robot in robots.iter().map(|&(x, y)| {
                match ((x as usize).checked_add_signed(*dx), (y as usize).checked_add_signed(*dy)) {
                    (Some(x), Some(y))
                        if x < width && y < height && region[y * width + x] != b'#' =>
                    {
                        (x as u8, y as u8)
                    }
                    _ => (x, y),
                }
            }) {
                new_robots.push(robot).unwrap();
            }

            if visited
                .get(&new_robots)
                .is_none_or(|&seen_steps| seen_steps > steps + 1)
            {
                let h = h(&new_robots);
                
                visited.insert(new_robots.clone(), steps + 1);

                let cost = steps + 1 + h;
                heap.push(Reverse((cost, steps + 1, new_robots)));
            }
        }
    }

    unreachable!()
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_1(data: &str) -> u64 {
    data.split("\n\n").map(bfs_region).product()
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_2(data: &str) -> u64 {
    data.split("\n\n").map(a_star_region).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(INPUT), 48384);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(INPUT), 21 * 16 * 34);
    }

    #[test]
    fn test_part_2_single_region_1() {
        assert_eq!(
            part_2(
                r"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################"
            ),
            21,
        );
    }

    #[test]
    fn test_part_2_single_region_2() {
        assert_eq!(
            part_2(
                r"#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################"
            ),
            16,
        );
    }

    #[test]
    fn test_part_2_single_region_3() {
        assert_eq!(
            part_2(
                r"#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################"
            ),
            34,
        );
    }
}

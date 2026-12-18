#![no_std]

extern crate alloc;

use heapless::Vec;

type Set<T, const SIZE: usize> = heapless::index_set::FnvIndexSet<T, SIZE>;
type Deque<T> = heapless::Deque<T, 1024>;
type Visited<K, V> = hashbrown::HashMap<K, V>;

const DIRECTIONS: &[(isize, isize)] = &[(-1, 0), (1, 0), (0, -1), (0, 1)];

const MAX_N_ROBOTS: usize = 12;
const SMA_SIZE: usize = 1024 * 8;
const SMA_MEMORY: usize = 2000;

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

#[expect(clippy::cast_possible_truncation, reason = "max 100x100 grid")]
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
                    match (
                        (x as usize).checked_add_signed(*dx),
                        (y as usize).checked_add_signed(*dy),
                    ) {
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

#[expect(clippy::cast_possible_truncation, reason = "(width, height) <= (100, 100)")]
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
                match (
                    (x as usize).checked_add_signed(*dx),
                    (y as usize).checked_add_signed(*dy),
                ) {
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

    match shelter2robot.len() {
        1 => a_star_n::<1>(&region, &shelter2robot, &distances, (width, height)),
        2 => {
            if true {
                a_star_n::<2>(&region, &shelter2robot, &distances, (width, height))
            } else {
                sma_star_n::<SMA_SIZE, 2, SMA_MEMORY>(
                    &region,
                    &shelter2robot,
                    &distances,
                    (width, height),
                )
            }
        }
        3 => {
            if true {
                a_star_n::<3>(&region, &shelter2robot, &distances, (width, height))
            } else {
                sma_star_n::<SMA_SIZE, 3, SMA_MEMORY>(
                    &region,
                    &shelter2robot,
                    &distances,
                    (width, height),
                )
            }
        }
        4 => {
            if true {
                a_star_n::<4>(&region, &shelter2robot, &distances, (width, height))
            } else {
                sma_star_n::<SMA_SIZE, 4, SMA_MEMORY>(
                    &region,
                    &shelter2robot,
                    &distances,
                    (width, height),
                )
            }
        }
        5 => {
            if true {
                a_star_n::<5>(&region, &shelter2robot, &distances, (width, height))
            } else {
                sma_star_n::<SMA_SIZE, 5, SMA_MEMORY>(
                    &region,
                    &shelter2robot,
                    &distances,
                    (width, height),
                )
            }
        }
        6 => a_star_n::<6>(&region, &shelter2robot, &distances, (width, height)),
        7 => a_star_n::<7>(&region, &shelter2robot, &distances, (width, height)),
        8 => a_star_n::<8>(&region, &shelter2robot, &distances, (width, height)),
        9 => a_star_n::<9>(&region, &shelter2robot, &distances, (width, height)),
        10 => a_star_n::<10>(&region, &shelter2robot, &distances, (width, height)),
        11 => a_star_n::<11>(&region, &shelter2robot, &distances, (width, height)),
        12 => if false {
            a_star_n::<12>(&region, &shelter2robot, &distances, (width, height))
        } else {
            sma_star_n::<SMA_SIZE, 12, SMA_MEMORY>(
                &region,
                &shelter2robot,
                &distances,
                (width, height),
            )
        }
        _ => unreachable!(),
    }
}

#[inline(never)]
#[expect(clippy::cast_possible_truncation, reason = "(width, height) <= (50, 50)")]
fn a_star_n<const MAX_N_ROBOTS: usize>(
    region: &[u8],
    shelters: &[(u8, u8)],
    distances: &[u16],
    (width, height): (usize, usize),
) -> u64 {
    const BUCKETS: usize = 4;
    const BUCKET_SIZE: usize = 4096;
    const VISITED_RESERVE: usize = 100_000;

    let shelters = shelters.iter().copied().collect::<Vec<_, MAX_N_ROBOTS>>();

    let h = |positions: &[(u8, u8)]| -> u16 {
        positions
            .iter()
            .map(|(x, y)| distances[*y as usize * width + *x as usize])
            .max()
            .unwrap()
    };

    let initial_cost = h(&shelters);

    let mut visited = Visited::new();
    visited.reserve(VISITED_RESERVE);
    visited.insert(shelters.clone(), 0);

    let mut heap =
        core::array::from_fn::<_, BUCKETS, _>(|_| alloc::vec::Vec::with_capacity(BUCKET_SIZE));

    heap[0].push((initial_cost, 0, shelters.clone()));

    for bucket in 0.. {
        while let Some((cost, steps, robots)) = heap[bucket % BUCKETS].pop() {
            if cost == steps {
                return u64::from(steps);
            }

            if steps > visited[&robots] {
                continue;
            }

            for &(dx, dy) in DIRECTIONS {
                let mut new_robots = Vec::<_, MAX_N_ROBOTS>::new();
                for robot in robots.iter().map(|&(x, y)| {
                    match (
                        (x as usize).checked_add_signed(dx),
                        (y as usize).checked_add_signed(dy),
                    ) {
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

                let steps = steps + 1;
                if visited
                    .get(&new_robots)
                    .is_none_or(|&seen_steps| seen_steps > steps)
                {
                    let h = h(&new_robots);

                    let cost = steps + h;
                    visited.insert(new_robots.clone(), steps);
                    heap[cost as usize % BUCKETS].push((cost, steps, new_robots));
                }
            }
        }
    }

    unreachable!()
}

#[inline(never)]
#[expect(clippy::cast_possible_truncation, reason = "(width, height) <= (50, 50)")]
fn sma_star_n<const SIZE: usize, const MAX_N_ROBOTS: usize, const MEMORY: usize>(
    region: &[u8],
    shelters: &[(u8, u8)],
    distances: &[u16],
    (width, height): (usize, usize),
) -> u64 {
    use sma_star::{Graph, search};

    type Cost = u16;

    struct Solve<'a, const MAX_N_ROBOTS: usize> {
        region: &'a [u8],
        width: usize,
        height: usize,
        emitted: core::sync::atomic::AtomicUsize,
    }

    impl<const MAX_N_ROBOTS: usize> Graph for Solve<'_, MAX_N_ROBOTS> {
        type State = Vec<(u8, u8), MAX_N_ROBOTS>;
        type Cost = Cost;

        fn successors(&self, robots: &Self::State, mut emit: impl FnMut(Self::State, Self::Cost)) {
            for &(dx, dy) in DIRECTIONS {
                let mut new_robots = Vec::<_, MAX_N_ROBOTS>::new();
                for robot in robots.iter().map(|&(x, y)| {
                    match (
                        (x as usize).checked_add_signed(dx),
                        (y as usize).checked_add_signed(dy),
                    ) {
                        (Some(x), Some(y))
                            if x < self.width
                                && y < self.height
                                && self.region[y * self.width + x] != b'#' =>
                        {
                            (x as u8, y as u8)
                        }
                        _ => (x, y),
                    }
                }) {
                    new_robots.push(robot).unwrap();
                }

                emit(new_robots, 1);

                self.emitted
                    .fetch_add(1, core::sync::atomic::Ordering::Relaxed);
            }
        }
    }

    let shelters = shelters.iter().copied().collect::<Vec<_, MAX_N_ROBOTS>>();

    let h = |positions: &Vec<(u8, u8), MAX_N_ROBOTS>| -> Cost {
        positions
            .iter()
            .map(|(x, y)| distances[*y as usize * width + *x as usize] as Cost)
            .max()
            .unwrap()
    };

    let goal = |positions: &Vec<(u8, u8), MAX_N_ROBOTS>| -> bool {
        positions
            .iter()
            .map(|(x, y)| distances[*y as usize * width + *x as usize])
            .sum::<Cost>()
            == 0
    };

    let solve = Solve {
        region,
        width,
        height,
        emitted: core::sync::atomic::AtomicUsize::new(0),
    };

    let steps = search::<SIZE, 4, _, _, _>(&solve, shelters.clone(), h, goal, MEMORY);

    steps.unwrap() as u64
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

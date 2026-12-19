use std::collections::{HashSet, VecDeque};

use sma_star::{Graph, search};

const DIRECTIONS: &[(isize, isize)] = &[(-1, 0), (1, 0), (0, -1), (0, 1)];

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

type SmaStarInfo = (Vec<u8>, Vec<(u8, u8)>, Vec<u16>, (usize, usize));

/// # Panics
#[expect(clippy::cast_possible_truncation, reason = "IDC")]
#[must_use]
pub fn sma_star_region(data: &str) -> SmaStarInfo {
    let mut region = vec![0; 100 * 100];
    let mut robots = HashSet::with_capacity(12);
    let mut shelters = Vec::with_capacity(12);

    let (_, (width, height)) = parse_region(
        &mut region,
        data,
        |(x, y)| {
            robots.insert((x as u8, y as u8));
        },
        |(x, y)| {
            shelters.push((x as u8, y as u8));
        },
    );

    let mut distances = vec![u16::MAX; width * height];

    // assume distinct sub-regions
    let mut shelter2robot = Vec::with_capacity(12);
    for robot in shelters.iter().map(|&(x, y)| {
        let mut robot = None;

        let mut queue = VecDeque::new();
        queue.push_back(((x, y), 0));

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
                                queue.push_back(((x as u8, y as u8), steps + 1));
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
        shelter2robot.push(robot);
    }

    (region, shelter2robot, distances, (width, height))
}

/// # Panics
#[expect(clippy::cast_possible_truncation, reason = "IDC")]
#[must_use]
pub fn sma_star_n<const SIZE: usize, const MAX_N_ROBOTS: usize, const MEMORY: usize>(
    region: &[u8],
    shelters: &[(u8, u8)],
    distances: &[u16],
    (width, height): (usize, usize),
) -> u64 {
    type Cost = u16;

    struct Solve<'a, const MAX_N_ROBOTS: usize> {
        region: &'a [u8],
        width: usize,
        height: usize,
    }

    impl<const MAX_N_ROBOTS: usize> Graph for Solve<'_, MAX_N_ROBOTS> {
        type State = heapless::Vec<(u8, u8), MAX_N_ROBOTS>;
        type Cost = Cost;

        fn successors(&self, robots: &Self::State, mut emit: impl FnMut(Self::State, Self::Cost)) {
            for &(dx, dy) in DIRECTIONS {
                let mut new_robots = heapless::Vec::<_, MAX_N_ROBOTS>::new();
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
            }
        }
    }

    let shelters = shelters
        .iter()
        .copied()
        .collect::<heapless::Vec<_, MAX_N_ROBOTS>>();

    let h = |positions: &heapless::Vec<(u8, u8), MAX_N_ROBOTS>| -> Cost {
        positions
            .iter()
            .map(|(x, y)| distances[*y as usize * width + *x as usize] as Cost)
            .max()
            .unwrap()
    };

    let goal = |positions: &heapless::Vec<(u8, u8), MAX_N_ROBOTS>| -> bool {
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
    };

    let steps = search::<SIZE, 4, _, _, _>(&solve, shelters.clone(), h, goal, MEMORY);

    u64::from(steps.unwrap())
}

pub const ROBOTS_3_1_INPUT: &str = r"#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

#[test]
#[ignore = "WIP: slow"]
fn robots_3_1() {
    let (region, shelters, distances, wh) = sma_star_region(ROBOTS_3_1_INPUT);

    assert_eq!(
        sma_star_n::<{ 1024 * 2 }, 3, 2000>(&region, &shelters, &distances, wh),
        34,
    );
}

pub const ROBOTS_3_2_INPUT: &str = r"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";

#[test]
fn robots_3_2() {
    let (region, shelters, distances, wh) = sma_star_region(ROBOTS_3_2_INPUT);

    assert_eq!(
        sma_star_n::<{ 1024 * 2 }, 3, 2000>(&region, &shelters, &distances, wh),
        21,
    );
}

pub const ROBOTS_4_1_INPUT: &str = r"#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################";

#[test]
fn robots_4_1() {
    let (region, shelters, distances, wh) = sma_star_region(ROBOTS_4_1_INPUT);

    assert_eq!(
        sma_star_n::<{ 1024 * 2 }, 4, 2000>(&region, &shelters, &distances, wh),
        16,
    );
}

pub const ROBOTS_4_2_INPUT: &str = r"#################################
#@#.....#@....#.#@......#@#...#.#
#.#.#.#####.#.#.#.###.#.#.#.#.#.#
#...#.#.#...#...#.#...#.#.#.#.#.#
#.###.#.#######.#.#.#####.#.#.#.#
#.#.#...#.....#.#.#.#...#...#...#
#.#.#####.#.###.#.#.#.#########.#
#......S#.#....S#.#....S#......S#
#################################";

#[test]
#[ignore = "WIP: slow"]
fn robots_4_2() {
    let (region, shelters, distances, wh) = sma_star_region(ROBOTS_4_2_INPUT);

    assert_eq!(
        sma_star_n::<{ 1024 * 2 }, 4, 2000>(&region, &shelters, &distances, wh),
        29,
    );
}

pub const ROBOTS_12_1_INPUT: &str = r"#########################################################################
#@....#@..#.#@....#@....#@....#@....#@....#@....#@#...#@....#@#.#.#@..#.#
#.#####.#.#.#.#####.###.#.###.#.#########.#.#.###.#.#.#.###.#.#.#.#.###.#
#.....#.#...#.#...#...#.#...#.#.....#.#...#.#...#.#.#.#.#.#.#.#...#.#...#
#####.#.#####.###.#####.###.#.#.###.#.#.#.#.###.#.###.#.#.#.#.###.#.#.#.#
#....S#....S#....S#....S#...#S#.#..S#...#S#.#..S#....S#...#S#....S#...#S#
#########################################################################";
#[test]
#[ignore = "WIP: slow"]
fn robots_12_1() {
    let (region, shelters, distances, wh) = sma_star_region(ROBOTS_12_1_INPUT);

    assert_eq!(
        sma_star_n::<{ 1024 * 2 }, 12, 2000>(&region, &shelters, &distances, wh),
        26,
    );
}

// #![no_std]

use std::collections::{HashSet, VecDeque, HashMap};

const DIRECTIONS: &[(isize, isize)] = &[(-1, 0), (1, 0), (0, -1), (0, 1)];

fn parse_region(data: &str) -> (Vec<u8>, (usize, usize), Vec<(usize, usize)>, HashSet<(usize, usize)>) {
    let mut robots = Vec::with_capacity(16);
    let mut shelters = HashSet::with_capacity(16);
    let (mut width, mut height) = (0, 0);
    let region = data
        .as_bytes()
        .iter()
        .chain(b"\n")
        .enumerate()
        .filter_map(|(index, tile)| match tile {
            b'@' => {
                assert_ne!(width, 0, "robots on first row!");
                robots.push(((index - height) % width, (index - height) / width));
                Some(b'.')
            }
            b'S' => {
                assert_ne!(width, 0, "shelter on first row!");
                shelters.insert(((index - height) % width, (index - height) / width));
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
        .collect::<Vec<_>>();

    (region, (width, height), robots, shelters)
}

fn bfs_region(data: &str) -> u64 {
    let (mut region, (width, height), robots, shelters) = parse_region(data);
    
    // assume distinct sub-regions
    robots
        .into_iter()
        .map(|(x, y)| {
            let mut queue = VecDeque::with_capacity(16);
            queue.push_back(((x, y), 0));

            region[y * width + x] = b'v';

            while let Some(((x, y), steps)) = queue.pop_front() {
                if shelters.contains(&(x, y)) {
                    return steps;
                }

                for (dx, dy) in DIRECTIONS {
                    match (x.checked_add_signed(*dx), y.checked_add_signed(*dy)) {
                        (Some(x), Some(y)) if x < width && y < height => {
                            let tile = &mut region[y * width + x];
                            match tile {
                                b'#' | b'v' => {}
                                b'.' => {
                                    *tile = b'v';
                                    queue.push_back(((x, y), steps + 1));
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

fn astar_region(data: &str) -> u64 {
    let (mut region, (width, height), robots, shelters) = parse_region(data);

    let robots = robots.into_iter().collect::<HashSet<_>>();

    let mut distances = vec![usize::MAX; width * height];

    // assume distinct sub-regions
    let shelter2robot = shelters
        .iter()
        .map(|&(x, y)| {
            let mut robot = None;
            
            let mut queue = VecDeque::with_capacity(1024);
            queue.push_back(((x, y), 0));

            region[y * width + x] = b'v';
            distances[y * width + x] = 0;
            
            while let Some(((x, y), steps)) = queue.pop_front() {                
                if robots.contains(&(x, y)) {
                    robot = Some((x, y));
                }
                
                distances[y * width + x] = steps;

                for (dx, dy) in DIRECTIONS {
                    match (x.checked_add_signed(*dx), y.checked_add_signed(*dy)) {
                        (Some(x), Some(y)) if x < width && y < height => {
                            let tile = &mut region[y * width + x];
                            match tile {
                                b'#' | b'v' => {}
                                b'.' => {
                                    *tile = b'v';
                                    queue.push_back(((x, y), steps + 1));
                                }
                                _ => unreachable!("invalid tile: '{}'", *tile as char),
                            }
                        }
                        _ => {}
                    }
                }
            }

            robot.expect("cannot find robot")
        })
        .collect::<Vec<_, _>>();

    let h = |positions: &[(usize, usize)]| -> usize {
        positions.iter()
            .map(|(x, y)| {
                distances[y * width + x]
            })
            .max()
            .unwrap()
    };

    let initial_cost = 0 + h(&shelter2robot); // 0 == steps
    
    let mut visited = HashMap::with_capacity(1024);
    visited.insert(shelter2robot.clone(), 0);
    
    let mut heap = std::collections::BTreeSet::new();
    heap.insert((initial_cost, 0, shelter2robot));

    while let Some((cost, steps, robots)) = heap.pop_first() {
        if cost == steps {
            println!("heap: {} steps: {steps} visited: {} wh: {:?} robots: {}", heap.len(), visited.len(), (width, height), robots.len());
            return steps as u64;
        }

        if steps > visited[&robots] {
            continue;
        }
        
        for (dx, dy) in DIRECTIONS {
            let robots = robots.iter()
                .map(|(x, y)| {
                    match (x.checked_add_signed(*dx), y.checked_add_signed(*dy)) {
                        (Some(x), Some(y)) if x < width && y < height && region[y * width + x] != b'#' => (x, y),
                        _ => (*x, *y),
                    }
                })
                .collect::<Vec<_>>();

            if visited.get(&robots).is_none_or(|&seen_steps| seen_steps > steps + 1) {
                visited.insert(robots.clone(), steps + 1);
                let cost = steps + 1 + h(&robots);
                if false && heap.len() > 1024 * 16 {
                    heap.pop_last();
                }
                heap.insert((cost, steps + 1, robots));
            }
        }
    }

    unreachable!()
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_1(data: &str) -> u64 {
    data.split("\n\n")
        .map(bfs_region)
        .product()
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_2(data: &str) -> u64 {
    data.split("\n\n")
        .map(astar_region)
        .product()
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
            part_2(r"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################"),
            21,
        );
    }

    #[test]
    fn test_part_2_single_region_2() {
        assert_eq!(
            part_2(r"#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################"),
            16,
        );
    }

    #[test]
    fn test_part_2_single_region_3() {
        assert_eq!(
            part_2(r"#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################"),
            34,
        );
    }
}

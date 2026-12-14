use super::{DIRECTIONS, Direction, Rooms, parse_rooms};

use numset::Set;

pub(crate) type Memoize<'a> =
    heapless::index_map::FnvIndexMap<(u8, usize, (Direction, Direction)), Option<u64>, 4096>;
type Queue<T> = heapless::Deque<T, 32>;
type Heap<T> = heapless::BinaryHeap<T, heapless::binary_heap::Min, 32>;

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_1(data: &str) -> u64 {
    let mut map = Rooms::new();
    parse_rooms(&mut map, data);

    let mut memoize = Memoize::new();
    shortest_path(
        &mut memoize,
        &map,
        b'T',
        Direction::Left,
        Direction::Right,
        9, // 8 recursive expansions + 1 mundane
    )
    .map_or(u64::MAX, |value| value - 1)
}

pub(crate) fn shortest_path<'a>(
    memoize: &mut Memoize<'a>,
    rooms: &Rooms<'a>,
    room: u8,
    from: Direction,
    to: Direction,
    level: usize,
) -> Option<u64> {
    if let Some(length) = memoize.get(&(room, level, (from, to))) {
        return *length;
    }

    let ((width, height), (recursive, mundane)) = rooms[&room];
    let goal = |(x, y)| match to {
        Direction::Left => x == 0,
        Direction::Right => x == width - 1,
        Direction::Up => y == 0,
        Direction::Down => y == height - 1,
    };

    let length = if level == 0 {
        // expecting only one start point for map edge
        let start = match from {
            Direction::Left => (0..height).find_map(|y| {
                if mundane[y * (width + 1)] == b'.' {
                    Some((0, y))
                } else {
                    None
                }
            }),
            Direction::Right => (0..height).find_map(|y| {
                if mundane[y * (width + 1) + width - 1] == b'.' {
                    Some((width - 1, y))
                } else {
                    None
                }
            }),
            Direction::Up => (0..width).find_map(|x| {
                if mundane[x] == b'.' {
                    Some((x, 0))
                } else {
                    None
                }
            }),
            Direction::Down => (0..width).find_map(|x| {
                if mundane[(height - 1) * (width + 1) + x] == b'.' {
                    Some((x, height - 1))
                } else {
                    None
                }
            }),
        };

        bfs_mundane(
            mundane,
            (width, height),
            start.expect("cannot find a start position"),
            goal,
        )
    } else {
        let mut start_positions = [(0, 0); 20];
        let start_positions_len = match from {
            Direction::Left => (0..height)
                .map(|y| (0, y))
                .zip(&mut start_positions)
                .map(|(value, start)| *start = value)
                .count(),
            Direction::Right => (0..height)
                .map(|y| (width - 1, y))
                .zip(&mut start_positions)
                .map(|(value, start)| *start = value)
                .count(),
            Direction::Up => (0..width)
                .map(|x| (x, 0))
                .zip(&mut start_positions)
                .map(|(value, start)| *start = value)
                .count(),
            Direction::Down => (0..width)
                .map(|x| (x, height - 1))
                .zip(&mut start_positions)
                .map(|(value, start)| *start = value)
                .count(),
        };

        start_positions
            .into_iter()
            .take(start_positions_len)
            .filter_map(|start| {
                dijkstra_recursive(
                    memoize,
                    rooms,
                    recursive,
                    (width, height),
                    start,
                    from,
                    to,
                    goal,
                    level,
                )
            })
            .min()
    };

    memoize.insert((room, level, (from, to)), length).unwrap();
    memoize.insert((room, level, (to, from)), length).unwrap();

    length
}

fn bfs_mundane(
    map: &[u8],
    (width, height): (usize, usize),
    (x, y): (usize, usize),
    goal: impl Fn((usize, usize)) -> bool,
) -> Option<u64> {
    let mut visited = [0; { 20 * 20 }];
    visited[..map.len()].copy_from_slice(map);

    let mut queue = Queue::new();
    queue.push_back((0, (x, y))).unwrap();
    visited[y * (width + 1) + x] = b'v';

    while let Some((steps, (x, y))) = queue.pop_front() {
        if goal((x, y)) {
            return Some(steps + 1);
        }

        for direction in DIRECTIONS {
            let (dx, dy) = direction.into();
            match (x.checked_add_signed(dx), y.checked_add_signed(dy)) {
                (Some(x), Some(y)) if x < width && y < height => {
                    let tile = &mut visited[y * (width + 1) + x];
                    if *tile == b'.' {
                        *tile = b'v';
                        queue.push_back((steps + 1, (x, y))).unwrap();
                    }
                }
                _ => {}
            }
        }
    }

    None
}

#[expect(clippy::too_many_arguments, reason = "ok")]
fn dijkstra_recursive(
    memoize: &mut Memoize,
    rooms: &Rooms,
    map: &[u8],
    (width, height): (usize, usize),
    (x, y): (usize, usize),
    ext_from: Direction,
    ext_to: Direction,
    goal: impl Fn((usize, usize)) -> bool,
    level: usize,
) -> Option<u64> {
    let mut visited = [0u128; 4];
    let mut distances = [[u64::MAX; 20]; 20];
    let mut heap = Heap::new();

    distances[x][y] = 0;
    heap.push((0, (x, y), ext_from)).unwrap();

    while let Some((_, (x, y), from)) = heap.pop() {
        if !visited.insert(x + y * 20) {
            continue;
        }

        let room = map[y * (width + 1) + x];
        let current_cost = distances[x][y];

        if goal((x, y))
            && let Some(ext_cost) = shortest_path(memoize, rooms, room, from, ext_to, level - 1)
        {
            return Some(current_cost + ext_cost);
        }

        for to in from.to() {
            let (dx, dy) = to.into();
            match (x.checked_add_signed(dx), y.checked_add_signed(dy)) {
                (Some(x), Some(y))
                    if x < width
                        && y < height
                        && !visited.is_set(x + y * 20)
                        && let Some(cost) =
                            shortest_path(memoize, rooms, room, from, to, level - 1) =>
                {
                    let alt = current_cost + cost;

                    let distance = &mut distances[x][y];
                    if *distance > alt {
                        *distance = alt;
                        heap.push((alt, (x, y), to.inv())).unwrap();
                    }
                }
                _ => {}
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::tests::INPUT;

    #[test]
    #[expect(clippy::unreadable_literal, reason = "spec")]
    fn test_part_1() {
        assert_eq!(part_1(INPUT), 19472200);
    }
}

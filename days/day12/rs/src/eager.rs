use core::mem;

use super::{DIRECTIONS, Direction, Rooms, parse_rooms};

use numset::Set;

type RoomInfos =
    heapless::index_map::FnvIndexMap<u8, [[u64; DIRECTIONS.len()]; DIRECTIONS.len()], 64>;
type Queue<T> = heapless::Deque<T, 32>;
type Heap<T> = heapless::BinaryHeap<T, heapless::binary_heap::Min, 32>;

const MAX_WIDTH: usize = 20;
const MAX_HEIGHT: usize = 20;

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_1(data: &str) -> u64 {
    let mut map = Rooms::new();
    parse_rooms(&mut map, data);

    let mut current_room_infos = RoomInfos::new();
    let mut next_room_infos = RoomInfos::new();

    let current_room_infos = &mut current_room_infos;
    let next_room_infos = &mut next_room_infos;

    bfs(current_room_infos, &map);
    for _ in 0..9 {
        reduce(next_room_infos, &map, current_room_infos);
        mem::swap(current_room_infos, next_room_infos);
    }

    current_room_infos[&b'T'][usize::from(Direction::Left)][usize::from(Direction::Right)] - 1
}

fn bfs(mundane_infos: &mut RoomInfos, rooms: &Rooms) {
    for (&room, ((width, height), (_, mundane))) in rooms {
        let mut info = [[0; { DIRECTIONS.len() }]; { DIRECTIONS.len() }];
        for (from_index, &from) in DIRECTIONS.iter().enumerate().take(DIRECTIONS.len() - 1) {
            let (dx, dy) = from.into();
            let (from_x, from_y) = (
                (width.cast_signed() / 2 + width.cast_signed() * dx / 2).cast_unsigned(),
                (height.cast_signed() / 2 + height.cast_signed() * dy / 2).cast_unsigned(),
            );

            let mut visited = [u64::MAX; { MAX_WIDTH * MAX_HEIGHT }];
            assert!(visited.len() >= width * height);
            visited[from_y * width + from_x] = 1;

            let mut queue = Queue::new();
            queue.push_back((from_x, from_y)).unwrap();

            while let Some((x, y)) = queue.pop_front() {
                let steps = visited[y * width + x];
                for direction in DIRECTIONS {
                    let (dx, dy) = direction.into();

                    match (x.checked_add_signed(dx), y.checked_add_signed(dy)) {
                        (Some(x), Some(y))
                            if x < *width
                                && y < *height
                                && mundane[y * (width + 1) + x] == b'.' =>
                        {
                            let visited = &mut visited[y * width + x];
                            if *visited > steps + 1 {
                                assert_eq!(*visited, u64::MAX);
                                *visited = steps + 1;
                                queue.push_back((x, y)).unwrap();
                            }
                        }
                        _ => {}
                    }
                }
            }

            for (to_index, &to) in DIRECTIONS.iter().enumerate().skip(from_index + 1) {
                let (dx, dy) = to.into();
                let (to_x, to_y) = (
                    (width.cast_signed() / 2 + width.cast_signed() * dx / 2).cast_unsigned(),
                    (height.cast_signed() / 2 + height.cast_signed() * dy / 2).cast_unsigned(),
                );

                let steps = visited[to_y * width + to_x];

                info[from_index][to_index] = steps;
                info[to_index][from_index] = steps;
            }
        }

        mundane_infos.insert(room, info).unwrap();
    }
}

#[expect(clippy::similar_names, reason = "IDC")]
fn reduce(recursive_infos: &mut RoomInfos, rooms: &Rooms, room_infos: &RoomInfos) {
    for (&room, ((width, height), (recursive, _))) in rooms {
        let range_xy = |direction| {
            (
                match direction {
                    Direction::Left => 0..1,
                    Direction::Right => width - 1..*width,
                    _ => 0..*width,
                },
                match direction {
                    Direction::Up => 0..1,
                    Direction::Down => height - 1..*height,
                    _ => 0..*height,
                },
            )
        };

        let mut info = [[0; DIRECTIONS.len()]; DIRECTIONS.len()];
        for (from_index, &from) in DIRECTIONS.iter().enumerate().take(DIRECTIONS.len() - 1) {
            let (from_x_range, from_y_range) = range_xy(from);

            let mut visited = [0u128; {
                (MAX_WIDTH * MAX_HEIGHT * DIRECTIONS.len()).div_ceil(mem::size_of::<u128>() * 8)
            }];
            let mut distances = [[[u64::MAX; DIRECTIONS.len()]; MAX_HEIGHT]; MAX_WIDTH];
            let mut heap = Heap::new();

            for x in from_x_range {
                for y in from_y_range.clone() {
                    distances[x][y][usize::from(from)] = 0;
                    heap.push((0, (x, y), from)).unwrap();
                }
            }

            while let Some((_, (x, y), from)) = heap.pop() {
                if !visited.insert(
                    x * height * DIRECTIONS.len() + y * DIRECTIONS.len() + usize::from(from),
                ) {
                    continue;
                }

                let room = recursive[y * (width + 1) + x];
                let current_cost = distances[x][y][usize::from(from)];

                for to in from.to() {
                    let (dx, dy) = to.into();
                    match (x.checked_add_signed(dx), y.checked_add_signed(dy)) {
                        (Some(x), Some(y))
                            if x < *width
                                && y < *height
                                && !visited.is_set(
                                    x * height * DIRECTIONS.len()
                                        + y * DIRECTIONS.len()
                                        + usize::from(to),
                                ) =>
                        {
                            let edge_cost = room_infos[&room][usize::from(from)][usize::from(to)];
                            if edge_cost == u64::MAX {
                                continue;
                            }

                            let alt = current_cost + edge_cost;

                            let distance = &mut distances[x][y][usize::from(to.inv())];
                            if *distance > alt {
                                *distance = alt;
                                heap.push((alt, (x, y), to.inv())).unwrap();
                            }
                        }
                        _ => {}
                    }
                }
            }

            let distances = &distances;
            for (to_index, &to) in DIRECTIONS.iter().enumerate().skip(from_index + 1) {
                let (to_x_range, to_y_range) = range_xy(to);

                let steps = to_x_range
                    .flat_map(|x| {
                        to_y_range.clone().flat_map(move |y| {
                            let room = recursive[y * (width + 1) + x];
                            distances[x][y].iter().zip(&DIRECTIONS).filter_map(
                                move |(&cost, &from)| {
                                    cost.checked_add(
                                        room_infos[&room][usize::from(from)][usize::from(to)],
                                    )
                                },
                            )
                        })
                    })
                    .min()
                    .unwrap_or(u64::MAX);

                info[from_index][to_index] = steps;
                info[to_index][from_index] = steps;
            }
        }

        recursive_infos.insert(room, info).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::tests::INPUT;

    #[cfg(feature = "lazy")]
    use crate::lazy::{Memoize, shortest_path};

    #[test]
    #[expect(clippy::unreadable_literal, reason = "spec")]
    fn test_part_1() {
        assert_eq!(part_1(INPUT), 19472200);
    }

    #[cfg(feature = "lazy")]
    #[test]
    fn test_bfs() {
        let mut map = Rooms::new();
        parse_rooms(&mut map, INPUT);

        let mut infos = RoomInfos::new();
        bfs(&mut infos, &map);

        for (from_index, from) in DIRECTIONS.iter().enumerate().take(DIRECTIONS.len() - 1) {
            for (to_index, to) in DIRECTIONS.iter().enumerate().skip(from_index + 1) {
                let mut memoize = Memoize::new();
                assert_eq!(
                    infos[&b'T'][from_index][to_index],
                    shortest_path(&mut memoize, &map, b'T', *from, *to, 0,).unwrap_or(u64::MAX),
                );
            }
        }
    }

    #[cfg(feature = "lazy")]
    #[test]
    fn test_reduce_1() {
        let mut map = Rooms::new();
        parse_rooms(&mut map, INPUT);

        let mut mundane_infos = RoomInfos::new();
        bfs(&mut mundane_infos, &map);

        let mut recursive_infos = RoomInfos::new();
        reduce(&mut recursive_infos, &map, &mundane_infos);

        for (from_index, from) in DIRECTIONS.iter().enumerate().take(DIRECTIONS.len() - 1) {
            for (to_index, to) in DIRECTIONS.iter().enumerate().skip(from_index + 1) {
                let mut memoize = Memoize::new();
                assert_eq!(
                    recursive_infos[&b'T'][from_index][to_index],
                    shortest_path(&mut memoize, &map, b'T', *from, *to, 1,).unwrap_or(u64::MAX),
                );
            }
        }
    }

    #[cfg(feature = "lazy")]
    #[test]
    fn test_reduce_2() {
        let mut map = Rooms::new();
        parse_rooms(&mut map, INPUT);

        let mut mundane_infos = RoomInfos::new();
        bfs(&mut mundane_infos, &map);

        let mut recursive_1_infos = RoomInfos::new();
        reduce(&mut recursive_1_infos, &map, &mundane_infos);

        let mut recursive_infos = RoomInfos::new();
        reduce(&mut recursive_infos, &map, &recursive_1_infos);

        for (from_index, from) in DIRECTIONS.iter().enumerate().take(DIRECTIONS.len() - 1) {
            for (to_index, to) in DIRECTIONS.iter().enumerate().skip(from_index + 1) {
                let mut memoize = Memoize::new();
                assert_eq!(
                    recursive_infos[&b'T'][from_index][to_index],
                    shortest_path(&mut memoize, &map, b'T', *from, *to, 2,).unwrap_or(u64::MAX),
                );
            }
        }
    }
}

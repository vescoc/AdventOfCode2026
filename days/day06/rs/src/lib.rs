#![no_std]

type Grid<K, V> = heapless::index_map::FnvIndexMap<K, V, 2048>;
type Edges<T> = heapless::index_set::FnvIndexSet<T, 4>;
type Visited<T> = heapless::index_set::FnvIndexSet<T, 2048>;
type Vec<T> = heapless::Vec<T, 4>;
type Queue<T> = heapless::Deque<T, 2048>;
type String = heapless::String<1024>;

fn parse_grid(grid: &mut Grid<u16, Edges<u16>>, data: &str) {
    for line in data.lines() {
        let (from, tos) = line.split_once('-').expect("invalid input data");
        let tos = tos.split(',').map(|node| node.parse().expect("invalid node")).collect::<Vec<_>>();

        let from = from.parse().expect("invalid node");
        
        let to = grid
            .entry(from)
            .or_default()
            .unwrap();
        for node in &tos {
            to.insert(*node).unwrap();
        }

        for node in &tos {
            grid.entry(*node)
                .or_default()
                .unwrap()
                .insert(from)
                .unwrap();
        }
    }
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_1(data: &str) -> u16 {
    let mut grid = Grid::new();
    parse_grid(&mut grid, data);

    let mut visited = Visited::new();

    let mut queue = Queue::new();
    for (node, edges) in &grid {
        if edges.len() < 4 {
            queue.push_back((0, node)).unwrap();
            visited.insert(node).unwrap();
        }
    }

    let mut center = None;
    while let Some((steps, node)) = queue.pop_front() {
        center = Some(node);
        for other in &grid[node] {
            if visited.insert(other).unwrap() {
                queue.push_back((steps + 1, other)).unwrap();
            }
        }
    }

    *center.expect("cannot find center")
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_2(data: &str) -> String {
    use core::fmt::Write;
    
    let (x, y) = solve(
        data,
        &[(1, (47, 30)), (2, (29, 59)), (3, (56, 35))],
        2026,
    );

    let mut result = String::new();
    write!(&mut result, "{x},{y}").unwrap();

    result
}

fn solve(
    data: &str,
    [(l1, (lx1, ly1)), (l2, (lx2, ly2)), (l3, (lx3, ly3))]: &[(u16, (isize, isize)); 3],
    target: u16,
) -> (isize, isize) {
    let positions = lookup_positions(data, &[*l1, *l2, *l3, target]);

    let cast_signed = |(x, y): (usize, usize)| (x.cast_signed(), y.cast_signed());

    let (p1, p2, p3, t) = (
        cast_signed(positions[0]),
        cast_signed(positions[1]),
        cast_signed(positions[2]),
        cast_signed(positions[3]),
    );

    let (dy1, dx1, dy2, dx2) = (p1.1 - p3.1, p1.0 - p3.0, p2.1 - p3.1, p2.0 - p3.0);

    let det = dy1 * dx2 - dy2 * dx1;

    let solve = |v1: isize, v2: isize, v3: isize| {
        let (d1, d2) = (v1 - v3, v2 - v3);

        let a = (d1 * dx2 - d2 * dx1) / det;
        let b = (dy1 * d2 - dy2 * d1) / det;

        a * (t.1 - p1.1) + b * (t.0 - p1.0) + v1
    };

    (solve(*lx1, *lx2, *lx3), solve(*ly1, *ly2, *ly3))
}

fn lookup_positions(data: &str, positions: &[u16]) -> Vec<(usize, usize)> {
    let mut grid = Grid::new();
    parse_grid(&mut grid, data);

    let square = grid.len().isqrt();

    let (start_node, start_edges) = grid
        .iter()
        .find(|(_, edges)| edges.len() == 2)
        .expect("cannot find start node");
    let mut placed = Grid::new();
    placed.insert(*start_node, (0, 0)).unwrap();

    let mut table = [None; 2048];
    table[0] = Some(start_node);

    // first row
    let mut current = start_edges.iter().next().expect("cannot find edge");
    for (x, place) in (1..square).zip(table.iter_mut().skip(1)) {
        *place = Some(current);
        placed.insert(*current, (x, 0)).unwrap();

        current = grid[current]
            .iter()
            .find(|node| !placed.contains_key(*node) && grid[*node].len() <= 3)
            .expect("first row: cannot find current node");
    }

    // remaining rows
    for y in 1..square {
        let (done, current) = table.split_at_mut(y * square);
        let previous = &done[(y - 1) * square..];
        for (x, (previous, place)) in previous.iter().take(square).zip(current.iter_mut()).enumerate() {
            let previous = previous.unwrap();

            let next = grid[previous]
                .iter()
                .find(|node| !placed.contains_key(*node))
                .expect("remaining rows: cannot find next node");

            *place = Some(next);
            placed.insert(*next, (x, y)).unwrap();
        }
    }

    positions
        .iter()
        .map(|node| placed[node])
        .collect::<Vec<_>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    #[allow(clippy::unreadable_literal)]
    fn test_part_1() {
        assert_eq!(part_1(INPUT), 6);
    }

    #[test]
    #[allow(clippy::unreadable_literal)]
    fn test_part_2() {
        assert_eq!(
            solve(
                INPUT,
                &[(1, (11, 20)), (2, (10, 22)), (3, (12, 20)),],
                7,
            ),
            (12, 22),
        );
    }
}

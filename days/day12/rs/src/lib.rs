#![no_std]

#[cfg(not(any(feature = "lazy", feature = "eager")))]
compile_error!("at least one of features lazy or eager must be defined");

#[cfg(feature = "eager")]
pub mod eager;
#[cfg(feature = "lazy")]
pub mod lazy;

type Rooms<'a> = heapless::index_map::FnvIndexMap<u8, ((usize, usize), (&'a [u8], &'a [u8])), 64>;

const DIRECTIONS: [Direction; 4] = [
    Direction::Left,
    Direction::Right,
    Direction::Up,
    Direction::Down,
];

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Ord, PartialOrd)]
enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    fn inv(self) -> Self {
        match self {
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
        }
    }

    fn to(self) -> impl Iterator<Item = Direction> {
        DIRECTIONS
            .iter()
            .copied()
            .filter(move |direction| self != *direction)
    }
}

impl From<Direction> for (isize, isize) {
    fn from(value: Direction) -> Self {
        match value {
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
        }
    }
}

impl From<Direction> for usize {
    fn from(value: Direction) -> Self {
        match value {
            Direction::Left => 0,
            Direction::Right => 1,
            Direction::Up => 2,
            Direction::Down => 3,
        }
    }
}

fn parse_rooms<'a>(map: &mut Rooms<'a>, data: &'a str) {
    for (room, info) in data.split("\n\n\n").map(|room_info| {
        let mut parts = room_info.split("\n\n");

        let room = parts
            .next()
            .ok_or("invalid part")
            .and_then(|room_part| {
                room_part
                    .strip_circumfix(r#"Room ""#, r#"":"#)
                    .ok_or("invalid room name")
                    .and_then(|room| room.as_bytes().iter().next().ok_or("empty room name"))
            })
            .copied()
            .unwrap();

        let recursive = parts.next().expect("recursive map not found").as_bytes();
        let mundane = parts.next().expect("mundane map not found").as_bytes();

        let width = recursive
            .iter()
            .position(|tile| *tile == b'\n')
            .expect("cannot find width");
        let height = (recursive.len() + 1) / (width + 1);

        (room, ((width, height), (recursive, mundane)))
    }) {
        map.insert(room, info).unwrap();
    }
}

#[cfg(feature = "eager")]
pub use eager::part_1;

#[cfg(all(not(feature = "eager"), feature = "lazy"))]
pub use lazy::part_1;

#[cfg(test)]
mod tests {
    pub(crate) const INPUT: &str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#;

    #[cfg(all(feature = "eager", feature = "lazy"))]
    #[test]
    fn test_part_1() {
        assert_eq!(crate::lazy::part_1(INPUT), crate::eager::part_1(INPUT));
    }

    #[cfg(all(feature = "eager", feature = "lazy", feature = "input"))]
    #[test]
    fn test_part_1_input() {
        let input = include_str!("../../input");

        assert_eq!(crate::lazy::part_1(input), crate::eager::part_1(input));
    }
}

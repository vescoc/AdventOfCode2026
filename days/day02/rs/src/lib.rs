#![no_std]

const WAYPOINTS: &[u8] = b"roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv";

const INSTRUCTIONS: &[u8] = b"roygbv";

const fn color2index(c: u8) -> usize {
    match c {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}

#[expect(
    clippy::large_const_arrays,
    reason = "I don't want it to be static; it consumes precious static SRAM"
)]
const DISTANCES: [[usize; const { INSTRUCTIONS.len() }]; const { WAYPOINTS.len() }] = const {
    let mut distances = [[0; INSTRUCTIONS.len()]; WAYPOINTS.len()];

    let mut waypoint_index = 0;
    while waypoint_index < WAYPOINTS.len() {
        let mut instruction_index = 0;
        while instruction_index < INSTRUCTIONS.len() {
            let instruction = INSTRUCTIONS[instruction_index];

            let mut distance = 1;
            while WAYPOINTS[(waypoint_index + distance) % WAYPOINTS.len()] != instruction {
                distance += 1;
            }

            distances[waypoint_index][instruction_index] = distance;

            instruction_index += 1;
        }
        waypoint_index += 1;
    }

    distances
};

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_1(data: &str) -> u64 {
    data.as_bytes()
        .trim_ascii()
        .iter()
        .fold((0, 0), |(count, waypoint_index), instruction| {
            let distance = DISTANCES[waypoint_index][color2index(*instruction)];
            (
                count + distance as u64,
                (waypoint_index + distance) % WAYPOINTS.len(),
            )
        })
        .0
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_2(data: &str) -> u64 {
    let mut instructions = [0; INSTRUCTIONS.len()];
    for instruction in data.as_bytes().trim_ascii() {
        instructions[color2index(*instruction)] += 1;
    }

    let mut count = 0;
    let mut waypoint_index = 0;
    while let Some((distance, instruction_index)) = instructions
        .iter()
        .enumerate()
        .zip(&DISTANCES[waypoint_index])
        .filter_map(
            |((instruction_index, instruction_count), waypoint_distances)| {
                if *instruction_count > 0 {
                    Some((waypoint_distances, instruction_index))
                } else {
                    None
                }
            },
        )
        .max()
    {
        instructions[instruction_index] -= 1;
        count += *distance as u64;
        waypoint_index = (waypoint_index + distance) % WAYPOINTS.len();
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1_1() {
        assert_eq!(part_1("roygbv"), 11);
    }

    #[test]
    fn test_part_1_2() {
        assert_eq!(part_1("vbgyor"), 30);
    }

    #[test]
    fn test_part_1_3() {
        assert_eq!(part_1("vvvvvv"), 35);
    }

    #[test]
    fn test_part_2_1() {
        assert_eq!(part_2("rybryb"), 32);
    }

    #[test]
    fn test_part_2_2() {
        assert_eq!(part_2("vrvbvg"), 33);
    }

    #[test]
    fn test_part_2_3() {
        assert_eq!(part_2("groovyyoyo"), 55);
    }

    #[test]
    fn test_part_2_4() {
        assert_eq!(part_2("roygbvroygbvroygbv"), 103);
    }
}

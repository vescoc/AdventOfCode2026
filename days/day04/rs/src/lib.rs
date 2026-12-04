#![no_std]

#[cfg(feature = "rayon")]
use rayon::prelude::*;

const fn color2index(color: u8) -> Option<usize> {
    match color {
        b'?' => None,
        b'r' => Some(0),
        b'o' => Some(1),
        b'y' => Some(2),
        b'g' => Some(3),
        b'b' => Some(4),
        b'v' => Some(5),
        _ => unreachable!(),
    }
}

fn barcode_min<const SIZE: usize>(sequence: &[u8], start_length: usize) -> u64 {
    if start_length <= 1 {
        1
    } else {
        let len = sequence.len();

        let mut candidate_sequence = [0; SIZE];
        (start_length..len)
            .find(move |&length| {
                candidate_sequence[..length].copy_from_slice(&sequence[..length]);
                (1..len.div_ceil(length)).all(|k| {
                    candidate_sequence
                        .iter_mut()
                        .take(length)
                        .zip(sequence.iter().skip(k * length))
                        .filter(|&(_, &target_color)| target_color != b'?')
                        .all(|(color, &target_color)| {
                            if *color == b'?' {
                                *color = target_color;
                                true
                            } else {
                                *color == target_color
                            }
                        })
                })
            })
            .unwrap_or(len) as u64
    }
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_1(data: &str) -> u64 {
    #[cfg(feature = "rayon")]
    let lines = data.par_lines();

    #[cfg(not(feature = "rayon"))]
    let lines = data.lines();

    lines
        .map(|line| {
            let sequence = line.as_bytes();

            let mut colors = [false; 6];
            for color in sequence {
                if let Some(index) = color2index(*color) {
                    colors[index] = true;
                }
            }

            let count = colors.iter().filter(|color| **color).count();
            barcode_min::<8>(sequence, count)
        })
        .sum::<u64>()
}

/// # Panics
#[cfg_attr(target_os = "none", inline(never))]
#[must_use]
pub fn part_2(data: &str) -> u64 {
    let mut colors = [false; 6];

    let mut len = 0;
    let mut sequence = [0; 32 * 1024];
    for line in data.lines() {
        let line = line.as_bytes();
        for color in line {
            if let Some(index) = color2index(*color) {
                colors[index] = true;
            }

            sequence[len] = *color;
            len += 1;
        }
    }

    let count = colors.iter().filter(|color| **color).count();
    barcode_min::<2048>(&sequence[..len], count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        assert_eq!(
            part_1(
                r"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"
            ),
            16
        );
    }

    #[test]
    fn test_part_1_1() {
        assert_eq!(part_1("rgbrgbrgbr"), 3);
    }

    #[test]
    fn test_part_1_2() {
        assert_eq!(part_1("?rv"), 2);
    }

    #[test]
    fn test_part_1_3() {
        assert_eq!(part_1("o??v???y"), 5);
    }

    #[test]
    fn test_part_1_4() {
        assert_eq!(part_1("??bg?v??"), 4);
    }

    #[test]
    fn test_part_1_5() {
        assert_eq!(part_1("??b?????"), 1);
    }

    #[test]
    fn test_part_1_6() {
        assert_eq!(part_1("???"), 1);
    }

    #[test]
    fn test_part_1_7() {
        assert_eq!(part_1("gg??b?"), 5);
    }

    #[test]
    fn test_part_1_8() {
        assert_eq!(part_1("??r???o"), 3);
    }

    #[test]
    fn test_part_1_9() {
        assert_eq!(part_1("?y??oo"), 5);
    }

    #[test]
    fn test_part_1_10() {
        assert_eq!(part_1("??v?o"), 3);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(
            part_2(
                r"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"
            ),
            16
        );
    }
}

#![no_std]

use core::ops;

pub trait Num
where
    Self: ops::Sub<Output = Self> + ops::Mul<Output = Self> + ops::AddAssign + ops::MulAssign,
    Self: Copy,
    Self: Sized,
{
    const ZERO: Self;
    const ONE: Self;

    fn change_sign(self) -> Self;
}

impl Num for isize {
    const ZERO: Self = 0;
    const ONE: Self = 1;

    fn change_sign(self) -> Self {
        self * -1
    }
}

pub fn det2<N: Num>(&[a, b, c, d]: &[N; 4]) -> N {
    a * d - c * b
}

pub fn det3<N: Num>(matrix: &[N; 9]) -> N {
    let mut sum = N::ZERO;
    for (i, sign) in (0..3).zip([N::ONE, N::ONE.change_sign()].into_iter().cycle()) {
        let m = core::array::from_fn(|k| {
            let x = k % 2;
            let y = k / 2;

            let t = if x < i { x } else { x + 1 };
            
            matrix[(y + 1) * 3 + t]
        });

        sum += sign * matrix[i] * det2(&m);
    }

    sum
}

pub fn det4<N: Num>(matrix: &[N; 16]) -> N {
    let mut sum = N::ZERO;
    for (i, sign) in (0..4).zip([N::ONE, N::ONE.change_sign()].into_iter().cycle()) {
        let m = core::array::from_fn(|k| {
            let x = k % 3;
            let y = k / 3;

            let t = if x < i { x } else { x + 1 };
            
            matrix[(y + 1) * 4 + t]
        });

        sum += sign * matrix[i] * det3(&m);
    }

    sum    
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_det3_1() {
        assert_eq!(det3(&[0, 1, -1, 2, 2, 3, -2, 1, 2]), -16);
    }

    #[test]
    fn test_det3_2() {
        assert_eq!(det3(&[-1, 1, -1, 3, 2, 3, 1, 1, 2]), -5);
    }
    
    #[test]
    fn test_det3_3() {
        assert_eq!(det3(&[-1, 0, 1, 3, 2, 2, 1, -2, -1]), -10);
    }

    #[test]
    fn test_det4() {
        #[rustfmt::skip]
        let matrix = [
            2, 1, 0, 3,
            -1, 0, 1, -1,
            3, 2, 2, 3,
            1, -2, 1, 2,
        ];
        assert_eq!(det4(&matrix), 15);
    }

    #[test]
    fn test_det2() {
        assert_eq!(det2(&[2, 3, 1, -1]), -5);
    }
    
}

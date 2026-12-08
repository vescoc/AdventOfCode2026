#![no_std]

use core::{mem, ops, iter};

pub trait Set {
    fn set(&mut self, element: usize);
    fn reset(&mut self, element: usize);
    fn size(&self) -> usize;
    fn is_set(&self, element: usize) -> bool;
    fn insert(&mut self, element: usize) -> bool;
    fn elements(&self) -> impl Iterator<Item = usize>;
}

pub trait Num
where
    Self: Copy,
    Self: PartialEq,
    Self: ops::Shl<usize, Output = Self>
        + ops::BitOrAssign
        + ops::BitAndAssign
        + ops::BitAnd<Output = Self>
        + ops::Not<Output = Self>,
{
    const BITS: usize;
    const ZERO: Self;
    const ONE: Self;

    fn count_ones(&self) -> usize;
}

impl Num for u16 {
    const BITS: usize = const { mem::size_of::<Self>() * 8 };
    const ZERO: Self = 0;
    const ONE: Self = 1;

    fn count_ones(&self) -> usize {
        u16::count_ones(*self) as usize
    }
}

impl Num for u128 {
    const BITS: usize = const { mem::size_of::<Self>() * 8 };
    const ZERO: Self = 0;
    const ONE: Self = 1;

    fn count_ones(&self) -> usize {
        u128::count_ones(*self) as usize
    }
}

impl<T: Num> Set for T {
    fn set(&mut self, element: usize) {
        *self |= (T::ONE) << element;
    }

    fn reset(&mut self, element: usize) {
        *self &= !((T::ONE) << element);
    }

    fn size(&self) -> usize {
        T::count_ones(self)
    }

    fn is_set(&self, element: usize) -> bool {
        *self & (T::ONE) << element != T::ZERO
    }

    fn insert(&mut self, element: usize) -> bool {
        let mask = (T::ONE) << element;
        let result = *self & mask == T::ZERO;
        
        *self |= mask;

        result
    }

    fn elements(&self) -> impl Iterator<Item = usize> {
        let mut index = 0;
        iter::from_fn(move || {
            loop {
                if index >= T::BITS {
                    break None;
                }
                
                if self.is_set(index) {
                    let result = index;
                    index += 1;
                    break Some(result);
                }

                index += 1;
            }
        })
    }
}

impl<const SIZE: usize, T: Num> Set for [T; SIZE] {
    fn set(&mut self, element: usize) {
        self[element / T::BITS] |= (T::ONE) << (element % T::BITS);
    }

    fn reset(&mut self, element: usize) {
        self[element / T::BITS] &= !((T::ONE) << (element % T::BITS));
    }

    fn size(&self) -> usize {
        self.iter().map(T::count_ones).sum()
    }

    fn is_set(&self, element: usize) -> bool {
        self[element / T::BITS] & (T::ONE) << (element % T::BITS) != T::ZERO
    }

    fn insert(&mut self, element: usize) -> bool {
        let mask = (T::ONE) << (element % T::BITS);
        let this = &mut self[element / T::BITS];
        
        let result = *this & mask == T::ZERO;
        
        *this |= mask;

        result
    }

    fn elements(&self) -> impl Iterator<Item = usize> {
        let mut index = 0;
        iter::from_fn(move || {
            loop {
                if index >= T::BITS * SIZE {
                    break None;
                }
                
                if self.is_set(index) {
                    let result = index;
                    index += 1;
                    break Some(result);
                }

                index += 1;
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_array_insert() {
        let mut set = [0u128; 2];

        assert!(set.insert(130));
        assert!(set.is_set(130));

        assert_eq!(set.elements().count(), 1);
        assert_eq!(set.elements().next(), Some(130));
    }
}
